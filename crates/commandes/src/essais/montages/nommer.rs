//! Ce que l'historique dit d'un geste sur ce qui se pose par-dessus, et sur les effets d'un plan.
use super::*;
use crate::essais::historique::actions;

fn poser_dessus(id: &str, contenu: Value) -> Value {
    json!({ "quoi": "poser_dessus", "rang": null, "dessus": { "id": id, "debut_s": 1.0, "duree_s": 2.0, "x": 0.0, "y": 0.0, "rotation": 0.0, "opacite": 1.0, "arrivee": "fondu", "depart": "aucune", "contenu": contenu } })
}

fn texte(id: &str, dit: &str) -> Value {
    let style = json!({ "police": "inter", "gras": true, "taille": 64.0, "couleur": "#ffffff", "contour": null, "fond": null, "alignement": "centre", "largeur": 0.8 });
    poser_dessus(id, json!({ "sorte": "texte", "texte": dit, "style": style }))
}

pub(super) fn image(id: &str, largeur: f64) -> Value {
    poser_dessus(id, json!({ "sorte": "media", "media": "film", "depart_s": 0.0, "largeur": largeur }))
}

fn sous_titre(texte: &str) -> Value {
    json!({ "id": "s", "debut_s": 1.0, "fin_s": 2.0, "mots": [{ "debut_s": 1.0, "fin_s": 2.0, "texte": texte }], "corrigee": false })
}

#[test]
fn l_historique_dit_ce_qui_a_change() {
    let scene = Scene::montee();
    let effet = |regle: Value| json!([{ "quoi": "poser_plan", "plan": avec(plan("a", 0.0, 4.0), regle), "rang": null }]);
    let retirer = |id: &str| json!({ "quoi": "retirer_dessus", "id": id });
    let gestes = [
        ("ajouter", json!([texte("t", "Semis")]), "Texte ajouté"),
        ("ajouter", json!([image("i", 0.5), image("j", 0.5)]), "Image par-dessus ajoutée × 2"),
        ("texte", json!([texte("t", "Semis de mars")]), "Texte changé"),
        ("texte", json!([image("i", 0.6)]), "Image par-dessus changée"),
        ("cadrer", json!([image("i", 0.7)]), "Image par-dessus changée"),
        ("retirer", json!([retirer("t")]), "Texte retiré"),
        ("retirer", json!([retirer("i"), retirer("j")]), "Image par-dessus retirée × 2"),
        ("sous_titres", json!([{ "quoi": "poser_phrases", "media": "film", "phrases": [sous_titre("Semer")] }]), "Sous-titres changés"),
        ("sous_titres", json!([{ "quoi": "poser_phrase", "media": "film", "phrase": sous_titre("Semez") }]), "Sous-titre corrigé"),
        ("transition", effet(json!({ "transition": { "sorte": "fondu", "duree_s": 0.5 } })), "Transition changée"),
        ("mouvement", effet(json!({ "mouvement": { "de": 1.0, "a": 1.3 } })), "Mouvement changé"),
        ("couleurs", effet(json!({ "couleurs": { "lumiere": 0.2, "contraste": 0.0, "saturation": 0.0 } })), "Couleurs changées"),
        ("vitesse", effet(json!({ "vitesse": 2.0 })), "Vitesse du plan changée"),
        ("hauteur", effet(json!({ "garder_hauteur": false })), "Hauteur du son d'un plan changée"),
    ];
    for (geste, changements, nom) in gestes {
        scene.changer(geste, changements).unwrap();
        assert_eq!(actions(&scene.banc, Some(&scene.id))[0].quoi, nom);
    }
}
