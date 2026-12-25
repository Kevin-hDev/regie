//! Le seul endroit qui lance un programme : arguments en liste, sortie et durée bornées, jamais laissé derrière.
use crate::erreurs::{disque, refus};
use crate::Programmes;
use regie_formats::{CodeErreur, Erreur};
use std::io::{self, ErrorKind, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::thread::Builder;
use std::time::{Duration, Instant};

const SORTIE_MAX: usize = 10 * 1024 * 1024;
const PLAINTES_MAX: u64 = 64 * 1024;
/// Le temps qu'un arrêt peut mettre à être vu.
const REGARD: Duration = Duration::from_millis(50);

#[derive(Debug)]
pub(crate) enum Echec {
    Arrete,
    /// Pas installé, ou désinstallé depuis le démarrage : ne dit rien du fichier.
    Absent,
    /// Le programme n'a pas su faire : fichier qu'il ne lit pas, ou réponse démesurée.
    Refuse,
    /// Arrêté parce qu'il n'en finissait pas : le disque est peut-être lent, le fichier n'y est peut-être pour rien.
    TropLong,
    Disque(io::Error),
}

impl Echec {
    /// `phrase` : ce qu'on dit quand le programme n'a pas su faire.
    pub(crate) fn dire(self, phrase: &str) -> Erreur {
        match self {
            Self::Arrete => arrete(),
            Self::Absent => absent(),
            Self::Refuse => refus(CodeErreur::FichierIllisible, phrase),
            Self::TropLong => refus(CodeErreur::FichierIllisible, "C'était trop long, Régie a arrêté. Si le fichier est sur un disque lent ou en réseau, copie-le sur cet ordinateur, puis recommence."),
            Self::Disque(panne) => disque(panne),
        }
    }
}

impl From<io::Error> for Echec {
    fn from(panne: io::Error) -> Self {
        Self::Disque(panne)
    }
}

pub(crate) fn arrete() -> Erreur {
    refus(CodeErreur::Arrete, "Arrêté. Relance-le quand tu veux.")
}

impl Programmes {
    pub(crate) fn ffmpeg(&self) -> Result<Command, Erreur> {
        let mut commande = commande(self.ffmpeg.as_deref())?;
        commande.args(["-hide_banner", "-nostdin", "-y"]);
        Ok(preparer(commande))
    }

    /// `ffprobe` n'a pas d'option `-nostdin` ; son entrée est fermée de toute façon.
    pub(crate) fn ffprobe(&self) -> Result<Command, Erreur> {
        commande(self.ffprobe.as_deref()).map(preparer)
    }
}

fn absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, "Il manque FFmpeg, le programme qui lit et convertit les vidéos. Installe-le, puis relance Régie.")
}

fn commande(programme: Option<&Path>) -> Result<Command, Erreur> {
    programme.map(Command::new).ok_or_else(absent)
}

/// Une vidéo piégée ne peut ni appeler le réseau ni ouvrir autre chose que des fichiers.
fn preparer(mut commande: Command) -> Command {
    commande.args(["-v", "error", "-protocol_whitelist", "file,pipe"]);
    commande
}

/// Tué et attendu dès qu'on le lâche, quelle que soit la sortie prise.
struct Enfant(Child);

impl Drop for Enfant {
    fn drop(&mut self) {
        // Un programme déjà fini refuse d'être tué : seul compte qu'il soit attendu.
        let _deja_fini = self.0.kill();
        if let Err(panne) = self.0.wait() {
            eprintln!("programme non attendu : {:?}", panne.kind());
        }
    }
}

/// Lance et attend la fin. `sortie` reçoit ce que le programme écrit, au fil de l'eau.
pub(crate) fn executer(mut commande: Command, duree_max: Duration, arret: &AtomicBool, mut sortie: impl FnMut(&[u8])) -> Result<(), Echec> {
    commande.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut commande, CREATE_NO_WINDOW);
    }
    let echeance = Instant::now() + duree_max;
    let doit_finir = || if arret.load(Ordering::Relaxed) { Err(Echec::Arrete) } else if Instant::now() > echeance { Err(Echec::TropLong) } else { Ok(()) };
    doit_finir()?;
    let mut enfant = Enfant(commande.spawn().map_err(|panne| if panne.kind() == ErrorKind::NotFound { Echec::Absent } else { Echec::Disque(panne) })?);
    let (Some(mut dit), Some(mut plaint)) = (enfant.0.stdout.take(), enfant.0.stderr.take()) else { return Err(Echec::Refuse) };
    let (envoi, reception) = sync_channel::<Vec<u8>>(4);
    // Les deux sorties se lisent en même temps : un programme dont personne ne lit les plaintes finit par se bloquer.
    let lecteur = move || {
        let mut morceau = vec![0; 16 * 1024];
        // Une lecture ratée ferme le tube : le programme échoue, et c'est son code de fin qui le dit.
        while let Ok(lus @ 1..) = dit.read(&mut morceau) {
            if envoi.send(morceau[..lus].to_vec()).is_err() {
                break;
            }
        }
    };
    Builder::new().spawn(lecteur)?;
    let plaintes = Builder::new().spawn(move || {
        let mut debut = Vec::new();
        plaint.by_ref().take(PLAINTES_MAX).read_to_end(&mut debut).and_then(|_| io::copy(&mut plaint, &mut io::sink())).map(|_| debut)
    });
    let plaintes = plaintes?;
    let mut total = 0;
    loop {
        doit_finir()?;
        match reception.recv_timeout(REGARD) {
            Ok(morceau) => {
                total += morceau.len();
                if total > SORTIE_MAX {
                    return Err(Echec::Refuse);
                }
                sortie(&morceau);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let fin = loop {
        if let Some(fin) = enfant.0.try_wait()? {
            break fin;
        }
        doit_finir()?;
        std::thread::sleep(Duration::from_millis(2));
    };
    if fin.success() {
        return Ok(());
    }
    let plaintes = plaintes.join().ok().and_then(Result::ok).unwrap_or_default();
    // Le seul refus qui vient du disque et pas du fichier : il se dit autrement.
    if String::from_utf8_lossy(&plaintes).contains("No space left") { Err(Echec::Disque(ErrorKind::StorageFull.into())) } else { Err(Echec::Refuse) }
}
