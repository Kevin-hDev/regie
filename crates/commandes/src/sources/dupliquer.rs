//! Un fichier copié en entier sous un nom caché, puis posé sous le premier nom libre : jamais d'incomplet, jamais d'écrasé.
use regie_langues::dit;
use super::dans_le_nuage;
use super::releve::Trace;
use crate::ecriture::{pas, remettre_au_disque, retirer_temporaire};
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::reconnaitre::genre;
use regie_formats::bornes::{DEPOT_FICHIERS, VIDEOS_MAX};
use regie_formats::{CodeErreur, Erreur, Genre};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

const MORCEAU: usize = 1024 * 1024;

pub(crate) struct Depart {
    pub chemin: PathBuf,
    pub nom: String,
    pub trace: Trace,
}

/// Ce qui ne se copie pas : chaque domaine a ses mots pour le dire.
pub(crate) enum Ecart {
    Absent,
    /// Un dossier, un tube : rien qui se lise d'un bout à l'autre.
    PasUnFichier,
    EnLigne,
}

impl Depart {
    pub(crate) fn lire(chemin: PathBuf) -> Result<Self, Ecart> {
        let infos = chemin.metadata().map_err(|_| Ecart::Absent)?;
        if !infos.is_file() {
            return Err(Ecart::PasUnFichier);
        }
        if dans_le_nuage(&infos) {
            return Err(Ecart::EnLigne);
        }
        // Un point en tête cacherait la copie, et Régie ne la retrouverait plus.
        let nom = chemin.file_name().and_then(|n| n.to_str()).map(|n| n.trim_start_matches('.').to_owned()).ok_or(Ecart::Absent)?;
        Ok(Self { nom, trace: Trace::new(&infos), chemin })
    }
}

/// Ce que la copie a posé dans « Mes vidéos », repris si elle ne va pas au bout.
#[derive(Default)]
pub(super) struct Posees(pub Vec<PathBuf>);

impl Drop for Posees {
    fn drop(&mut self) {
        self.0.iter().for_each(|p| retirer_temporaire(p));
    }
}

/// Les vidéos et les sons parmi ce qu'on dépose. Une image ou un texte déposé avec eux ne fait pas une vidéo : laissé.
pub(super) fn departs(mut chemins: Vec<PathBuf>) -> Result<Vec<Depart>, Erreur> {
    chemins.sort();
    chemins.dedup();
    let mut departs = Vec::with_capacity(chemins.len());
    for chemin in chemins.into_iter().filter(|c| matches!(genre(c), Genre::Video | Genre::Son)) {
        match Depart::lire(chemin) {
            Ok(depart) => departs.push(depart),
            Err(Ecart::PasUnFichier) => {}
            Err(Ecart::Absent) => return Err(fichier_introuvable()),
            Err(Ecart::EnLigne) => return Err(refus(CodeErreur::FichierIllisible, dit!("Un de ces fichiers est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence."))),
        }
    }
    if departs.is_empty() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Il n'y a ni vidéo ni son à copier. Dépose des fichiers vidéo, ou ajoute leur dossier.")));
    }
    Ok(departs)
}

/// `suivre` voit passer chaque morceau, et arrête tout s'il refuse.
pub(crate) fn dupliquer(depart: &Depart, a_cote: &Path, mut suivre: impl FnMut(&[u8]) -> Result<(), Erreur>) -> Result<(), Erreur> {
    let mut source = File::open(&depart.chemin).map_err(disque)?;
    let mut copie = File::create_new(a_cote).map_err(disque)?;
    let mut morceau = vec![0; MORCEAU];
    let mut octets = 0;
    loop {
        let lus = source.read(&mut morceau).map_err(disque)?;
        if lus == 0 {
            break;
        }
        copie.write_all(&morceau[..lus]).and_then(|()| pas()).map_err(disque)?;
        octets += lus as u64;
        suivre(&morceau[..lus])?;
    }
    intact(depart, &source.metadata().map_err(disque)?, octets)?;
    remettre_au_disque(&copie).map_err(disque)
}

fn intact(depart: &Depart, apres: &fs::Metadata, octets: u64) -> Result<(), Erreur> {
    if Trace::new(apres) != depart.trace || octets != depart.trace.octets {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Un de ces fichiers a changé pendant la copie. Recommence quand son export est fini.")));
    }
    Ok(())
}

/// Au-delà, hors Mac, une copie du système ne se suivrait ni ne s'arrêterait assez vite.
const D_UNE_TRAITE: u64 = 200 * 1024 * 1024;

/// Comme `dupliquer`, mais par le système : sur Mac il clone, sans doubler la place. Il ne s'arrête pas en route.
pub(crate) fn cloner(depart: &Depart, a_cote: &Path, suivre: impl FnMut(&[u8]) -> Result<(), Erreur>) -> Result<(), Erreur> {
    if !cfg!(target_os = "macos") && depart.trace.octets > D_UNE_TRAITE {
        return dupliquer(depart, a_cote, suivre);
    }
    let octets = fs::copy(&depart.chemin, a_cote).map_err(disque)?;
    pas().map_err(disque)?;
    intact(depart, &depart.chemin.metadata().map_err(disque)?, octets)?;
    // La copie garde les droits de l'original, peut-être en lecture seule, et sa date : un temporaire ancien passerait pour un reste.
    let mut droits = a_cote.metadata().map_err(disque)?.permissions();
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut droits, 0o644);
    #[cfg(not(unix))]
    droits.set_readonly(false);
    fs::set_permissions(a_cote, droits).map_err(disque)?;
    let copie = File::options().write(true).open(a_cote).map_err(disque)?;
    copie.set_modified(std::time::SystemTime::now()).and_then(|()| remettre_au_disque(&copie)).map_err(disque)
}

/// Donne à la copie le nom de l'original, ou le premier libre, et sa date. `pris` : les noms à laisser, même absents du dossier.
pub(crate) fn nommer(depart: &Depart, a_cote: &Path, dossier: &Path, pris: impl Fn(&str) -> bool) -> io::Result<PathBuf> {
    // La date d'origine dit quel export est le plus récent. Seulement maintenant : un temporaire à la date ancienne
    // passerait pour un reste abandonné, sur un autre ordinateur qui partage ce dossier.
    File::options().write(true).open(a_cote)?.set_modified(depart.trace.modifie)?;
    nommer_libre(a_cote, &depart.nom, dossier, pris)
}

/// Sous le premier nom libre : « film.mp4 », « film 2.mp4 »…
pub(crate) fn nommer_libre(a_cote: &Path, nom: &str, dossier: &Path, pris: impl Fn(&str) -> bool) -> io::Result<PathBuf> {
    let (souche, extension) = nom.rsplit_once('.').unwrap_or((nom, ""));
    let premier = std::iter::once(nom.to_owned());
    for essai in premier.chain((2..).map(|n| format!("{souche} {n}.{extension}"))).filter(|nom| !pris(nom)).take(VIDEOS_MAX + DEPOT_FICHIERS) {
        let place = dossier.join(essai);
        // Un second nom pour le même fichier : refusé si la place est prise, là où un renommage l'écraserait.
        match fs::hard_link(a_cote, &place) {
            Ok(()) => {
                retirer_temporaire(a_cote);
                return Ok(place);
            }
            Err(_) if place.symlink_metadata().is_ok() => {}
            // Clé USB, disque réseau : pas de second nom possible.
            Err(_) => return fs::rename(a_cote, &place).map(|()| place),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn un_original_qui_change_pendant_le_clonage_est_refuse() {
        let dossier = tempfile::tempdir().unwrap();
        let chemin = dossier.path().join("a.mp4");
        fs::write(&chemin, "a").unwrap();
        let depart = departs(vec![chemin.clone()]).unwrap().remove(0);
        fs::write(&chemin, "ab").unwrap();
        assert!(cloner(&depart, &dossier.path().join(".x.regie-tmp"), |_| Ok(())).is_err());
    }

    #[test]
    fn la_copie_ne_prend_la_date_d_origine_qu_avec_son_nom() {
        let dossier = tempfile::tempdir().unwrap();
        let (chemin, a_cote) = (dossier.path().join("a.mp4"), dossier.path().join(".x.regie-tmp"));
        fs::write(&chemin, "a").unwrap();
        let ancienne = SystemTime::now() - Duration::from_secs(48 * 3600);
        File::options().write(true).open(&chemin).unwrap().set_modified(ancienne).unwrap();
        let depart = departs(vec![chemin]).unwrap().remove(0);
        dupliquer(&depart, &a_cote, |_| Ok(())).unwrap();
        crate::ecriture::effacer_les_restes(dossier.path()).unwrap();
        let posee = nommer(&depart, &a_cote, dossier.path(), |_| false).unwrap();
        assert!(posee.ends_with("a 2.mp4") && posee.metadata().unwrap().modified().unwrap() == depart.trace.modifie && !a_cote.exists());
    }
}
