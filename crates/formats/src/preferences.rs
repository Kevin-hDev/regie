//! Les habitudes de l'utilisateur sur cet ordinateur, gardées dans `reglages.json`.
use crate::bornes::{CACHE_GO, CACHE_GO_MAX, CACHE_GO_MIN, SAUVEGARDES, SAUVEGARDES_MAX, SAUVEGARDES_MIN, SOUS_TITRE_LIGNE_CARACTERES, SOUS_TITRE_LIGNE_MIN};
use crate::{CodeErreur, DroitIa, Erreur, Langue};
use regie_langues::dit;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PremierJour {
    #[default]
    SelonLaLangue,
    Lundi,
    Samedi,
    Dimanche,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FormatHeure {
    #[default]
    SelonLaLangue,
    H24,
    H12,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Theme {
    #[default]
    Sombre,
    Clair,
    /// Clair ou sombre, d'après les réglages de l'ordinateur.
    CommeLOrdinateur,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Preferences {
    /// Prévenir quand une IA pose une question.
    pub notifier_questions: bool,
    /// Quand un travail long se termine, bien ou mal.
    pub notifier_travaux: bool,
    /// Quand l'heure de sortie d'une vidéo arrive.
    pub notifier_sorties: bool,
    /// Quand une nouvelle version de Régie existe.
    pub notifier_version: bool,
    /// Fermer la fenêtre laisse Régie tourner.
    pub rester_ouverte: bool,
    pub theme: Theme,
    pub premier_jour: PremierJour,
    pub format_heure: FormatHeure,
    /// Proposée quand on écoute une vidéo. null : Régie la reconnaît.
    pub langue_parlee: Option<Langue>,
    /// Le plus long d'une ligne de sous-titre.
    pub sous_titres_caracteres: u8,
    /// Place laissée aux images et aux mesures que Régie sait refaire, en Go.
    pub cache_go: u8,
    /// De chaque motif : celles qu'on demande ne chassent pas celles des jours passés.
    pub sauvegardes_gardees: u8,
    /// Ce que l'utilisateur ne laisse pas faire à son IA. Vide : tout lui est permis.
    pub refus_ia: BTreeSet<DroitIa>,
}

/// Une à la fois : l'utilisateur et une IA ne s'écrasent pas.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "nom", content = "valeur", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum Preference {
    NotifierQuestions(bool),
    NotifierTravaux(bool),
    NotifierSorties(bool),
    NotifierVersion(bool),
    ResterOuverte(bool),
    Theme(Theme),
    PremierJour(PremierJour),
    FormatHeure(FormatHeure),
    LangueParlee(Option<Langue>),
    SousTitresCaracteres(u8),
    CacheGo(u8),
    SauvegardesGardees(u8),
    /// Toute la liste. Seul l'utilisateur la change.
    RefusIa(BTreeSet<DroitIa>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Autorisation {
    ADemander,
    Permises,
    /// Seuls les réglages de l'ordinateur peuvent la rendre.
    Refusees,
}

/// Ce que l'ordinateur tient lui-même : Régie le lui demande, et ne le note nulle part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OrdinateurVu {
    pub au_demarrage: bool,
    pub notifications: Autorisation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PreferencesVues {
    pub preferences: Preferences,
    /// null : cet ordinateur ne sait ni prévenir ni ouvrir Régie avec lui.
    pub ordinateur: Option<OrdinateurVu>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            notifier_questions: true,
            notifier_travaux: true,
            notifier_sorties: true,
            notifier_version: true,
            rester_ouverte: false,
            theme: Theme::default(),
            premier_jour: PremierJour::default(),
            format_heure: FormatHeure::default(),
            langue_parlee: None,
            sous_titres_caracteres: SOUS_TITRE_LIGNE_CARACTERES,
            cache_go: CACHE_GO,
            sauvegardes_gardees: SAUVEGARDES,
            refus_ia: BTreeSet::new(),
        }
    }
}

impl Preferences {
    /// `preference` : déjà vérifiée.
    pub fn poser(&mut self, preference: Preference) {
        match preference {
            Preference::NotifierQuestions(oui) => self.notifier_questions = oui,
            Preference::NotifierTravaux(oui) => self.notifier_travaux = oui,
            Preference::NotifierSorties(oui) => self.notifier_sorties = oui,
            Preference::NotifierVersion(oui) => self.notifier_version = oui,
            Preference::ResterOuverte(oui) => self.rester_ouverte = oui,
            Preference::Theme(theme) => self.theme = theme,
            Preference::PremierJour(jour) => self.premier_jour = jour,
            Preference::FormatHeure(format) => self.format_heure = format,
            Preference::LangueParlee(langue) => self.langue_parlee = langue,
            Preference::SousTitresCaracteres(nombre) => self.sous_titres_caracteres = nombre,
            Preference::CacheGo(go) => self.cache_go = go,
            Preference::SauvegardesGardees(nombre) => self.sauvegardes_gardees = nombre,
            Preference::RefusIa(refus) => self.refus_ia = refus,
        }
    }

    pub fn cache_octets(&self) -> u64 {
        u64::from(self.cache_go) * 1024 * 1024 * 1024
    }
}

/// Lu du disque : ce qui est inconnu ou hors bornes reprend sa valeur de départ, sans perdre le reste.
impl<'de> Deserialize<'de> for Preferences {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let mut lues = Self::default();
        let Value::Object(champs) = Value::deserialize(source)? else { return Ok(lues) };
        champs.into_iter().filter_map(connue).for_each(|preference| lues.poser(preference));
        Ok(lues)
    }
}

/// Illisible, la liste refuse tout : jamais elle ne rouvre ce que l'utilisateur a fermé. Un droit qu'une version plus récente
/// a ajouté s'ignore seul.
fn refuses(valeur: Value) -> BTreeSet<DroitIa> {
    let Value::Array(noms) = valeur else { return DroitIa::TOUS.into_iter().collect() };
    noms.into_iter().filter_map(|nom| serde_json::from_value(nom).ok()).collect()
}

fn connue((nom, valeur): <Map<String, Value> as IntoIterator>::Item) -> Option<Preference> {
    if nom == "refus_ia" {
        return Some(Preference::RefusIa(refuses(valeur)));
    }
    let preference: Preference = serde_json::from_value(json!({ "nom": nom, "valeur": valeur })).ok()?;
    preference.verifier().is_ok().then_some(preference)
}

impl Preference {
    pub(crate) fn verifier(&self) -> Result<(), Erreur> {
        let refus = |message: String| Err(Erreur::new(CodeErreur::DemandeInvalide, message));
        match self {
            Self::SousTitresCaracteres(n) if !(SOUS_TITRE_LIGNE_MIN..=SOUS_TITRE_LIGNE_CARACTERES).contains(n) => {
                refus(dit!("Une ligne de sous-titre a de {SOUS_TITRE_LIGNE_MIN} à {SOUS_TITRE_LIGNE_CARACTERES} caractères."))
            }
            Self::CacheGo(n) if !(CACHE_GO_MIN..=CACHE_GO_MAX).contains(n) => refus(dit!("La place maximale va de {CACHE_GO_MIN} à {CACHE_GO_MAX} Go.")),
            Self::SauvegardesGardees(n) if !(SAUVEGARDES_MIN..=SAUVEGARDES_MAX).contains(n) => {
                refus(dit!("Garde de {SAUVEGARDES_MIN} à {SAUVEGARDES_MAX} sauvegardes."))
            }
            _ => Ok(()),
        }
    }
}
