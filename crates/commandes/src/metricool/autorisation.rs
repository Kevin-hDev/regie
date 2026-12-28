//! L'accès donné par l'utilisateur dans son navigateur (OAuth) : Régie ne voit jamais son mot de passe, et ne demande que de lire.
use regie_langues::dit;
use super::cles::Cles;
use super::{muet, sans_curl};
use crate::demande_web::{DemandeWeb, ReponseWeb};
use crate::erreurs::refus;
use crate::horloge::{date, millis};
use crate::medias::hasard;
use crate::reperes::octets_de;
use crate::Regie;
use form_urlencoded::Serializer;
use regie_formats::{CodeErreur, Erreur};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

// Écrites ici et jamais demandées à Metricool : une réponse trafiquée ferait partir la connexion ailleurs.
const DEMANDER: &str = "https://app.metricool.com/oauth/authorize";
const ECHANGER: &str = "https://app.metricool.com/oauth/token";
const INSCRIRE: &str = "https://app.metricool.com/oauth/register";
pub(super) const SERVICE: &str = "https://ai.metricool.com/mcp";
const LIRE: &str = "mcp:read";
pub(super) const DUREE_MAX: Duration = Duration::from_secs(30);
const REPONSE_MAX: usize = 256 * 1024;
const CLE_CARACTERES: usize = 8_000;

pub(super) fn terminee() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Ta connexion à Metricool est terminée. Connecte Metricool à nouveau."))
}

fn inattendu() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Metricool a répondu autrement que prévu. Recommence plus tard."))
}

/// Une clé tient en caractères simples : rien d'autre ne va dans une demande ni dans le trousseau.
fn cle(texte: &str) -> Option<String> {
    (!texte.is_empty() && texte.len() <= CLE_CARACTERES && texte.bytes().all(|o| o.is_ascii_graphic())).then(|| texte.to_owned())
}

/// Ce que Régie garde pour elle le temps de la réponse.
pub(super) struct Demande {
    client: String,
    secret_client: Option<String>,
    retour: String,
    preuve: String,
    /// Reconnaît la réponse à cette demande-ci.
    pub etat: String,
}

impl Demande {
    /// `retours` : les adresses où l'utilisateur peut revenir, dans l'ordre où les proposer.
    pub(super) fn preparer(regie: &Regie, arret: &AtomicBool, retours: &[String]) -> Result<Self, Erreur> {
        for retour in retours {
            let fiche = json!({ "client_name": "Régie", "redirect_uris": [retour], "grant_types": ["authorization_code", "refresh_token"], "response_types": ["code"], "token_endpoint_auth_method": "none", "scope": LIRE });
            let reglages = vec![("header", "Content-Type: application/json".to_owned()), ("data-raw", fiche.to_string())];
            let reponse = demander(regie, arret, INSCRIRE, reglages)?;
            match reponse.code.as_str() {
                "200" | "201" => {}
                "400" | "403" | "422" => continue,
                _ => return Err(inattendu()),
            }
            let recue: Value = serde_json::from_str(&reponse.texte).map_err(|_| inattendu())?;
            let lire = |nom: &str| recue.get(nom).and_then(Value::as_str).and_then(cle);
            let client = lire("client_id").ok_or_else(inattendu)?;
            return Ok(Self { client, secret_client: lire("client_secret"), retour: retour.clone(), preuve: format!("{}{}", hasard(), hasard()), etat: hasard() });
        }
        Err(refus(CodeErreur::Occupe, dit!("Metricool n'accepte pas que Régie se connecte. Demande plutôt à ton IA de le lire et de tout noter ici.")))
    }

    /// La page de Metricool à ouvrir dans le navigateur.
    pub(super) fn adresse(&self) -> String {
        let mut questions = Serializer::new(String::new());
        questions.extend_pairs([("response_type", "code"), ("client_id", &self.client), ("redirect_uri", &self.retour), ("scope", LIRE), ("state", &self.etat)]);
        questions.extend_pairs([("code_challenge", defi(&self.preuve).as_str()), ("code_challenge_method", "S256"), ("resource", SERVICE)]);
        format!("{DEMANDER}?{}", questions.finish())
    }

    pub(super) fn echanger(self, regie: &Regie, arret: &AtomicBool, code: &str) -> Result<Cles, Erreur> {
        let champs = [("grant_type", "authorization_code"), ("code", code), ("redirect_uri", &self.retour), ("code_verifier", &self.preuve)];
        let cles = Cles { client: self.client, secret_client: self.secret_client, ..Cles::default() };
        obtenir(regie, arret, cles, &champs)?.ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Metricool n'a pas gardé ta réponse. Recommence la connexion.")))
    }
}

/// Une nouvelle clé avec l'ancienne. L'ancienne ne vaut plus rien ensuite : à ranger aussitôt.
/// L'arrêt du travail n'y touche pas : la réponse perdue, il faudrait se reconnecter. `DUREE_MAX` la borne.
pub(super) fn renouveler(regie: &Regie, cles: &Cles) -> Result<Cles, Erreur> {
    let ancien = cles.renouvellement.clone().ok_or_else(terminee)?;
    obtenir(regie, &AtomicBool::new(false), cles.clone(), &[("grant_type", "refresh_token"), ("refresh_token", &ancien)])?.ok_or_else(terminee)
}

/// Le défi montré d'avance ; seule la preuve, envoyée à la fin, le résout.
fn defi(preuve: &str) -> String {
    use base64::engine::{general_purpose::URL_SAFE_NO_PAD, Engine};
    URL_SAFE_NO_PAD.encode(octets_de(preuve.as_bytes()))
}

#[derive(Deserialize)]
struct Donnees {
    access_token: String,
    #[serde(default)]
    expires_in: Option<f64>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    scope: Option<String>,
}

/// None : Metricool a refusé cette demande.
fn obtenir(regie: &Regie, arret: &AtomicBool, cles: Cles, champs: &[(&str, &str)]) -> Result<Option<Cles>, Erreur> {
    let mut corps = Serializer::new(String::new());
    corps.extend_pairs(champs).append_pair("client_id", &cles.client).append_pair("resource", SERVICE);
    if let Some(secret) = &cles.secret_client {
        corps.append_pair("client_secret", secret);
    }
    let reponse = demander(regie, arret, ECHANGER, vec![("data-raw", corps.finish())])?;
    match reponse.code.as_str() {
        "200" => {}
        "400" | "401" | "403" => return Ok(None),
        _ => return Err(inattendu()),
    }
    let recues: Donnees = serde_json::from_str(&reponse.texte).map_err(|_| inattendu())?;
    if recues.scope.is_some_and(|portee| portee.contains("write")) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Metricool a donné le droit de changer ton compte, que Régie n'a pas demandé. Elle ne s'est pas connectée.")));
    }
    let fin = recues.expires_in.filter(|s| s.is_finite() && *s >= 0.0).map(|secondes| date(millis().saturating_add((secondes.min(1e9) * 1000.0) as u64)));
    let acces = cle(&recues.access_token).ok_or_else(inattendu)?;
    // Sans nouveau, l'ancien sert encore.
    let renouvellement = recues.refresh_token.as_deref().and_then(cle).or(cles.renouvellement);
    Ok(Some(Cles { acces, fin, renouvellement, ..cles }))
}

fn demander(regie: &Regie, arret: &AtomicBool, adresse: &str, mut reglages: Vec<(&'static str, String)>) -> Result<ReponseWeb, Erreur> {
    reglages.push(("header", "Accept: application/json".to_owned()));
    let demande = DemandeWeb { adresse, reglages, entete: "", duree_max: DUREE_MAX, taille_max: REPONSE_MAX };
    let reponse = demande.envoyer(regie, arret, sans_curl(), muet())?;
    if reponse.code.starts_with('5') || reponse.code == "429" { Err(muet()) } else { Ok(reponse) }
}

#[cfg(test)]
mod essais {
    /// L'exemple de la norme (RFC 7636, annexe B).
    #[test]
    fn le_defi_est_celui_de_la_norme() {
        assert_eq!(super::defi("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
