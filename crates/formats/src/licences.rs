//! Ce que chaque licence exige, d'après son texte officiel, lu à la date écrite ici. Une seule autorité : les alertes, la
//! phrase d'attribution et les écrans la lisent tous.
use regie_langues::dit;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Licence {
    CreeeParMoi,
    CcBy,
    CcBySa,
    CcByNc,
    CcByNcSa,
    CcByNd,
    CcByNcNd,
    Cc0,
    DomainePublic,
    /// Bibliothèque audio de YouTube, licence standard.
    Youtube,
    /// Bibliothèque audio de YouTube, titre marqué « attribution requise ».
    YoutubeAttribution,
    Pixabay,
    Achat,
    Abonnement,
    AccordEcrit,
    Autre,
}

/// Celle des licences Creative Commons. Régie a lu la 4.0 ; les autres ont chacune leur texte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum VersionCc {
    #[serde(rename = "2.0")]
    Deux,
    #[serde(rename = "2.5")]
    DeuxCinq,
    #[serde(rename = "3.0")]
    Trois,
    #[default]
    #[serde(rename = "4.0")]
    Quatre,
}

impl VersionCc {
    pub fn numero(self) -> &'static str {
        match self {
            Self::Deux => "2.0",
            Self::DeuxCinq => "2.5",
            Self::Trois => "3.0",
            Self::Quatre => "4.0",
        }
    }
}

/// La licence telle que l'utilisateur l'a notée sur un élément.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LicenceNotee {
    pub licence: Licence,
    #[serde(default)]
    pub version_cc: VersionCc,
    /// Son nom, un numéro de commande, ce que dit l'accord. Exigée pour « autre ».
    #[serde(default)]
    pub precision: String,
    /// Dernier jour où elle vaut, AAAA-MM-JJ ; null si elle ne finit pas.
    #[serde(default)]
    pub fin: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Reglee {
    Oui,
    Non,
    /// Le texte ne le dit pas, ou il dépend de ce que l'utilisateur a signé : à lui de le lire.
    AVerifier,
}

/// Ce que Régie sait d'une licence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LicenceConnue {
    pub licence: Licence,
    pub nom: &'static str,
    /// Faut-il citer l'auteur ?
    pub citer: Reglee,
    /// L'usage commercial est-il permis ?
    pub commercial: Reglee,
    /// Peut-on diffuser une version modifiée ?
    pub modifier: Reglee,
    /// Le reste de ce que dit le texte, résumé.
    pub resume: &'static str,
    /// Le texte officiel ; null si c'est à l'utilisateur de garder le sien. Pour Creative Commons, celui de la 4.0.
    pub lien: Option<&'static str>,
    /// Le jour où nous l'avons lu, AAAA-MM-JJ.
    pub lu_le: Option<&'static str>,
}

const LU: &str = "2026-12-25";
fn cc() -> &'static str {
    dit!("Créditer l'auteur, donner le lien vers la licence et dire si le morceau a été modifié.")
}
fn cc_sa() -> &'static str {
    dit!("Créditer l'auteur, donner le lien vers la licence, dire si le morceau a été modifié, et diffuser la version modifiée sous la même licence.")
}
fn cc_nd() -> &'static str {
    dit!("Créditer l'auteur et donner le lien vers la licence. Creative Commons compte une musique posée sous une voix comme une version modifiée.")
}
fn libre() -> &'static str {
    dit!("Ne pas laisser croire que l'auteur soutient la vidéo. D'autres droits, comme le droit à l'image, peuvent rester.")
}

impl Licence {
    pub const TOUTES: [Self; 16] = [
        Self::CreeeParMoi, Self::CcBy, Self::CcBySa, Self::CcByNc, Self::CcByNcSa, Self::CcByNd, Self::CcByNcNd, Self::Cc0,
        Self::DomainePublic, Self::Youtube, Self::YoutubeAttribution, Self::Pixabay, Self::Achat, Self::Abonnement, Self::AccordEcrit, Self::Autre,
    ];

    /// Le morceau d'adresse et de nom propre à une licence Creative Commons : « by-nc-sa ».
    pub fn code_cc(self) -> Option<&'static str> {
        Some(match self {
            Self::CcBy => "by",
            Self::CcBySa => "by-sa",
            Self::CcByNc => "by-nc",
            Self::CcByNcSa => "by-nc-sa",
            Self::CcByNd => "by-nd",
            Self::CcByNcNd => "by-nc-nd",
            _ => return None,
        })
    }

    pub fn connue(self) -> LicenceConnue {
        use Reglee::{AVerifier, Non, Oui};
        let regles = |nom, citer, commercial, modifier, resume, lien: &'static str| LicenceConnue { licence: self, nom, citer, commercial, modifier, resume, lien: Some(lien), lu_le: Some(LU) };
        let a_toi = |nom, citer, commercial, modifier, resume| LicenceConnue { licence: self, nom, citer, commercial, modifier, resume, lien: None, lu_le: None };
        match self {
            Self::CreeeParMoi => a_toi(dit!("Créée par moi"), Non, Oui, Oui, dit!("Tu en es l'auteur.")),
            Self::CcBy => regles("Creative Commons BY", Oui, Oui, Oui, cc(), "https://creativecommons.org/licenses/by/4.0/deed.fr"),
            Self::CcBySa => regles("Creative Commons BY-SA", Oui, Oui, Oui, cc_sa(), "https://creativecommons.org/licenses/by-sa/4.0/deed.fr"),
            Self::CcByNc => regles("Creative Commons BY-NC", Oui, Non, Oui, cc(), "https://creativecommons.org/licenses/by-nc/4.0/deed.fr"),
            Self::CcByNcSa => regles("Creative Commons BY-NC-SA", Oui, Non, Oui, cc_sa(), "https://creativecommons.org/licenses/by-nc-sa/4.0/deed.fr"),
            Self::CcByNd => regles("Creative Commons BY-ND", Oui, Oui, Non, cc_nd(), "https://creativecommons.org/licenses/by-nd/4.0/deed.fr"),
            Self::CcByNcNd => regles("Creative Commons BY-NC-ND", Oui, Non, Non, cc_nd(), "https://creativecommons.org/licenses/by-nc-nd/4.0/deed.fr"),
            Self::Cc0 => regles(dit!("Creative Commons Zéro (CC0)"), Non, Oui, Oui, libre(), "https://creativecommons.org/publicdomain/zero/1.0/deed.fr"),
            Self::DomainePublic => regles(dit!("Domaine public"), Non, Oui, Oui, libre(), "https://creativecommons.org/publicdomain/mark/1.0/deed.fr"),
            Self::Youtube => regles(dit!("Bibliothèque audio de YouTube"), Non, AVerifier, AVerifier, dit!("La page permet de gagner de l'argent avec la vidéo sur YouTube. Elle n'accorde rien pour les autres réseaux."), "https://support.google.com/youtube/answer/3376882?hl=fr"),
            Self::YoutubeAttribution => regles(dit!("Bibliothèque audio de YouTube, avec attribution"), Oui, AVerifier, AVerifier, dit!("Recopier dans la description le texte d'attribution donné par YouTube. C'est un titre sous licence Creative Commons : ce texte dit laquelle."), "https://support.google.com/youtube/answer/3376882?hl=fr"),
            Self::Pixabay => regles("Pixabay", Non, Oui, Oui, dit!("Ne pas vendre ni distribuer le morceau seul. En cas de réclamation, arrêter de s'en servir. La page ne parle pas de Content ID."), "https://pixabay.com/service/terms/"),
            Self::Achat => a_toi(dit!("Achetée"), AVerifier, AVerifier, AVerifier, dit!("Ce que tu peux faire est écrit dans ta licence d'achat. Garde-la en preuve.")),
            Self::Abonnement => a_toi(dit!("Abonnement"), AVerifier, AVerifier, AVerifier, dit!("Ce que tu peux faire, et ce qui reste permis après la fin, est écrit dans ton contrat. Garde-le en preuve.")),
            Self::AccordEcrit => a_toi(dit!("Accord écrit de l'auteur"), AVerifier, AVerifier, AVerifier, dit!("Seul ce que l'accord écrit compte. Garde-le en preuve.")),
            Self::Autre => a_toi(dit!("Autre licence"), AVerifier, AVerifier, AVerifier, dit!("Note son nom, et garde son texte en preuve.")),
        }
    }
}
