//! Le service que Metricool ouvre aux assistants (MCP). Régie n'y appelle que les trois outils de lecture nommés ici.
use regie_langues::dit;
use super::autorisation::{renouveler, terminee, DUREE_MAX, SERVICE};
use super::cles::Cles;
use super::lecture::court;
use super::{muet, sans_curl};
use crate::coffre::Coffre;
use crate::demande_web::{DemandeWeb, ReponseWeb};
use crate::erreurs::refus;
use crate::horloge::{date, millis};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur};
use serde_json::{json, Value};
use std::thread::sleep;
use std::time::Duration;

const VERSION: &str = "2025-06-18";
const REPONSE_MAX: usize = 8 * 1024 * 1024;
/// Pour toute une lecture, reprises et périodes recoupées comprises : au-delà, ce n'est plus un compte, c'est une réponse sans fin.
const DEMANDES_MAX: u32 = 5_000;
const OCTETS_EN_TOUT: usize = 128 * 1024 * 1024;
/// Une clé qui finit pendant la demande serait refusée pour rien.
const AVANCE_MS: u64 = 60_000;
const ESSAIS: u32 = 2;
const REPRISE: Duration = Duration::from_secs(1);
const RAISON_CARACTERES: usize = 300;

/// Metricool a aussi des outils qui écrivent : aucun n'est ici.
#[derive(Clone, Copy)]
pub(super) enum Lecture {
    Marques,
    Publications,
    Chiffres,
}

impl Lecture {
    fn nom(self) -> &'static str {
        match self {
            Self::Marques => "getBrandSettings",
            Self::Publications => "getScheduledPosts",
            Self::Chiffres => "getAnalyticsDataByMetrics",
        }
    }
}

pub(super) struct Serveur<'a> {
    regie: &'a Regie,
    coffre: &'a dyn Coffre,
    suivi: &'a Suivi<'a>,
    cles: Cles,
    /// Vides tant que Metricool ne les a pas donnés.
    session: String,
    version: String,
    numero: u64,
    demandes: u32,
    octets: usize,
}

fn incomprise() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Metricool a répondu autrement que prévu. Rien n'a changé dans Régie. Recommence plus tard."))
}

impl<'a> Serveur<'a> {
    pub(super) fn ouvrir(regie: &'a Regie, coffre: &'a dyn Coffre, suivi: &'a Suivi<'a>, cles: Cles) -> Result<Self, Erreur> {
        let mut serveur = Self { regie, coffre, suivi, cles, session: String::new(), version: String::new(), numero: 0, demandes: 0, octets: 0 };
        let bonjour = json!({ "protocolVersion": VERSION, "capabilities": {}, "clientInfo": { "name": "Regie", "version": regie.version_appli } });
        let recu = serveur.demander("initialize", &bonjour)?;
        serveur.version = recu.get("protocolVersion").and_then(Value::as_str).and_then(simple).unwrap_or_else(|| VERSION.into());
        serveur.envoyer(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(serveur)
    }

    /// `None` quand Metricool refuse cette demande-là. Refus et pannes laissent une trace qui nomme la demande.
    pub(super) fn lire(&mut self, quoi: Lecture, arguments: &Value) -> Result<Option<Value>, Erreur> {
        let lu = self.appeler(quoi, arguments);
        if let Err(panne) = &lu {
            self.suivi.noter("metricool_echec", format!("{} : {}", quoi.nom(), panne.message));
        }
        lu
    }

    fn appeler(&mut self, quoi: Lecture, arguments: &Value) -> Result<Option<Value>, Erreur> {
        let rendu = self.demander("tools/call", &json!({ "name": quoi.nom(), "arguments": arguments }))?;
        let texte: String = rendu.get("content").and_then(Value::as_array).into_iter().flatten().filter_map(|t| t.get("text")?.as_str()).collect();
        if rendu.get("isError").and_then(Value::as_bool) == Some(true) {
            self.suivi.noter("metricool_refuse", format!("{} : {}", quoi.nom(), court(&texte, RAISON_CARACTERES)));
            return Ok(None);
        }
        let lu = serde_json::from_str(&texte).ok().or_else(|| rendu.get("structuredContent").cloned());
        lu.filter(Value::is_object).map(Some).ok_or_else(incomprise)
    }

    fn demander(&mut self, methode: &str, parametres: &Value) -> Result<Value, Erreur> {
        self.numero += 1;
        let numero = self.numero;
        let reponse = self.envoyer(&json!({ "jsonrpc": "2.0", "id": numero, "method": methode, "params": parametres }))?;
        messages(&reponse.texte).into_iter().find(|m| m.get("id").and_then(Value::as_u64) == Some(numero)).and_then(|mut m| m.get_mut("result").map(Value::take)).ok_or_else(incomprise)
    }

    fn envoyer(&mut self, message: &Value) -> Result<ReponseWeb, Erreur> {
        let corps = message.to_string();
        if self.cles.fin.as_ref().is_some_and(|fin| *fin < date(millis() + AVANCE_MS)) {
            self.renouveler()?;
        }
        let mut renouvelee = false;
        let mut essai = 1;
        loop {
            if self.demandes >= DEMANDES_MAX || self.octets >= OCTETS_EN_TOUT {
                return Err(incomprise());
            }
            self.demandes += 1;
            let reponse = self.une_fois(&corps);
            self.octets += reponse.as_ref().map_or(0, |r| r.texte.len());
            match reponse.as_ref().map(|r| r.code.as_str()) {
                Ok("200" | "202" | "204") => return reponse,
                Ok("401") if !renouvelee => {
                    renouvelee = true;
                    self.renouveler()?;
                    continue;
                }
                Ok("401") => return Err(terminee()),
                Ok("403") => return Err(refus(CodeErreur::DemandeInvalide, dit!("Metricool refuse que Régie lise ce compte. Vérifie que ton abonnement le permet, puis connecte Metricool à nouveau."))),
                Ok(code) if !code.starts_with('5') && code != "429" => return Err(incomprise()),
                Err(panne) if !panne.reessayable => return reponse,
                _ if essai >= ESSAIS => return Err(muet()),
                _ => {}
            }
            essai += 1;
            sleep(REPRISE);
        }
    }

    fn une_fois(&mut self, corps: &str) -> Result<ReponseWeb, Erreur> {
        let mut entetes = vec![format!("Authorization: Bearer {}", self.cles.acces), "Content-Type: application/json".into(), "Accept: application/json, text/event-stream".into()];
        for (nom, valeur) in [("MCP-Protocol-Version", &self.version), ("Mcp-Session-Id", &self.session)] {
            if !valeur.is_empty() {
                entetes.push(format!("{nom}: {valeur}"));
            }
        }
        let mut reglages: Vec<_> = entetes.into_iter().map(|e| ("header", e)).collect();
        reglages.push(("data-raw", corps.to_owned()));
        let demande = DemandeWeb { adresse: SERVICE, reglages, entete: "mcp-session-id", duree_max: DUREE_MAX, taille_max: REPONSE_MAX };
        let reponse = demande.envoyer(self.regie, self.suivi.arret, sans_curl(), muet())?;
        if let Some(session) = simple(&reponse.entete) {
            self.session = session;
        }
        Ok(reponse)
    }

    /// Rangée avant de servir : l'ancienne ne vaut déjà plus rien, et la perdre obligerait l'utilisateur à se reconnecter.
    fn renouveler(&mut self) -> Result<(), Erreur> {
        self.cles = renouveler(self.regie, &self.cles)?;
        self.cles.garder(self.coffre)
    }
}

/// Ce que Metricool donne à redire dans chaque demande.
fn simple(texte: &str) -> Option<String> {
    (!texte.is_empty() && texte.len() <= 500 && texte.bytes().all(|o| o.is_ascii_graphic())).then(|| texte.to_owned())
}

/// Un seul message, ou un flux d'événements séparés par une ligne vide, dont les lignes `data:` font le message.
fn messages(texte: &str) -> Vec<Value> {
    if let Ok(seul) = serde_json::from_str(texte) {
        return vec![seul];
    }
    let texte = texte.replace("\r\n", "\n");
    let donnees = |bloc: &str| bloc.lines().filter_map(|l| l.strip_prefix("data:")).map(|l| l.strip_prefix(' ').unwrap_or(l)).collect::<Vec<_>>().join("\n");
    texte.split("\n\n").filter_map(|bloc| serde_json::from_str(&donnees(bloc)).ok()).collect()
}

#[cfg(test)]
mod essais {
    use super::messages;

    #[test]
    fn une_reponse_se_lit_seule_ou_en_flux() {
        assert_eq!(messages(r#"{"id":1}"#).len(), 1);
        let flux = "event: message\r\ndata: {\"id\":1,\r\ndata: \"result\":2}\r\n\r\n: attends\n\nevent: message\ndata:{\"id\":2}\n\n";
        let lus = messages(flux);
        assert_eq!(lus.iter().filter_map(|m| m["id"].as_u64()).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(lus[0]["result"], 2);
        assert!(messages("<html>non</html>").is_empty());
    }
}
