//! Point 6 : chaque action s'annule, et seulement si rien n'a changé depuis.
use super::*;
use regie_formats::CodeErreur;

fn historique(banc: &Banc) -> Vec<regie_formats::ActionPassee> {
    let Reponse::Historique(liste) = banc.ok(json!({ "type": "historique" })) else { unreachable!() };
    liste
}

fn atelier_nu(banc: &Banc) -> Value {
    let mut valeur: Value = serde_json::from_slice(&fs::read(banc.chemin("Regie/atelier.json")).unwrap()).unwrap();
    valeur["revision"] = json!(0);
    valeur
}

/// Tout ce qui doit revenir : les fiches sans leur numéro d'écriture, l'atelier, les textes.
fn photo(banc: &Banc, id: &Id) -> (Option<Fiche>, Value, Option<String>, bool) {
    let fiche = banc.fichier_fiche(id).exists().then(|| Fiche { revision: 0, modifiee_le: String::new(), ..banc.fiche(id) });
    (fiche, atelier_nu(banc), fs::read_to_string(banc.chemin("videos/v0/script.txt")).ok(), banc.chemin("videos/v0/notes.txt").exists())
}

#[test]
fn chaque_action_s_annule() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/script.txt"), "avant").unwrap();
    banc.retour(&id, "un").unwrap();
    let retour = banc.fiche(&id).retours[0].id.clone();
    let Reponse::LireTexte(lu) = banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" })) else { unreachable!() };
    let listes = json!([{ "id": "video-courte", "nom": "Autre", "etapes": [{ "id": "idee", "nom": "Idée", "exigences": [] }, { "id": "prete", "nom": "Prête", "exigences": [] }] }]);
    for demande in [
        json!({ "type": "classer", "videos": [id], "etape": { "type": "publiee" } }),
        json!({ "type": "renommer", "video": id, "titre": "Neuf" }),
        json!({ "type": "designer", "video": id, "role": "script", "chemin": "v0/script.txt" }),
        json!({ "type": "ajouter_retour", "video": id, "instant_s": 2.0, "texte": "deux", "point": { "x": 0.5, "y": 0.5 } }),
        json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": "changé", "etat": null, "reponse": null }),
        json!({ "type": "retirer_retour", "video": id, "retour": retour }),
        json!({ "type": "changer_listes", "listes": listes }),
        json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": "après", "empreinte": lu.empreinte }),
        json!({ "type": "creer_texte", "video": id, "nom": "notes", "role": "legende" }),
        json!({ "type": "retirer_videos", "videos": [id] }),
        json!({ "type": "retirer_source", "source": "s" }),
    ] {
        let avant = photo(&banc, &id);
        banc.ok(demande.clone());
        assert_ne!(photo(&banc, &id), avant, "rien n'a changé : {demande}");
        assert!(historique(&banc)[0].annulable, "non annulable : {demande}");
        let nombre = historique(&banc).len();
        banc.ok(json!({ "type": "annuler", "action": null }));
        assert_eq!(photo(&banc, &id), avant, "mal défait : {demande}");
        assert_eq!(historique(&banc).len(), nombre - 1);
        // La suivante part de l'état qu'elle laisse.
        banc.ok(demande);
        banc.ok(json!({ "type": "annuler", "action": null }));
    }
}

#[test]
fn les_actions_se_defont_en_remontant_mais_pas_par_dessus_un_changement() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let Reponse::Renommer(premiere) = banc.ok(json!({ "type": "renommer", "video": id, "titre": "A" })) else { unreachable!() };
    banc.retour(&id, "x").unwrap();
    let demande = json!({ "type": "annuler", "action": premiere.action });
    assert_eq!(code(banc.agir(demande.clone())), CodeErreur::ChangeAilleurs);
    assert!(!historique(&banc)[1].annulable);
    banc.ok(json!({ "type": "annuler", "action": null }));
    banc.ok(demande);
    assert_eq!(banc.fiche(&id).titre, "Vidéo 0");
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "B" }));
    banc.ailleurs(&id, |f| f.titre = "Là-bas".into());
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(banc.fiche(&id).titre, "Là-bas");
}

#[test]
fn cent_actions_au_plus() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    for i in 0..105 {
        banc.ok(json!({ "type": "renommer", "video": id, "titre": format!("T{i}") }));
    }
    assert_eq!(historique(&banc).len(), 100);
}
