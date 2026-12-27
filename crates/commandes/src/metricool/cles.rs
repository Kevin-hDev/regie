//! La connexion à Metricool, dans le trousseau de l'ordinateur et nulle part ailleurs.
use regie_langues::dit;
use crate::coffre::{Coffre, Secret};
use crate::erreurs::refus;
use crate::fewchat::trousseau;
use regie_formats::{CodeErreur, Erreur};
use serde::{Deserialize, Serialize};

/// Le trousseau du Mac refuse un peu moins de 2 000 octets sous un même nom (mesuré le 26 décembre 2026), Windows 2 560.
const MORCEAU: usize = 1_200;
const MORCEAUX: u8 = 8;

/// Sans `Debug` : rien ne doit pouvoir l'écrire dans une trace.
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Cles {
    /// Le numéro que Metricool a donné à ce Régie-là.
    pub client: String,
    /// Régie n'en demande pas ; certains services en donnent un quand même, et le veulent ensuite.
    #[serde(default)]
    pub secret_client: Option<String>,
    pub acces: String,
    /// null : Metricool n'a pas dit quand il finit.
    #[serde(default)]
    pub fin: Option<String>,
    #[serde(default)]
    pub renouvellement: Option<String>,
}

fn refuse() -> Erreur {
    refus(CodeErreur::Interne, trousseau())
}

impl Cles {
    pub(super) fn garder(&self, coffre: &dyn Coffre) -> Result<(), Erreur> {
        let texte = serde_json::to_string(self).map_err(|_| refuse())?;
        // Les clés ne contiennent que des caractères simples : un morceau n'en coupe jamais un en deux.
        let morceaux: Vec<&str> = texte.as_bytes().chunks(MORCEAU).filter_map(|m| std::str::from_utf8(m).ok()).collect();
        if !texte.is_ascii() || morceaux.len() > usize::from(MORCEAUX) {
            return Err(refus(CodeErreur::Interne, dit!("Metricool a donné une connexion que ton ordinateur ne peut pas garder. Rien n'a été rangé.")));
        }
        let range = (0..MORCEAUX).try_for_each(|rang| match morceaux.get(usize::from(rang)) {
            Some(morceau) => coffre.garder(Secret::Metricool(rang), morceau),
            None => coffre.oublier(Secret::Metricool(rang)),
        });
        range.map_err(|_| refuse())
    }

    /// None : elle n'y est pas, ou pas en entier.
    pub(super) fn lire(coffre: &dyn Coffre) -> Result<Option<Self>, Erreur> {
        let mut texte = String::new();
        for rang in 0..MORCEAUX {
            match coffre.lire(Secret::Metricool(rang)).map_err(|_| refuse())? {
                Some(morceau) => texte.push_str(&morceau),
                None => break,
            }
        }
        Ok(serde_json::from_str(&texte).ok())
    }

    pub(super) fn oublier(coffre: &dyn Coffre) -> Result<(), Erreur> {
        (0..MORCEAUX).try_for_each(|rang| coffre.oublier(Secret::Metricool(rang))).map_err(|_| refuse())
    }
}
