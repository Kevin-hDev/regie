//! Les publications et leurs chiffres, tels que Metricool les donne. Une seule réponse manque : rien n'est gardé.
use regie_langues::dit;
use super::chiffres::{noter, par_lien, TABLEAUX};
use super::liens::propre;
use super::serveur::{Lecture, Serveur};
use crate::erreurs::refus;
use crate::horloge::{date, millis, relue};
use crate::travaux::Suivi;
use regie_formats::bornes::{PUBLICATIONS_MAX, PUBLICATION_CARACTERES};
use regie_formats::{CodeErreur, Erreur, EtatPublication, PublicationLue, PublicationReseau, Reseau};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(super) type Publications = BTreeMap<String, PublicationLue>;

const JOUR_MS: u64 = 24 * 60 * 60 * 1000;
const EN_ARRIERE_MS: u64 = 365 * JOUR_MS;
const EN_AVANT_MS: u64 = 180 * JOUR_MS;
/// En dessous, la réponse n'est plus trop longue : Metricool refuse pour une autre raison.
const MORCEAU_MIN_MS: u64 = JOUR_MS;
const MARQUES_MAX: usize = 50;
pub(super) const TITRE_CARACTERES: usize = 200;

/// En millisecondes.
#[derive(Clone, Copy)]
struct Periode {
    de: u64,
    a: u64,
}

impl Periode {
    /// Les deux moitiés partagent leur instant commun : une publication lue deux fois n'en fait qu'une, une oubliée serait perdue.
    fn moities(self) -> [Self; 2] {
        let milieu = self.de + (self.a - self.de) / 2;
        [Self { a: milieu, ..self }, Self { de: milieu, ..self }]
    }
}

/// Metricool veut le décalage en toutes lettres.
fn ecrite(instant: u64) -> String {
    date(instant).replace('Z', "+00:00")
}

pub(super) fn incomplet() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Metricool a répondu autrement que prévu. Rien n'a changé dans Régie. Recommence plus tard."))
}

fn refusee() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Metricool n'a pas pu donner tout ce que Régie lui demande. Rien n'a changé dans Régie. Recommence plus tard."))
}

/// Metricool refuse une réponse trop longue (25 000 jetons le 27 décembre 2026) : la période se coupe alors en deux, jusqu'à ce que chaque morceau passe.
/// `part` est ce que cette période pèse dans le travail.
fn par_morceaux(serveur: &mut Serveur<'_>, quoi: Lecture, periode: Periode, part: f64, demande: &dyn Fn(Periode) -> Value, avancer: &mut dyn FnMut(f64) -> Result<(), Erreur>) -> Result<Vec<Value>, Erreur> {
    if let Some(lu) = serveur.lire(quoi, &demande(periode))? {
        avancer(part)?;
        return Ok(vec![lu]);
    }
    if periode.a - periode.de <= MORCEAU_MIN_MS {
        return Err(refusee());
    }
    let mut lus = Vec::new();
    for moitie in periode.moities() {
        lus.extend(par_morceaux(serveur, quoi, moitie, part / 2.0, demande, avancer)?);
    }
    Ok(lus)
}

/// Du plus loin que Régie regarde, à la dernière programmation possible.
pub(super) fn tout(serveur: &mut Serveur<'_>, suivi: &Suivi<'_>) -> Result<Publications, Erreur> {
    let maintenant = millis();
    let passe = Periode { de: maintenant.saturating_sub(EN_ARRIERE_MS), a: maintenant };
    let periode = Periode { a: maintenant + EN_AVANT_MS, ..passe };
    let reponse = serveur.lire(Lecture::Marques, &json!({}))?.ok_or_else(refusee)?;
    let marques = liste(&reponse)?;
    // Un compte a toujours une marque : sans aucune, tout passerait pour retiré.
    if marques.is_empty() {
        return Err(incomplet());
    }
    if marques.len() > MARQUES_MAX {
        return Err(refus(CodeErreur::HorsLimites, &dit!("Ton Metricool a plus de {MARQUES_MAX} marques. Régie n'en lit pas autant.")));
    }
    let etapes = (marques.len() * (1 + TABLEAUX.len())).max(1) as f64;
    let (mut faites, mut publications) = (0.0, Publications::new());
    let mut avancer = |de: f64| {
        faites += de;
        suivi.avancer(faites / etapes);
        suivi.continuer()
    };
    let mut tableaux = Vec::new();
    for marque in marques {
        let numero_de_marque = marque.get("id").and_then(cle).ok_or_else(incomplet)?;
        let demande = |p: Periode| json!({ "brandId": numero_de_marque, "fromDate": ecrite(p.de), "toDate": ecrite(p.a), "timezone": "UTC" });
        for lues in par_morceaux(serveur, Lecture::Publications, periode, 1.0, &demande, &mut avancer)? {
            for brute in liste(&lues)? {
                publications.extend(publication(brute)?);
            }
        }
        for tableau in &TABLEAUX {
            if marque.pointer(&format!("/networksData/{}", tableau.branche)).is_none_or(Value::is_null) {
                avancer(1.0)?;
                continue;
            }
            let colonnes: Vec<&str> = [tableau.date, tableau.lien, tableau.texte].into_iter().chain(tableau.mesures.iter().map(|(nom, _)| *nom)).collect();
            let demande = |p: Periode| json!({ "brandId": numero_de_marque, "from": ecrite(p.de), "to": ecrite(p.a), "metrics": colonnes });
            let lus = par_morceaux(serveur, Lecture::Chiffres, passe, 1.0, &demande, &mut avancer)?;
            tableaux.extend(lus.into_iter().map(|lu| (tableau, lu)));
        }
    }
    // Après toutes les publications : une ligne de chiffres sans la sienne en devient une.
    let mut par_lien = par_lien(&publications);
    for (tableau, reponse) in &tableaux {
        noter(tableau, reponse, &mut publications, &mut par_lien)?;
    }
    if publications.len() > PUBLICATIONS_MAX {
        let mut dates: Vec<_> = publications.values().map(|p| p.le.clone()).collect();
        dates.sort_unstable_by(|a, b| b.cmp(a));
        let limite = dates.swap_remove(PUBLICATIONS_MAX);
        publications.retain(|_, p| p.le > limite);
    }
    Ok(publications)
}

fn liste(reponse: &Value) -> Result<&Vec<Value>, Erreur> {
    reponse.get("data").and_then(Value::as_array).ok_or_else(incomplet)
}

/// Un numéro, écrit en chiffres ou en texte.
fn cle(valeur: &Value) -> Option<String> {
    let texte = valeur.as_u64().map(|n| n.to_string()).or_else(|| valeur.as_str().map(str::to_owned))?;
    (!texte.is_empty() && texte.len() <= 100 && texte.bytes().all(|o| o.is_ascii_alphanumeric() || o == b'-')).then_some(texte)
}

pub(super) fn court(texte: &str, max: usize) -> String {
    texte.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect()
}

/// None : un brouillon, ou sur des réseaux que Régie ne suit pas. Une publication illisible arrête la lecture : écartée, elle passerait pour retirée.
fn publication(brute: &Value) -> Result<Option<(String, PublicationLue)>, Erreur> {
    let texte = |chemin: &str| brute.pointer(chemin).and_then(Value::as_str).unwrap_or_default();
    if brute.get("draft").and_then(Value::as_bool) == Some(true) {
        return Ok(None);
    }
    let reseaux = brute.get("providers").and_then(Value::as_array).ok_or_else(incomplet)?.iter().filter_map(|p| Some((reseau(p.get("network")?.as_str()?)?, sur_un_reseau(p)))).collect::<BTreeMap<_, _>>();
    if reseaux.is_empty() {
        return Ok(None);
    }
    let numero = brute.get("id").and_then(cle).ok_or_else(incomplet)?;
    // Demandée en temps universel, l'heure revient sans le dire.
    let le = texte("/publicationDate/dateTime").get(..19).and_then(|le| relue(&format!("{le}Z"))).ok_or_else(incomplet)?;
    let titre = ["/youtubeData/title", "/tiktokData/title"].map(texte).into_iter().find(|t| !t.trim().is_empty()).unwrap_or_default();
    Ok(Some((numero, PublicationLue { le, titre: court(titre, TITRE_CARACTERES), texte: court(texte("/text"), PUBLICATION_CARACTERES), reseaux })))
}

fn reseau(nom: &str) -> Option<Reseau> {
    Some(match nom.to_ascii_lowercase().as_str() {
        "instagram" => Reseau::Instagram,
        "tiktok" => Reseau::Tiktok,
        "youtube" => Reseau::Youtube,
        "facebook" => Reseau::Facebook,
        "linkedin" => Reseau::Linkedin,
        "twitter" | "x" => Reseau::X,
        _ => return None,
    })
}

fn sur_un_reseau(brut: &Value) -> PublicationReseau {
    let texte = |nom: &str| brut.get(nom).and_then(Value::as_str).unwrap_or_default();
    let statut = texte("status").to_ascii_uppercase();
    let etat = match statut.as_str() {
        "PUBLISHED" => EtatPublication::EnLigne,
        s if s.contains("ERROR") || s.contains("FAIL") => EtatPublication::Echouee,
        _ => EtatPublication::Programmee,
    };
    let lien = if etat == EtatPublication::EnLigne { propre(texte("publicUrl")) } else { String::new() };
    PublicationReseau { etat, lien, chiffres: None }
}
