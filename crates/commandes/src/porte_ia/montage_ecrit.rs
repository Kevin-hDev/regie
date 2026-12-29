//! Ce qu'une IA peut taire en écrivant un montage : un champ à sa valeur de départ, que la lecture masque aussi, et les instants des
//! mots d'un sous-titre.
use crate::paroles::mots_de;
use regie_formats::StyleTexte;
use serde_json::{json, Value};

/// Le style « Phrase » du volet Textes, celui d'un texte posé sans style.
const PHRASE: &str = include_str!("style-phrase.json");

pub(super) fn style_phrase() -> Value {
    serde_json::from_str::<StyleTexte>(PHRASE).map_or(Value::Null, |style| json!(style))
}

pub(super) fn depart_plan() -> Value {
    let cadrage = json!({ "mode": "remplir", "zoom": 1.0, "rotation": 0.0, "x": 0.0, "y": 0.0, "opacite": 1.0, "miroir": false, "coupe": { "gauche": 0.0, "haut": 0.0, "droite": 0.0, "bas": 0.0 } });
    json!({ "debut_s": 0.0, "vitesse": 1.0, "garder_hauteur": true, "cadrage": cadrage, "mouvement": null, "couleurs": { "lumiere": 0.0, "contraste": 0.0, "saturation": 0.0 }, "transition": null, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0, "muet": false, "compte_comme_voix": false })
}

pub(super) fn depart_son() -> Value {
    json!({ "depart_s": 0.0, "duree_s": null, "vitesse": 1.0, "garder_hauteur": true, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0 })
}

pub(super) fn depart_dessus() -> Value {
    json!({ "x": 0.0, "y": 0.0, "rotation": 0.0, "opacite": 1.0, "arrivee": "aucune", "depart": "aucune" })
}

/// Avant la lecture de l'action. Ce qui n'a pas la forme attendue passe tel quel : c'est le lecteur d'actions qui le refuse.
pub(crate) fn completer(action: &mut Value) {
    if action["type"] != "changer_montage" {
        return;
    }
    for changement in action.get_mut("changements").and_then(Value::as_array_mut).into_iter().flatten() {
        match changement["quoi"].as_str() {
            Some("poser_plan") => remplir(changement.get_mut("plan"), depart_plan()),
            Some("poser_son") => remplir(changement.get_mut("son"), depart_son()),
            Some("poser_dessus") => {
                remplir(changement.get_mut("dessus"), depart_dessus());
                let contenu = changement.get_mut("dessus").and_then(|d| d.get_mut("contenu"));
                match contenu.as_ref().and_then(|c| c["sorte"].as_str()) {
                    Some("texte") => remplir(contenu, json!({ "style": style_phrase() })),
                    Some("media") => remplir(contenu, json!({ "depart_s": 0.0 })),
                    _ => {}
                }
            }
            Some("poser_phrase") => changement.get_mut("phrase").into_iter().for_each(repartir_le_texte),
            Some("poser_phrases") => changement.get_mut("phrases").and_then(Value::as_array_mut).into_iter().flatten().for_each(repartir_le_texte),
            _ => {}
        }
    }
}

fn remplir(objet: Option<&mut Value>, departs: Value) {
    let (Some(Value::Object(champs)), Value::Object(departs)) = (objet, departs) else { return };
    for (nom, valeur) in departs {
        champs.entry(nom).or_insert(valeur);
    }
}

/// `texte` à la place de `mots` : ils se partagent le temps de la phrase. Écrite ainsi, elle compte comme corrigée.
fn repartir_le_texte(phrase: &mut Value) {
    let (Some(texte), Some(de), Some(a)) = (phrase["texte"].as_str(), phrase["debut_s"].as_f64(), phrase["fin_s"].as_f64()) else { return };
    if phrase.get("mots").is_some() {
        return;
    }
    let mots = json!(mots_de(texte, de, a));
    let Some(champs) = phrase.as_object_mut() else { return };
    champs.remove("texte");
    champs.insert("mots".into(), mots);
    champs.entry("corrigee").or_insert(true.into());
}
