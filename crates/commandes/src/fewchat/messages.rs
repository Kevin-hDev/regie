//! Les messages d'une automation de Fewchat, dans l'ordre où une personne les reçoit.
use regie_langues::dit;
use regie_formats::bornes::*;
use regie_formats::{BoutonMessage, MessageAutomation};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};

/// Aucune vraie automation n'en approche.
const PIECES_MAX: usize = 500;

/// Vide si ce n'est pas une liste.
pub(super) fn liste(valeur: &Value) -> impl Iterator<Item = &Value> {
    valeur.as_array().into_iter().flatten()
}

/// Sans les bords, sans caractère de contrôle autre qu'un saut de ligne, et pas plus long que `max`.
pub(super) fn texte(brut: &str, max: usize) -> String {
    let propre: String = brut.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect();
    propre.trim_end().to_owned()
}

fn court(valeur: &Value) -> String {
    texte(&valeur.as_str().unwrap_or_default().replace('\n', " "), NOM_CARACTERES)
}

/// Ce que Fewchat écrit à la place de son lien principal, et remplace à l'envoi.
const LIEN_PRINCIPAL: &str = "{{SKOOL_LINK}}";

/// Coupé avant de remplacer : un texte fait de ce seul mot grossirait sans fin.
fn rempli(brut: &str, principal: &str, max: usize) -> String {
    texte(&texte(brut, max).replace(LIEN_PRINCIPAL, principal), max)
}

/// `principal` : l'adresse que ce Fewchat met à la place de `LIEN_PRINCIPAL`.
pub(super) fn messages(graphe: &Value, principal: &str) -> Vec<MessageAutomation> {
    let mut messages = Vec::new();
    let mut vues = HashSet::new();
    let mut file = VecDeque::from([("trigger", String::new())]);
    while let Some((id, quand)) = file.pop_front() {
        if !vues.insert(id) {
            continue;
        }
        let piece = liste(&graphe["nodes"]).take(PIECES_MAX).find(|n| n["id"] == id).unwrap_or(&Value::Null);
        if piece["kind"] == "message" {
            messages.extend(bulles(&piece["data"], &quand, principal));
        }
        for lien in liste(&graphe["edges"]).take(PIECES_MAX).filter(|l| l["from"] == id) {
            if let (Some(vers), port) = (lien["to"].as_str(), lien["port"].as_str().unwrap_or_default()) {
                file.push_back((vers, si(piece, port).unwrap_or_else(|| quand.clone())));
            }
        }
    }
    messages.truncate(MESSAGES_MAX);
    messages
}

fn bulles(donnees: &Value, quand: &str, principal: &str) -> Vec<MessageAutomation> {
    let bouton = |b: &Value| BoutonMessage { texte: court(&b["title"]), lien: rempli(&b["url"].as_str().unwrap_or_default().replace('\n', ""), principal, LIEN_CARACTERES) };
    let mut bulles: Vec<MessageAutomation> = liste(&donnees["bubbles"]).take(MESSAGES_MAX).map(|bulle| MessageAutomation {
        texte: rempli(bulle["text"].as_str().unwrap_or_default(), principal, AUTOMATION_TEXTE_CARACTERES),
        boutons: liste(&bulle["buttons"]).take(BOUTONS_MAX).map(bouton).collect(),
        quand: quand.to_owned(),
    }).collect();
    // Les réponses rapides s'affichent sous la dernière bulle.
    if let Some(derniere) = bulles.last_mut() {
        derniere.boutons.extend(liste(&donnees["quick_replies"]).map(bouton));
        derniere.boutons.truncate(BOUTONS_MAX);
    }
    bulles
}

/// Ce qui mène au message suivant par cette sortie. None : rien de plus que ce qui a mené ici.
fn si(piece: &Value, port: &str) -> Option<String> {
    let donnees = &piece["data"];
    match piece["kind"].as_str()? {
        "message" => {
            let boutons = liste(&donnees["bubbles"]).flat_map(|b| liste(&b["buttons"])).chain(liste(&donnees["quick_replies"]));
            let titre = boutons.take(PIECES_MAX).find(|b| b["id"] == port).map(|b| court(&b["title"]))?;
            Some(texte(&dit!("Après « {titre} »"), NOM_CARACTERES))
        }
        "condition" => {
            let regles: Vec<&Value> = liste(&donnees["rules"]).take(2).collect();
            Some(match (&regles[..], port) {
                ([seule], _) if seule["field"] == "follows" && (seule["op"] == "not") == (port == "no") => dit!("Si la personne est abonnée"),
                ([seule], _) if seule["field"] == "follows" => dit!("Si la personne n'est pas abonnée"),
                (_, "yes") => dit!("Si la condition est remplie"),
                _ => dit!("Si la condition n'est pas remplie"),
            }.to_owned())
        }
        "randomizer" => Some(dit!("Au hasard").to_owned()),
        _ => None,
    }
}
