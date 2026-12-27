//! Ce que disent les pages de Fewchat. Ce sont des données étrangères : tout est borné, et ce qui manque reste vide.
use regie_langues::dit;
use super::messages::{liste as suite, messages, texte};
use crate::automations::FEWCHAT;
use regie_formats::bornes::*;
use regie_formats::{ContenuAutomation, Declencheur, EtatAutomation, GenreDeclencheur};
use serde_json::Value;

pub(super) struct Lue {
    pub contenu: ContenuAutomation,
    /// Toutes celles de ce Fewchat, elle comprise.
    pub toutes: Vec<u64>,
}

/// Ce que Fewchat écrit quand il n'a rien à montrer. Sans lui, une page sans automation est une page qu'on ne sait plus lire.
const RIEN: &str = "class=\"au-empty\"";

/// La première automation montrée, et les dossiers à ouvrir s'il n'y en a pas. None : ce n'est pas la liste de Fewchat.
pub(super) fn liste(html: &str) -> Option<(Option<u64>, Vec<&str>)> {
    if !html.contains("/admin/automations") {
        return None;
    }
    let premiere = html.split("href=\"/admin/flows/").skip(1).find_map(|suite| suite.split('"').next()?.parse().ok());
    if premiere.is_none() && !html.contains(RIEN) {
        return None;
    }
    // Déjà écrit pour une adresse par Fewchat ; un caractère qui n'y va pas l'écarte.
    let propre = |d: &&str| !d.is_empty() && d.len() <= 400 && d.bytes().all(|o| o.is_ascii_alphanumeric() || b"%+-_.~*".contains(&o));
    let dossiers = html.split("folder=").skip(1).filter_map(|suite| suite.split(['"', '&']).next()).filter(propre).collect();
    Some((premiere, dossiers))
}

pub(super) fn automation(html: &str) -> Option<Lue> {
    let (_, suite_du_html) = html.split_once("id=\"fe-data\"")?;
    let donnees = suite_du_html.split_once('>')?.1.split("</script>").next()?;
    let page: Value = serde_json::from_str(donnees).ok()?;
    let numero = page["id"].as_u64()?;
    let toutes: Vec<u64> = suite(&page["automations"]).filter_map(|a| a["id"].as_u64()).collect();
    // Elle se nomme parmi les autres : sinon la liste n'est plus là où on la lit, et il en manquerait.
    if !toutes.contains(&numero) {
        return None;
    }
    // Un brouillon à côté de la version en service : c'est elle que les gens reçoivent. Jamais mise en service, la « publiée » est vide.
    let graphe = if page["status"] != "draft" && page["published"].is_object() { &page["published"] } else { &page["graph"] };
    let depart = &graphe["trigger"];
    if !depart.is_object() {
        return None;
    }
    let sources: Vec<&Value> = std::iter::once(depart).chain(suite(&graphe["more"])).take(DECLENCHEURS_MAX).collect();
    let mut declencheurs: Vec<Declencheur> = sources.iter().map(|s| declencheur(s)).collect();
    if declencheurs.iter().any(|d| d.genre != GenreDeclencheur::Autre) {
        declencheurs.retain(|d| d.genre != GenreDeclencheur::Autre);
    }
    let mut reponses: Vec<String> = Vec::new();
    for reponse in sources.iter().flat_map(|s| s["public_reply"].as_str().unwrap_or_default().lines()) {
        let reponse = texte(reponse, AUTOMATION_TEXTE_CARACTERES);
        if !reponse.is_empty() && !reponses.contains(&reponse) && reponses.len() < REPONSES_MAX {
            reponses.push(reponse);
        }
    }
    let principal = match texte(page["link"].as_str().unwrap_or_default(), LIEN_CARACTERES) {
        vide if vide.is_empty() => vide,
        // Fewchat l'écrit sans son début.
        lien => format!("https://{lien}"),
    };
    // Avec le mot de passe de lecture seule, Fewchat ne compte que ses conversations d'essai.
    let compte = |quoi: &str| if page["ro"] == true { None } else { chiffre(&page["metrics"][quoi]) };
    let nom = nom(page["name"].as_str().unwrap_or_default());
    let contenu = ContenuAutomation {
        nom: if nom.is_empty() { dit!("Sans nom").into() } else { nom },
        outil: FEWCHAT.into(),
        etat: match page["status"].as_str() {
            Some("live") => EtatAutomation::EnService,
            Some("draft") => EtatAutomation::Brouillon,
            _ => EtatAutomation::Coupee,
        },
        declencheurs,
        compte: String::new(),
        abonnes_seulement: Some(suite(&graphe["nodes"]).any(|n| suite(&n["data"]["rules"]).any(|r| r["field"] == "follows"))),
        reponses,
        messages: messages(graphe, &principal),
        publication: publication(&sources, &page["media"]),
        lien: String::new(),
        video: None,
        creee_le: None,
        envoyes: compte("sends"),
        clics: compte("clicked"),
    };
    Some(Lue { contenu, toutes })
}

/// Une ligne, sans caractère de contrôle.
fn nom(brut: &str) -> String {
    texte(&brut.replace(char::is_control, " "), NOM_CARACTERES)
}

fn chiffre(valeur: &Value) -> Option<u64> {
    valeur.as_u64().filter(|n| *n <= CHIFFRE_MAX)
}

fn declencheur(source: &Value) -> Declencheur {
    let genre = match source["source"].as_str() {
        Some("comment") => GenreDeclencheur::Commentaire,
        Some("dm") => GenreDeclencheur::MessagePrive,
        Some("story") => GenreDeclencheur::ReponseStory,
        Some("mention") => GenreDeclencheur::Mention,
        Some("welcome") => GenreDeclencheur::Bienvenue,
        _ => GenreDeclencheur::Autre,
    };
    let mut mots: Vec<String> = source["keyword"].as_str().unwrap_or_default().split(',').map(nom).filter(|m| !m.is_empty()).take(MOTS_MAX).collect();
    // L'étoile de Fewchat : n'importe quoi la fait partir.
    if mots.iter().any(|m| m == "*") {
        mots.clear();
    }
    Declencheur { genre, mots }
}

fn publication(sources: &[&Value], media: &Value) -> String {
    let mut lieux: Vec<String> = Vec::new();
    for source in sources.iter().filter(|s| s["source"] == "comment") {
        let lieu = match source["media_id"].as_str().unwrap_or_default() {
            "" => dit!("Toutes les publications").to_owned(),
            "next" => dit!("La prochaine publication").to_owned(),
            id => suite(media).find(|m| m["id"] == id).map(|m| nom(m["label"].as_str().unwrap_or_default())).unwrap_or_default(),
        };
        if !lieu.is_empty() && !lieux.contains(&lieu) {
            lieux.push(lieu);
        }
    }
    nom(&lieux.join(", "))
}
