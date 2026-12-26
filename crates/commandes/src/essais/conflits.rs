//! Point 5 : une fiche changée par un autre ordinateur entre la lecture et l'écriture n'est pas écrasée.
use super::*;
use regie_formats::CodeErreur;

#[test]
fn deux_retours_de_deux_ordinateurs_se_gardent() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "d'ici").unwrap();
    banc.ailleurs(&id, |f| {
        let mut autre = f.retours[0].clone();
        autre.id = nouvel_id();
        autre.texte = "de là-bas".into();
        f.retours.push(autre);
        f.titre = "Titre de là-bas".into();
    });
    banc.retour(&id, "encore d'ici").unwrap();
    let fiche = banc.fiche(&id);
    let textes: Vec<&str> = fiche.retours.iter().map(|r| r.texte.as_str()).collect();
    assert_eq!(textes, ["d'ici", "de là-bas", "encore d'ici"]);
    assert_eq!(fiche.titre, "Titre de là-bas");
    assert_eq!(fiche.revision, 4);
}

#[test]
fn deux_titres_differents_changent_ailleurs_puis_le_second_essai_passe() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ailleurs(&id, |f| f.titre = "Là-bas".into());
    let demande = json!({ "type": "renommer", "video": id, "titre": "Ici" });
    assert_eq!(code(banc.agir(demande.clone())), CodeErreur::ChangeAilleurs);
    assert_eq!(banc.fiche(&id).titre, "Là-bas");
    // La fiche a été relue : la demande refaite en connaissance de cause passe.
    banc.ok(demande);
    assert_eq!(banc.fiche(&id).titre, "Ici");
}

#[test]
fn une_fiche_effacee_ou_illisible_ailleurs_n_est_pas_recreee() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    fs::remove_file(banc.fichier_fiche(&ids[0])).unwrap();
    assert_eq!(code(banc.retour(&ids[0], "x")), CodeErreur::ChangeAilleurs);
    assert!(!banc.fichier_fiche(&ids[0]).exists());
    fs::write(banc.fichier_fiche(&ids[1]), "{").unwrap();
    assert_eq!(code(banc.retour(&ids[1], "x")), CodeErreur::FichierIllisible);
    assert_eq!(fs::read(banc.fichier_fiche(&ids[1])).unwrap(), b"{");
}

#[test]
fn deux_changements_d_atelier_sur_des_choses_differentes_se_gardent() {
    let banc = Banc::pret();
    let fichier = banc.chemin("Regie/Données de Régie/atelier.json");
    let mut valeur: Value = serde_json::from_slice(&fs::read(&fichier).unwrap()).unwrap();
    valeur["sources"][0]["nom"] = json!("renommée ailleurs");
    valeur["revision"] = json!(9);
    fs::write(&fichier, valeur.to_string()).unwrap();
    let listes = json!([{ "id": "l", "nom": "Neuve", "etapes": [{ "id": "a", "nom": "A", "exigences": [] }, { "id": "b", "nom": "B", "exigences": [] }] }]);
    banc.ok(json!({ "type": "changer_listes", "listes": listes }));
    let lu: Value = serde_json::from_slice(&fs::read(&fichier).unwrap()).unwrap();
    assert_eq!((lu["sources"][0]["nom"].as_str(), lu["listes"][0]["nom"].as_str(), lu["revision"].as_u64()), (Some("renommée ailleurs"), Some("Neuve"), Some(10)));
}
