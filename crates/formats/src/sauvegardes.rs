//! Les sauvegardes des données de Régie, gardées hors de son dossier.
use crate::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MotifSauvegarde {
    /// Faite toute seule, une par jour.
    Jour,
    /// Demandée.
    Main,
    /// L'état d'avant un retour : y revenir annule ce retour.
    Retour,
    /// Demandée par une IA.
    Ia,
    /// L'état d'avant un retour demandé par une IA : sans lui, ce que ce retour a défait est perdu.
    RetourIa,
}

impl MotifSauvegarde {
    pub const TOUS: [Self; 5] = [Self::Jour, Self::Main, Self::Retour, Self::Ia, Self::RetourIa];

    pub fn nom(self) -> &'static str {
        match self {
            Self::Jour => "jour",
            Self::Main => "main",
            Self::Retour => "retour",
            Self::Ia => "ia",
            Self::RetourIa => "retour-ia",
        }
    }
}

/// `AAAA-MM-JJTHH-MM-SS-<motif>` : l'instant, puis le motif. `None` : ce n'est pas le nom d'une sauvegarde.
pub fn lire_nom_sauvegarde(nom: &str) -> Option<(&str, MotifSauvegarde)> {
    let (instant, reste) = nom.split_at_checked(19)?;
    let forme = |(lu, attendu): (u8, u8)| if attendu == b'0' { lu.is_ascii_digit() } else { lu == attendu };
    let motif = MotifSauvegarde::TOUS.into_iter().find(|m| reste.strip_prefix('-') == Some(m.nom()))?;
    instant.bytes().zip(*b"0000-00-00T00-00-00").all(forme).then_some((instant, motif))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SauvegardeVue {
    /// À redonner tel quel pour y revenir.
    pub nom: String,
    pub faite_le: String,
    pub motif: MotifSauvegarde,
    pub octets: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SauvegardesVues {
    /// La plus récente d'abord.
    pub sauvegardes: Vec<SauvegardeVue>,
    /// Leur dossier sur cet ordinateur. Il n'existe pas avant la première.
    pub a_lieu: String,
}

/// Un retour commencé, noté dans `reglages.json` avant que le premier fichier change : coupé, il se refait depuis le début.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetourEnCours {
    /// L'atelier concerné : l'utilisateur a pu en ouvrir un autre depuis la coupure.
    pub atelier: Id,
    pub vers: String,
    /// L'état d'avant, si `vers` a disparu entre-temps.
    pub avant: String,
}

/// Une IA est revenue à une sauvegarde, et l'utilisateur n'a pas encore ouvert leur liste. Noté : Régie a pu tourner sans fenêtre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetourParIa {
    pub atelier: Id,
    pub le: String,
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn seule_la_forme_exacte_est_un_nom() {
        assert_eq!(lire_nom_sauvegarde("2026-12-27T08-05-09-retour"), Some(("2026-12-27T08-05-09", MotifSauvegarde::Retour)));
        for faux in ["", "..", "../2026-12-27T08-05-09-jour", "/2026-12-27T08-05-09-jour", "2026-12-27T08-05-09-jour/", "2026-12-27T08-05-09-jour/..", "2026-12-27T08-05-09", "2026-12-27T08-05-09-", "2026-12-27T08-05-09-JOUR", "2026-12-27T08:05:09-jour", "2026-12-27T08-05-0é-jour", "2026-12-27T08-05-09-jour\0"] {
            assert_eq!(lire_nom_sauvegarde(faux), None, "{faux:?}");
        }
    }
}
