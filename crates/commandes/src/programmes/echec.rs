//! Pourquoi un programme n'a pas rendu son travail, et comment le dire.
use crate::erreurs::{disque, refus};
use regie_formats::{CodeErreur, Erreur};
use regie_langues::dit;
use std::io;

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

pub(crate) fn whisper_absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque whisper.cpp, le programme qui écoute les paroles. Il vient avec Régie : réinstalle-la."))
}

pub(crate) fn curl_absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque curl, le programme qui télécharge. Choisis le modèle parmi tes fichiers, ou installe curl, puis relance Régie."))
}

pub(super) fn absent() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Il manque FFmpeg, le programme qui lit et convertit les vidéos. Il vient avec Régie : réinstalle-la."))
}
