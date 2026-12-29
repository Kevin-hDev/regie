//! Ce qui a le droit d'entrer dans la bibliothèque, et la phrase qui dit pourquoi le reste n'y entre pas.
use regie_langues::dit;
use crate::erreurs::refus;
use crate::medias::{Image, Medias};
use crate::programmes::Echec;
use crate::reconnaitre::genre;
use crate::sources::{Depart, Ecart};
use regie_formats::bornes::ELEMENT_FICHIER_OCTETS;
use regie_formats::{CodeErreur, Erreur, Genre, Mesures, Rayon};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

pub(super) enum Refus {
    /// Ce fichier seulement ; la phrase le dit à l'utilisateur.
    Lui(String),
    /// Le lot entier s'arrête.
    Tous(Erreur),
}

impl From<Erreur> for Refus {
    fn from(erreur: Erreur) -> Self {
        // `dupliquer` ne le dit que d'un original qui bouge.
        if erreur.code == CodeErreur::ChangeAilleurs { Self::Lui(dit!("Il a changé pendant la copie. Recommence quand son export est fini.").into()) } else { Self::Tous(erreur) }
    }
}

fn lui(phrase: impl Into<String>) -> Refus {
    Refus::Lui(phrase.into())
}

impl Refus {
    /// Pour un fichier choisi seul : sa phrase suffit.
    pub(super) fn seul(self) -> Erreur {
        match self {
            Self::Lui(phrase) => refus(CodeErreur::FichierIllisible, &phrase),
            Self::Tous(erreur) => erreur,
        }
    }
}

pub(super) fn absent() -> Refus {
    lui(dit!("Il n'est plus là. Vérifie qu'il n'a pas été déplacé."))
}

/// Un vrai fichier, entier sur cet ordinateur, de `max` octets au plus.
pub(super) fn lisible(chemin: PathBuf, max: u64) -> Result<Depart, Refus> {
    let depart = Depart::lire(chemin).map_err(|ecart| match ecart {
        Ecart::Absent => absent(),
        Ecart::PasUnFichier => lui(dit!("C'est un dossier. Ouvre-le, puis choisis les fichiers qu'il contient.")),
        Ecart::EnLigne => lui(dit!("Il est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.")),
    })?;
    if depart.trace.octets == 0 {
        return Err(lui(dit!("Le fichier est vide.")));
    }
    if depart.trace.octets > max {
        let mo = max / (1024 * 1024);
        return Err(lui(if mo >= 1024 { dit!("Le fichier dépasse {} Go.", mo / 1024) } else { dit!("Le fichier dépasse {mo} Mo.") }));
    }
    File::open(&depart.chemin).map_err(|_| lui(dit!("L'ordinateur refuse de l'ouvrir. Vérifie que ton compte a le droit de le lire.")))?;
    Ok(depart)
}

fn pas_le_bon(rayon: Rayon) -> &'static str {
    if rayon == Rayon::Image { dit!("Ce n'est pas une image.") } else { dit!("Ce n'est pas un son.") }
}

pub(super) fn recevable(chemin: PathBuf, rayon: Rayon) -> Result<Depart, Refus> {
    let voulu = if rayon == Rayon::Image { Genre::Image } else { Genre::Son };
    let trouve = genre(&chemin);
    let depart = lisible(chemin, ELEMENT_FICHIER_OCTETS)?;
    if trouve == voulu { Ok(depart) } else { Err(lui(pas_le_bon(rayon))) }
}

/// Une extension se choisit : c'est le contenu qui décide. Sans FFmpeg ni FFprobe, elle suffit.
pub(super) fn verifier_le_contenu(medias: &Medias, rayon: Rayon, original: &Depart, image: &Image, arret: &AtomicBool) -> Result<Option<Mesures>, Refus> {
    let mesures = if rayon == Rayon::Image {
        // Déjà tirée, elle est prête quand la bibliothèque se réaffiche.
        medias.tirer_vignette(image, arret).map(|_| None)
    } else {
        // L'original : son extension aide FFprobe, et la copie n'en a pas encore.
        medias.mesurer_un(&original.chemin, arret).map(Some)
    };
    match mesures {
        Ok(Some(mesures)) if mesures.codec_son.is_none() => Err(lui(pas_le_bon(rayon))),
        Ok(mesures) => Ok(mesures),
        Err(Echec::Absent) => Ok(None),
        Err(Echec::Refuse) => Err(lui(if rayon == Rayon::Image { dit!("Régie n'arrive pas à lire cette image : elle est abîmée, ou trop grande.") } else { dit!("Aucun son ne s'y trouve. Le fichier est peut-être abîmé.") })),
        Err(Echec::TropLong) => Err(lui(dit!("Le lire prend trop longtemps. Copie-le d'abord sur cet ordinateur."))),
        Err(panne @ (Echec::Arrete | Echec::Disque(_))) => Err(Refus::Tous(panne.dire(""))),
    }
}
