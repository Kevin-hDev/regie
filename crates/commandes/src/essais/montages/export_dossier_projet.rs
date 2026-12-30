//! La copie de l'export et les dossiers suivis, puis ses restes après une coupure.
use super::export_page::FINI;
use super::export_son::{atelier, SILENCE};
use super::export_dossier::{choisi, copie, exporter, noms, faite};
use super::preparer::Atelier;
use super::*;
use regie_formats::Role;
use crate::essais::plateau::programmes;

/// Un dossier pris dans un projet suivi, désigné par l'utilisateur.
fn dans_un_projet(atelier: &Atelier, relatif: &str) -> (PathBuf, String) {
    let dossier = atelier.scene.banc.chemin(relatif);
    fs::create_dir_all(&dossier).unwrap();
    let lieu = atelier.scene.banc.regie.autoriser(&[dossier]).unwrap().remove(0);
    (PathBuf::from(&lieu), lieu)
}

/// Ce que la relecture ajoute, et les vidéos avec les fichiers de chacune.
fn relu(atelier: &Atelier) -> (u32, Vec<(String, Vec<String>)>) {
    let Reponse::RelireSources(bilan) = atelier.scene.banc.ok(json!({ "type": "relire_sources" })) else { unreachable!() };
    let fiches = atelier.scene.banc.fiches().into_iter().map(|(titre, f)| (titre, f.pieces.values().map(|p| p.chemin.clone()).collect())).collect();
    (bilan.ajoutees, fiches)
}

#[test]
fn la_copie_posee_dans_un_projet_suivi_n_y_fait_ni_video_ni_piece() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    banc.poser("videos/autre/autre.mp4", "x", 1);
    banc.poser("serre/semis.mp4", "y", 1);
    banc.ajouter("serre", "fichier");
    let mut avant = relu(&atelier).1;
    let principal = fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap();
    for (relatif, decoupe) in [("videos/Exports", "dossier"), ("videos/autre", "autre vidéo"), ("serre/Exports", "fichier")] {
        let (dossier, lieu) = dans_un_projet(&atelier, relatif);
        assert_eq!(exporter(&atelier, &lieu, json!({})), faite(&dossier, "jardin-finale.mp4"), "{decoupe}");
        // La vidéo exportée a sa finale ; les autres n'ont pas bougé.
        let (ajoutees, fiches) = relu(&atelier);
        assert_eq!(ajoutees, 0, "{decoupe}");
        avant.iter_mut().filter(|f| f.0 == "film").for_each(|f| f.1.clone_from(&fiches.iter().find(|f| f.0 == "film").unwrap().1));
        assert_eq!(fiches, avant, "{decoupe}");
    }
    // Rien n'est écrit dans `atelier.json` : ce qui s'annulait s'annule toujours.
    assert_eq!(fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap(), principal);
}

#[test]
fn ni_les_sous_titres_ni_le_son_seul_copies_dans_un_projet_ne_s_y_ajoutent() {
    let atelier = atelier(SILENCE);
    let mots = json!([{ "debut_s": 1.0, "fin_s": 2.0, "texte": "Semis" }]);
    atelier.scene.changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": "prise", "phrases": [{ "id": "a", "debut_s": 1.0, "fin_s": 2.0, "mots": mots, "corrigee": false }] }])).unwrap();
    atelier.scene.banc.poser("videos/autre/autre.mp4", "x", 1);
    relu(&atelier);
    let (_, lieu) = dans_un_projet(&atelier, "videos/autre");
    let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "srt": true })).unwrap();
    atelier.dessiner(&travail, 240);
    assert_eq!(atelier.scene.banc.fin(&travail), FINI);
    for format in ["m4a", "wav"] {
        let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "format": format })).unwrap();
        assert!(matches!(atelier.scene.banc.fin(&travail), regie_formats::EtatTravail::Fini { adresse: Some(_) }));
    }
    let (ajoutees, fiches) = relu(&atelier);
    assert_eq!(ajoutees, 0);
    assert_eq!(fiches.iter().find(|f| f.0 == "autre").unwrap().1, ["autre/autre.mp4"]);
    let sons = atelier.scene.banc.chemins_trouves();
    assert!(sons.iter().all(|son| !son.starts_with("autre/")), "{sons:?}");
}

#[test]
fn rendre_le_choix_a_regie_ne_prend_pas_la_copie() {
    let atelier = Atelier::a_exporter(programmes());
    let (_, lieu) = dans_un_projet(&atelier, "videos/film/Rendus");
    exporter(&atelier, &lieu, json!({}));
    atelier.scene.banc.ok(json!({ "type": "designer", "video": atelier.scene.id, "role": "regarder", "chemin": null }));
    let regardee = atelier.scene.banc.fiches()["film"].pieces[&Role::Regarder].chemin.clone();
    assert!(!regardee.starts_with("film/Rendus/"), "{regardee}");
}

#[test]
fn une_copie_qui_ne_peut_pas_se_noter_ne_se_pose_pas() {
    let atelier = Atelier::a_exporter(programmes());
    fs::create_dir(atelier.scene.banc.chemin("Regie/Données de Régie/copies.json")).unwrap();
    let (dossier, lieu) = dans_un_projet(&atelier, "videos/Exports");
    let rendu = exporter(&atelier, &lieu, json!({})).unwrap();
    assert!(rendu.lieu.is_none() && rendu.panne.is_some());
    assert!(noms(&dossier).is_empty());
}

#[test]
fn un_srt_a_l_utilisateur_qui_bloque_l_export_ne_laisse_pas_de_copie() {
    let atelier = atelier(SILENCE);
    let mots = json!([{ "debut_s": 1.0, "fin_s": 2.0, "texte": "Semis" }]);
    atelier.scene.changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": "prise", "phrases": [{ "id": "a", "debut_s": 1.0, "fin_s": 2.0, "mots": mots, "corrigee": false }] }])).unwrap();
    let (_garde, ailleurs, lieu) = choisi(&atelier);
    fs::write(atelier.place("jardin-finale.srt"), "à moi").unwrap();
    let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "srt": true })).unwrap();
    atelier.dessiner(&travail, 240);
    assert!(matches!(atelier.scene.banc.fin(&travail), regie_formats::EtatTravail::Echec { .. }));
    assert!(noms(&ailleurs).is_empty() && copie(&atelier, &travail).is_none());
}

/// Coupé en pleine copie : à l'ouverture suivante, le fichier provisoire part, et rien d'autre.
#[test]
fn les_restes_d_une_copie_coupee_partent_a_l_ouverture_suivante() {
    let mut atelier = Atelier::a_exporter(programmes());
    let (_garde, ailleurs, _lieu) = choisi(&atelier);
    let reste = ailleurs.join(".0a1b.regie-tmp");
    let precieux = ailleurs.join("recette.txt");
    let absent = ailleurs.join("cle-debranchee").join(".2c3d.regie-tmp");
    fs::write(&reste, "moitié").unwrap();
    fs::write(&precieux, "à moi").unwrap();
    let marques = atelier.scene.banc.chemin("ordi/copies-en-cours");
    fs::create_dir_all(&marques).unwrap();
    for (nom, chemin) in [("un", &reste), ("deux", &precieux), ("trois", &absent)] {
        fs::write(marques.join(nom), json!({ "version": 1, "chemin": chemin }).to_string()).unwrap();
    }
    atelier.scene.banc.relancer();
    // L'effacement passe dans son fil : on l'attend, sans qu'il retienne l'ouverture.
    let debut = std::time::Instant::now();
    while (reste.exists() || noms(&marques).len() > 1) && debut.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!reste.exists());
    assert_eq!(fs::read_to_string(&precieux).unwrap(), "à moi");
    assert_eq!(noms(&marques), ["trois"]);
}

const NOTES: &str = "Regie/Données de Régie/copies.json";

#[test]
fn un_autre_fichier_sous_le_nom_d_une_copie_se_montre() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    relu(&atelier);
    let (dossier, lieu) = dans_un_projet(&atelier, "videos/Semis");
    exporter(&atelier, &lieu, json!({}));
    assert_eq!(relu(&atelier).0, 0);
    // Une note sans taille n'écarte rien.
    let notes = fs::read_to_string(banc.chemin(NOTES)).unwrap();
    let mut sans: Value = serde_json::from_str(&notes).unwrap();
    sans["copies"][0].as_object_mut().unwrap().remove("octets");
    // Retouchée : la note de la copie ne la concerne plus.
    fs::write(dossier.join("jardin-finale.mp4"), "une version retouchée").unwrap();
    assert_eq!(relu(&atelier).0, 1);
    fs::write(banc.chemin(NOTES), sans.to_string()).unwrap();
    banc.poser("videos/autre2/autre2.mp4", "x", 1);
    assert_eq!(relu(&atelier).0, 1);
}

#[test]
fn des_notes_plus_recentes_ne_se_recrivent_pas_et_n_empechent_rien_hors_des_projets() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    let recent = r#"{"version":99,"copies":"une autre forme"}"#;
    fs::write(banc.chemin(NOTES), recent).unwrap();
    let (_garde, ailleurs, lieu) = choisi(&atelier);
    assert_eq!(exporter(&atelier, &lieu, json!({})), faite(&ailleurs, "jardin-finale.mp4"));
    let (dossier, lieu) = dans_un_projet(&atelier, "videos/Exports");
    let rendu = exporter(&atelier, &lieu, json!({})).unwrap();
    assert!(rendu.lieu.is_none() && rendu.panne.is_some(), "{rendu:?}");
    assert!(noms(&dossier).is_empty());
    assert_eq!(fs::read_to_string(banc.chemin(NOTES)).unwrap(), recent);
}

#[test]
fn des_notes_abimees_sont_gardees_de_cote() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    fs::write(banc.chemin(NOTES), "pas du json").unwrap();
    let (dossier, lieu) = dans_un_projet(&atelier, "videos/Exports");
    assert_eq!(exporter(&atelier, &lieu, json!({})), faite(&dossier, "jardin-finale.mp4"));
    assert_eq!(fs::read_to_string(banc.chemin("Regie/Données de Régie/copies.illisible.json")).unwrap(), "pas du json");
}
