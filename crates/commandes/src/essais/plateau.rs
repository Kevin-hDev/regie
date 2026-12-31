//! De vrais petits médias, fabriqués une fois pour toute la suite, et ce qu'on demande aux médias.
use super::fabrique::attendre;
use super::*;
use regie_formats::{Evenement, EtatTravail, GenreTravail, Travail, VideoDetail, VideoVue};
use std::process::{Command, Stdio};
use std::sync::{mpsc, OnceLock};

/// Ceux du `PATH`, donc ceux qu'on y met pour l'essai : livrés avec l'appli, ou installés.
pub(crate) const FFMPEG: &str = "ffmpeg";
pub(crate) const FFPROBE: &str = "ffprobe";

pub(super) fn programmes() -> Programmes {
    Programmes { ffmpeg: Some(FFMPEG.into()), ffprobe: Some(FFPROBE.into()), ..Default::default() }
}

pub(super) fn fabriquer(sortie: &Path, arguments: &str) {
    let fait = Command::new(FFMPEG).args(["-v", "error", "-nostdin", "-y"]).args(arguments.split_whitespace()).arg(sortie).stdin(Stdio::null()).status().unwrap();
    assert!(fait.success(), "{arguments}");
}

/// `film.mp4` : 2 s, 320×180, 25 images par seconde, avec du son. `debout.mp4` : le même, tourné. `son.m4a`. `couverture.jpg`.
pub(super) fn medias() -> &'static Path {
    static MEDIAS: OnceLock<TempDir> = OnceLock::new();
    MEDIAS.get_or_init(|| {
        let dossier = tempfile::tempdir().unwrap();
        let ici = |nom: &str| dossier.path().join(nom);
        fabriquer(&ici("film.mp4"), "-f lavfi -i testsrc2=s=320x180:r=25:d=2 -f lavfi -i sine=d=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest");
        fabriquer(&ici("debout.mp4"), &format!("-display_rotation 90 -i {} -c copy", ici("film.mp4").display()));
        fabriquer(&ici("son.m4a"), "-f lavfi -i sine=d=1 -c:a aac");
        fabriquer(&ici("couverture.jpg"), "-f lavfi -i color=red:s=64x64 -frames:v 1");
        dossier
    }).path()
}

pub(super) fn media(nom: &str) -> Vec<u8> {
    fs::read(medias().join(nom)).unwrap()
}

#[cfg(unix)]
pub(super) fn script(place: &Path, lignes: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    fs::write(place, format!("#!/bin/sh\n{lignes}\n")).unwrap();
    fs::set_permissions(place, fs::Permissions::from_mode(0o755)).unwrap();
    place.to_owned()
}

/// Un faux FFmpeg qui note son numéro, écrit un début de fichier quand il en a un à écrire, puis ne finit jamais.
#[cfg(unix)]
pub(super) fn ffmpeg_sans_fin(dossier: &Path) -> (Programmes, PathBuf) {
    let numero = dossier.join("numero");
    let faux = script(&dossier.join("ffmpeg"), &format!("for sortie; do :; done\n[ \"$sortie\" = - ] || echo debut > \"$sortie\"\necho $$ > '{}'\nexec sleep 60", numero.display()));
    (Programmes { ffmpeg: Some(faux), ffprobe: Some(FFPROBE.into()), ..Default::default() }, numero)
}

/// FFprobe, mais qui se bloque après `sains` appels, tant que le fichier `bloque` existe. Il note alors son numéro.
#[cfg(unix)]
pub(super) fn ffprobe_blocable(dossier: &Path, sains: usize) -> (Programmes, PathBuf, PathBuf) {
    let (bloque, numero) = (dossier.join("bloque"), dossier.join("numero"));
    fs::write(&bloque, "").unwrap();
    let appels = dossier.join("appels");
    let lignes = format!("echo un >> '{0}'\nif [ -e '{1}' ] && [ $(wc -l < '{0}') -gt {sains} ]; then echo $$ > '{2}'; exec sleep 60; fi\nexec {FFPROBE} \"$@\"", appels.display(), bloque.display(), numero.display());
    let faux = script(&dossier.join("ffprobe"), &lignes);
    (Programmes { ffmpeg: Some(FFMPEG.into()), ffprobe: Some(faux), ..Default::default() }, bloque, numero)
}

/// Le vrai FFmpeg, qui attend tant que le fichier `bloque` existe : de quoi changer quelque chose pendant qu'il travaille.
#[cfg(unix)]
pub(super) fn ffmpeg_retenu(dossier: &Path) -> (Programmes, PathBuf, PathBuf) {
    let (bloque, numero) = (dossier.join("bloque"), dossier.join("numero"));
    let lignes = format!("echo $$ > '{}'\nwhile [ -e '{}' ]; do sleep 0.02; done\nexec {FFMPEG} \"$@\"", numero.display(), bloque.display());
    let faux = script(&dossier.join("ffmpeg"), &lignes);
    (Programmes { ffmpeg: Some(faux), ffprobe: Some(FFPROBE.into()), ..Default::default() }, bloque, numero)
}

/// Un FFmpeg qui trouve toujours le disque plein, et qui compte ses essais.
#[cfg(unix)]
pub(super) fn ffmpeg_sans_place(dossier: &Path) -> (Programmes, PathBuf) {
    let essais = dossier.join("essais");
    let faux = script(&dossier.join("ffmpeg"), &format!("echo un >> '{}'\necho 'No space left on device' >&2\nexit 1", essais.display()));
    (Programmes { ffmpeg: Some(faux), ffprobe: Some(FFPROBE.into()), ..Default::default() }, essais)
}

#[cfg(unix)]
pub(super) fn vivant(numero: &Path) -> bool {
    let numero = fs::read_to_string(numero).unwrap();
    Command::new("/bin/kill").args(["-0", numero.trim()]).stderr(Stdio::null()).status().unwrap().success()
}

impl Banc {
    pub(super) fn vue(&self, titre: &str) -> VideoVue {
        self.videos().into_iter().find(|v| v.titre == titre).unwrap_or_else(|| unreachable!("pas de vidéo « {titre} »"))
    }

    /// La vue quand elle est comme on l'attend.
    pub(super) fn vue_quand(&self, titre: &str, comme: impl Fn(&VideoVue) -> bool) -> VideoVue {
        attendre(titre, || Some(self.vue(titre)).filter(&comme))
    }

    /// Comme un écran : il ne redemande la liste que quand on lui annonce un changement.
    pub(super) fn vue_annoncee(&self, recu: &mpsc::Receiver<Evenement>, titre: &str, comme: impl Fn(&VideoVue) -> bool) -> VideoVue {
        loop {
            let annonce = recu.recv_timeout(std::time::Duration::from_secs(10)).unwrap_or_else(|_| unreachable!("jamais annoncé : {titre}"));
            if matches!(annonce, Evenement::Videos { .. }) {
                if let Some(vue) = Some(self.vue(titre)).filter(&comme) {
                    return vue;
                }
            }
        }
    }

    pub(super) fn detail(&self, titre: &str) -> VideoDetail {
        let id = self.vue(titre).id;
        let Reponse::Video(d) = self.ok(json!({ "type": "video", "video": id })) else { unreachable!() };
        *d
    }

    pub(super) fn travaux(&self) -> Vec<Travail> {
        let Reponse::Travaux(t) = self.ok(json!({ "type": "travaux" })) else { unreachable!() };
        t
    }

    pub(super) fn preparer(&self, titre: &str, chemin: &str) -> Result<Travail, Erreur> {
        match self.agir(json!({ "type": "preparer_lecture", "video": self.vue(titre).id, "chemin": chemin }))? {
            Reponse::PreparerLecture(t) => Ok(t),
            autre => unreachable!("{autre:?}"),
        }
    }

    /// L'état d'un travail une fois fini.
    pub(super) fn fin(&self, id: &Id) -> EtatTravail {
        attendre("la fin d'un travail", || self.travaux().into_iter().find(|t| t.id == *id).map(|t| t.etat).filter(|e| !matches!(e, EtatTravail::EnAttente | EtatTravail::EnCours { .. })))
    }

    /// Plus rien à mesurer ni à revoir.
    pub(super) fn au_calme(&self) {
        attendre("le calme", || self.travaux().iter().all(|t| t.genre != GenreTravail::Mesurer || matches!(t.etat, EtatTravail::Fini { .. })).then_some(()));
    }

    pub(super) fn ecouter(&self) -> mpsc::Receiver<Evenement> {
        let (envoi, recu) = mpsc::channel();
        self.regie.ecouter(Box::new(move |e| drop(envoi.send(e))));
        recu
    }
}

/// `(début, fin, lignes)`, relus du fichier comme le ferait un lecteur.
pub(in crate::essais) fn relire(srt: &str) -> Vec<(f64, f64, Vec<&str>)> {
    let instant = |texte: &str| {
        let nombres: Vec<f64> = texte.split([':', ',']).map(|n| n.parse().unwrap()).collect();
        nombres[0] * 3600.0 + nombres[1] * 60.0 + nombres[2] + nombres[3] / 1000.0
    };
    srt.split("\n\n").filter(|b| !b.is_empty()).enumerate().map(|(rang, bloc)| {
        let mut lignes = bloc.lines();
        assert_eq!(lignes.next(), Some((rang + 1).to_string().as_str()));
        let (de, a) = lignes.next().unwrap().split_once(" --> ").unwrap();
        (instant(de), instant(a), lignes.collect())
    }).collect()
}
