//! Le seul endroit qui lance un programme : arguments en liste, sortie et durée bornées, jamais laissé derrière.
use regie_langues::dit;
use crate::erreurs::{disque, refus};
use crate::Programmes;
use regie_formats::{CodeErreur, Erreur};
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::Builder;
use std::time::{Duration, Instant};

/// Avant chaque fichier que FFmpeg ouvre, le second compris : le réseau fermé, et la liste de ce qu'on sait lire. Hors de la liste,
/// ce qui fait ouvrir d'autres fichiers que celui qu'on donne : les listes de lecture (« concat », « hls »), quel que soit leur nom,
/// et les séries d'images (« image2 », choisi pour une image nommée « a%d.png »).
pub(crate) const ENTREE_SURE: [&str; 4] = [
    "-protocol_whitelist",
    "file,pipe",
    "-format_whitelist",
    "mov,matroska,avi,mpegts,mpeg,mpegvideo,asf,flv,mxf,ogg,wav,mp3,aac,flac,aiff,f32le,jpeg_pipe,png_pipe,apng,webp_pipe,webp_anim,gif,bmp_pipe,tiff_pipe",
];
const SORTIE_MAX: usize = 10 * 1024 * 1024;
const PLAINTES_MAX: usize = 64 * 1024;
const MORCEAU: usize = 64 * 1024;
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
            Self::TropLong => refus(CodeErreur::FichierIllisible, dit!("C'était trop long, Régie a arrêté. Si le fichier est sur un disque lent ou en réseau, copie-le sur cet ordinateur, puis recommence.")),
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
    refus(CodeErreur::Arrete, dit!("Arrêté. Relance-le quand tu veux."))
}

impl Programmes {
    pub(crate) fn ffmpeg(&self) -> Result<Command, Erreur> {
        let mut commande = commande(self.ffmpeg.as_deref()).ok_or_else(absent)?;
        commande.args(["-hide_banner", "-nostdin", "-y"]);
        Ok(preparer(commande))
    }

    /// `ffprobe` n'a pas d'option `-nostdin` ; son entrée est fermée de toute façon.
    pub(crate) fn ffprobe(&self) -> Result<Command, Erreur> {
        commande(self.ffprobe.as_deref()).map(preparer).ok_or_else(absent)
    }

    pub(crate) fn whisper(&self) -> Result<Command, Erreur> {
        commande(self.whisper.as_deref()).ok_or_else(whisper_absent)
    }

    pub(crate) fn curl(&self) -> Result<Command, Erreur> {
        commande(self.curl.as_deref()).ok_or_else(curl_absent)
    }
}

pub(crate) fn whisper_absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque whisper.cpp, le programme qui écoute les paroles. Il vient avec Régie : réinstalle-la."))
}

pub(crate) fn curl_absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque curl, le programme qui télécharge. Choisis le modèle parmi tes fichiers, ou installe curl, puis relance Régie."))
}

fn absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque FFmpeg, le programme qui lit et convertit les vidéos. Il vient avec Régie : réinstalle-la."))
}

fn commande(programme: Option<&Path>) -> Option<Command> {
    programme.map(Command::new)
}

fn preparer(mut commande: Command) -> Command {
    commande.args(["-v", "error"]).args(ENTREE_SURE);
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

/// Lance et attend la fin. `sortie` reçoit ce que le programme écrit, 10 Mo au plus.
pub(crate) fn executer(commande: Command, duree_max: Duration, arret: &AtomicBool, mut sortie: impl FnMut(&[u8])) -> Result<(), Echec> {
    let mut total = 0;
    let mut borner = |morceau: &[u8]| {
        total += morceau.len();
        if total > SORTIE_MAX {
            return Err(Echec::Refuse);
        }
        sortie(morceau);
        Ok(())
    };
    executer_en_flux(commande, duree_max, arret, None, &mut borner).map(|_| ())
}

/// Ce que le programme lit : on lui remplit un morceau à la fois ; laissé vide, c'est la fin.
pub(crate) type Entree<'e> = Option<&'e mut dyn FnMut(&mut Vec<u8>) -> Result<(), Echec>>;

enum Nouvelle {
    Dit(Vec<u8>),
    AFaim,
}

/// Nourri et lu au fil de l'eau, sans rien garder : c'est à `sortie` de borner ce qu'elle accepte. Rend la fin de ses plaintes.
pub(crate) fn executer_en_flux(commande: Command, duree_max: Duration, arret: &AtomicBool, entree: Entree<'_>, sortie: &mut dyn FnMut(&[u8]) -> Result<(), Echec>) -> Result<String, Echec> {
    mener(commande, duree_max, arret, entree, sortie, &mut |_| Ok(()))
}

/// Un programme qui ne dit son avancée que dans ses plaintes, ou dans la taille de ce qu'il écrit : `guet` voit la fin de ses
/// plaintes vingt fois par seconde, et l'arrête s'il refuse. Ce qu'il dit d'autre se perd.
pub(crate) fn executer_en_guettant(commande: Command, duree_max: Duration, arret: &AtomicBool, guet: &mut dyn FnMut(&[u8]) -> Result<(), Echec>) -> Result<(), Echec> {
    mener(commande, duree_max, arret, None, &mut |_| Ok(()), guet).map(drop)
}

fn mener(mut commande: Command, duree_max: Duration, arret: &AtomicBool, mut entree: Entree<'_>, sortie: &mut dyn FnMut(&[u8]) -> Result<(), Echec>, guet: &mut dyn FnMut(&[u8]) -> Result<(), Echec>) -> Result<String, Echec> {
    commande.stdin(if entree.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut commande, CREATE_NO_WINDOW);
    }
    let echeance = Instant::now() + duree_max;
    let doit_finir = || if arret.load(Ordering::Relaxed) { Err(Echec::Arrete) } else if Instant::now() > echeance { Err(Echec::TropLong) } else { Ok(()) };
    doit_finir()?;
    let mut enfant = Enfant(commande.spawn().map_err(|panne| if panne.kind() == ErrorKind::NotFound { Echec::Absent } else { Echec::Disque(panne) })?);
    let (Some(dit), Some(plaint)) = (enfant.0.stdout.take(), enfant.0.stderr.take()) else { return Err(Echec::Refuse) };
    // Chaque tube a son fil : ce fil-ci ne lit ni n'écrit jamais dans un tube, qui pourrait le retenir après un arrêt.
    let (envoi, reception) = sync_channel(4);
    let (plaintes, tout_lu) = garder_la_fin(plaint)?;
    let lire = || plaintes.lock().unwrap_or_else(|e| e.into_inner());
    let mut bouche = enfant.0.stdin.take().map(|tube| nourrir(tube, envoi.clone())).transpose()?;
    ecouter(dit, envoi)?;
    loop {
        doit_finir()?;
        guet(&lire())?;
        match reception.recv_timeout(REGARD) {
            Ok(Nouvelle::Dit(morceau)) => sortie(&morceau)?,
            Ok(Nouvelle::AFaim) => {
                let mut morceau = Vec::new();
                if let Some(remplir) = entree.as_mut() {
                    remplir(&mut morceau)?;
                }
                // Il attend ce morceau : l'envoi ne bloque pas. Plus rien à donner : lâcher la bouche ferme le tube.
                bouche = bouche.filter(|b| !morceau.is_empty() && b.send(morceau).is_ok());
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
    // Un programme lancé par le programme pourrait garder ce tube ouvert : on ne l'attend pas pour toujours.
    let _lu_ou_pas = tout_lu.recv_timeout(Duration::from_secs(1));
    let plaintes = String::from_utf8_lossy(&lire()).into_owned();
    if fin.success() {
        return Ok(plaintes);
    }
    // Le seul refus qui vient du disque et pas du fichier : il se dit autrement.
    if plaintes.contains("No space left") { Err(Echec::Disque(ErrorKind::StorageFull.into())) } else { Err(Echec::Refuse) }
}

fn ecouter(mut dit: ChildStdout, envoi: SyncSender<Nouvelle>) -> io::Result<()> {
    Builder::new().spawn(move || {
        let mut morceau = vec![0; MORCEAU];
        // Une lecture ratée ferme le tube : le programme échoue, et c'est son code de fin qui le dit.
        while let Ok(lus @ 1..) = dit.read(&mut morceau) {
            if envoi.send(Nouvelle::Dit(morceau[..lus].to_vec())).is_err() {
                break;
            }
        }
    })?;
    Ok(())
}

fn nourrir(mut tube: ChildStdin, envoi: SyncSender<Nouvelle>) -> io::Result<SyncSender<Vec<u8>>> {
    let (donner, recevoir) = sync_channel::<Vec<u8>>(1);
    Builder::new().spawn(move || {
        while envoi.send(Nouvelle::AFaim).is_ok() {
            // Une écriture ratée : le programme est mort ou en a assez, et c'est encore son code de fin qui le dit.
            if !recevoir.recv().is_ok_and(|morceau| tube.write_all(&morceau).is_ok()) {
                break;
            }
        }
    })?;
    Ok(donner)
}

/// Elles se lisent pendant que le programme tourne encore.
type Plaintes = Arc<Mutex<Vec<u8>>>;

/// La fin et pas le début : c'est là que FFmpeg dit pourquoi il échoue, et qu'il écrit ses mesures. Lu en même temps que
/// le reste : un programme dont personne ne lit les plaintes finit par se bloquer.
fn garder_la_fin(mut plaint: ChildStderr) -> io::Result<(Plaintes, Receiver<()>)> {
    let (dire, tout_lu) = sync_channel(1);
    let plaintes = Arc::new(Mutex::new(Vec::new()));
    let gardees = Arc::clone(&plaintes);
    Builder::new().spawn(move || {
        let mut morceau = vec![0; MORCEAU];
        while let Ok(lus @ 1..) = plaint.read(&mut morceau) {
            let mut fin = gardees.lock().unwrap_or_else(|e| e.into_inner());
            fin.extend_from_slice(&morceau[..lus]);
            let trop = fin.len().saturating_sub(PLAINTES_MAX);
            fin.drain(..trop);
        }
        dire.send(())
    })?;
    Ok((plaintes, tout_lu))
}

/// Rend ce que dit un programme ligne par ligne, où que tombent les morceaux.
pub(crate) fn par_ligne(mut geste: impl FnMut(&str) -> Result<(), Echec>) -> impl FnMut(&[u8]) -> Result<(), Echec> {
    let mut reste = Vec::new();
    move |morceau| {
        reste.extend_from_slice(morceau);
        let Some(fin) = reste.iter().rposition(|o| *o == b'\n') else { return if reste.len() > MORCEAU { Err(Echec::Refuse) } else { Ok(()) } };
        String::from_utf8_lossy(&reste[..fin]).lines().try_for_each(&mut geste)?;
        reste.drain(..=fin);
        Ok(())
    }
}
