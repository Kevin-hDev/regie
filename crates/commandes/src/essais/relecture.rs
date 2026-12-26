//! Relire les sources : ce qui a bougé se retrouve, ce que l'utilisateur a décidé tient, rien ne s'invente.
use super::fabrique::{chemin_de, vieillir};
use super::*;
use crate::sources::PENDANT;
use regie_formats::{CodeErreur, Role};
use std::sync::Arc;

const NFC: &str = "\u{e9}t\u{e9}";
const NFD: &str = "e\u{301}te\u{301}";

fn deplacer(banc: &Banc, de: &str, vers: &str) {
    fs::create_dir_all(banc.chemin(vers).parent().unwrap()).unwrap();
    fs::rename(banc.chemin(de), banc.chemin(vers)).unwrap();
}

/// Trois sous-dossiers, ajoutés par dossier.
fn trois_videos() -> Banc {
    let banc = Banc::sans_source();
    for (nom, contenu) in [("lac/film.mp4", "lac"), ("lac/script.txt", "Le texte du lac"), ("ville/clip.mp4", "ville"), ("ville/vignette.png", "png")] {
        banc.poser(&format!("s/{nom}"), contenu, 0);
    }
    banc.poser(&format!("s/{NFC}/{NFC}.mp4"), "plage", 0);
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 3);
    banc
}

/// Relire deux fois de suite : la seconde ne trouve rien et n'écrit rien.
fn relire_puis_rien(banc: &Banc) -> regie_formats::Bilan {
    let premier = banc.relire();
    let (atelier, passees) = (banc.photo("Regie"), banc.historique());
    let second = banc.relire();
    assert_eq!((second.ajoutees, second.retrouvees, second.introuvables), (0, 0, premier.introuvables));
    assert!(banc.photo("Regie") == atelier && banc.historique() == passees);
    premier
}

#[test]
fn renomme_deplace_ou_accentue_autrement_un_fichier_est_retrouve_sans_doublon() {
    let banc = trois_videos();
    let avant = banc.fiches();
    deplacer(&banc, "s/lac/film.mp4", "s/lac/montage du soir.mp4");
    deplacer(&banc, "s/ville", "s/la grande ville");
    deplacer(&banc, &format!("s/{NFC}/{NFC}.mp4"), &format!("s/{NFC}/{NFD}.mp4"));
    let bilan = relire_puis_rien(&banc);
    assert_eq!((bilan.ajoutees, bilan.retrouvees, bilan.introuvables), (0, 3, 0));
    let apres = banc.fiches();
    assert_eq!(apres.len(), 3);
    assert_eq!(chemin_de(&apres["lac"], Role::Regarder), Some("lac/montage du soir.mp4"));
    assert_eq!((apres["ville"].dossier.as_str(), chemin_de(&apres["ville"], Role::Couverture)), ("la grande ville", Some("la grande ville/vignette.png")));
    // Le chemin gardé est celui du disque, écrit comme lui.
    let sur_disque = fs::read_dir(banc.chemin(&format!("s/{NFC}"))).unwrap().next().unwrap().unwrap().file_name().into_string().unwrap();
    assert!(chemin_de(&apres[NFC], Role::Regarder).unwrap().ends_with(&sur_disque));
    assert!(avant.values().all(|f| apres[&f.titre].id == f.id));
    // Ce que Régie retrouve toute seule n'est pas un geste : rien à annuler.
    assert_eq!(banc.historique(), ["Dossier de vidéos ajouté"]);
}

/// Rangée ailleurs pendant que sa copie dort dans un dossier laissé de côté : la copie ne compte pas.
#[test]
fn deplacee_elle_garde_sa_fiche_malgre_une_copie_dans_un_dossier_ignore() {
    let banc = trois_videos();
    let ville = banc.fiches()["ville"].id.clone();
    banc.ok(json!({ "type": "retirer_videos", "videos": [ville] }));
    for nom in ["film.mp4", "script.txt"] {
        banc.poser(&format!("s/ville/{nom}"), fs::read(banc.chemin(&format!("s/lac/{nom}"))).unwrap(), 0);
    }
    let avant = banc.fiches()["lac"].id.clone();
    deplacer(&banc, "s/lac", "s/2-programmées/lac");
    let bilan = relire_puis_rien(&banc);
    assert_eq!((bilan.ajoutees, bilan.retrouvees, bilan.introuvables), (0, 2, 0));
    let apres = &banc.fiches()["lac"];
    assert_eq!((&apres.id, chemin_de(apres, Role::Regarder)), (&avant, Some("2-programmées/lac/film.mp4")));
    // Partie dans le dossier laissé de côté, elle n'y est pas suivie.
    fs::remove_dir_all(banc.chemin("s/2-programmées")).unwrap();
    assert_eq!(banc.relire().introuvables, 2);
}

/// Trouvée seule, elle n'a que cette action à elle : revenir au tout début de son histoire la laisse dans Régie.
#[test]
fn revenir_au_debut_ne_retire_pas_une_video_trouvee() {
    let banc = trois_videos();
    banc.poser("s/forêt/forêt.mp4", "forêt", 0);
    assert_eq!(banc.relire().ajoutees, 1);
    let trouvee = banc.fiches()["forêt"].clone();
    banc.ok(json!({ "type": "renommer", "video": trouvee.id, "titre": "Neuf" }));
    banc.ok(json!({ "type": "revenir_a", "video": trouvee.id, "action": null }));
    assert_eq!(banc.fiche(&trouvee.id).titre, "forêt");
    // La trouvaille reste une action qu'on annule, avec celles de l'atelier.
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(banc.fiches().len(), 3);
}

#[test]
fn en_vrac_un_fichier_range_dans_un_sous_dossier_est_retrouve() {
    let banc = Banc::sans_source();
    (0..3).for_each(|i| banc.poser(&format!("s/{i}.mp4"), format!("contenu {i}"), 0));
    banc.ajouter("s", "fichier");
    deplacer(&banc, "s/1.mp4", "s/rangées/Une.mp4");
    let bilan = relire_puis_rien(&banc);
    assert_eq!((bilan.ajoutees, bilan.retrouvees), (0, 1));
    let fiches = banc.fiches();
    assert_eq!((fiches.len(), fiches["1"].dossier.as_str(), chemin_de(&fiches["1"], Role::Regarder)), (3, "rangées", Some("rangées/Une.mp4")));
}

#[test]
fn deux_copies_identiques_ne_se_devinent_pas() {
    let banc = Banc::sans_source();
    banc.poser("s/a.mp4", "pareil", 0);
    banc.ajouter("s", "fichier");
    let avant = banc.fiches()["a"].clone();
    deplacer(&banc, "s/a.mp4", "s/b.mp4");
    banc.poser("s/c.mp4", "pareil", 0);
    let bilan = relire_puis_rien(&banc);
    assert_eq!((bilan.ajoutees, bilan.retrouvees, bilan.introuvables), (2, 0, 1));
    assert_eq!(banc.fiches()["a"], avant);
}

#[test]
fn une_source_debranchee_puis_revenue_ne_change_aucune_fiche() {
    let banc = trois_videos();
    let (fiches, passees) = (banc.photo("Regie/Données de Régie/fiches"), banc.historique());
    deplacer(&banc, "s", "parti");
    let recu = banc.ecouter();
    let bilan = banc.relire();
    assert_eq!((bilan.ajoutees, bilan.introuvables, bilan.sources_absentes), (0, 0, 1));
    // Aucune fiche ne change, mais les écrans doivent le montrer.
    assert_eq!(recu.try_iter().next(), Some(regie_formats::Evenement::Atelier));
    deplacer(&banc, "parti", "s");
    let bilan = banc.relire();
    assert_eq!((bilan.ajoutees, bilan.retrouvees, bilan.introuvables, bilan.sources_absentes), (0, 0, 0, 0));
    assert!(banc.photo("Regie/Données de Régie/fiches") == fiches && banc.historique() == passees);
}

#[test]
fn ce_que_l_utilisateur_a_choisi_vide_ou_retire_tient() {
    let banc = trois_videos();
    banc.poser("s/lac/brouillon.mp4", "brouillon", 1);
    let id = |titre: &str| banc.fiches()[titre].id.clone();
    banc.ok(json!({ "type": "designer", "video": id("lac"), "role": "regarder", "chemin": "lac/brouillon.mp4" }));
    banc.ok(json!({ "type": "designer", "video": id("ville"), "role": "couverture", "chemin": null }));
    banc.ok(json!({ "type": "retirer_videos", "videos": [id(NFC)] }));
    // Un nouvel export final arrive : il devient la finale, pas ce qu'on regarde.
    banc.poser("s/lac/lac FINAL.mp4", "final", 2);
    let bilan = relire_puis_rien(&banc);
    assert_eq!(bilan.ajoutees, 0);
    let fiches = banc.fiches();
    assert_eq!(fiches.keys().collect::<Vec<_>>(), ["lac", "ville"]);
    assert_eq!(chemin_de(&fiches["lac"], Role::Regarder), Some("lac/brouillon.mp4"));
    assert_eq!(chemin_de(&fiches["lac"], Role::Finale), Some("lac/lac FINAL.mp4"));
    assert_eq!(chemin_de(&fiches["ville"], Role::Couverture), None);
}

#[test]
fn trois_cents_videos_nouvelles_font_une_seule_action() {
    let banc = trois_videos();
    (0..300).for_each(|i| banc.poser(&format!("s/neuve {i}/film.mp4"), i.to_string(), 0));
    assert_eq!(relire_puis_rien(&banc).ajoutees, 300);
    assert_eq!(banc.historique(), ["300 nouvelles vidéos trouvées", "Dossier de vidéos ajouté"]);
    assert!(banc.fiches().values().all(|f| f.etape == Etape::ATrier));
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(banc.fiches().len(), 3);
}

#[test]
fn un_fichier_absent_reste_note_et_un_contenu_refait_ne_s_annule_pas() {
    let banc = trois_videos();
    fs::remove_file(banc.chemin("s/ville/vignette.png")).unwrap();
    let avant = banc.fiches();
    assert_eq!(relire_puis_rien(&banc).introuvables, 1);
    assert_eq!(banc.fiches()["ville"], avant["ville"]);
    // Le même nom, un nouveau contenu : le repère suit, sans action de plus à annuler, et sans gêner celle d'avant.
    banc.ok(json!({ "type": "renommer", "video": avant["lac"].id, "titre": "Le lac" }));
    fs::write(banc.chemin("s/lac/film.mp4"), "un film plus long").unwrap();
    vieillir(&banc.chemin("s/lac/film.mp4"), 9);
    relire_puis_rien(&banc);
    assert_eq!(banc.fiches()["Le lac"].pieces[&Role::Regarder].repere.octets, 17);
    assert_eq!(banc.historique().len(), 2);
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(banc.fiches().contains_key("lac"));
}

#[test]
fn pendant_un_releve_l_appli_repond_et_ce_qui_change_n_est_pas_ecrase() {
    let banc = Arc::new(trois_videos());
    banc.poser("s/nouvelle/film.mp4", "nouvelle", 0);
    let (dehors, id) = (Arc::clone(&banc), banc.fiches()["lac"].id.clone());
    deplacer(&banc, "s/lac/film.mp4", "s/lac/autre nom.mp4");
    PENDANT.set(Some(Box::new(move || {
        let texte = dehors.ok(json!({ "type": "lire_texte", "video": id, "chemin": "lac/script.txt" }));
        assert!(format!("{texte:?}").contains("Le texte du lac"));
        dehors.ok(json!({ "type": "renommer", "video": id, "titre": "Mon lac" }));
        // Et un autre ordinateur écrit la même fiche juste après.
        dehors.ailleurs(&id, |f| f.etape = Etape::Publiee);
    })));
    let bilan = banc.relire();
    assert_eq!((bilan.ajoutees, bilan.retrouvees), (1, 1));
    let lac = &banc.fiches()["Mon lac"];
    assert_eq!((chemin_de(lac, Role::Regarder), &lac.etape), (Some("lac/autre nom.mp4"), &Etape::Publiee));
}

#[test]
fn un_autre_ordinateur_a_deja_ajoute_la_video_elle_n_arrive_pas_deux_fois() {
    let banc = trois_videos();
    banc.poser("s/nouvelle/film.mp4", "nouvelle", 0);
    let mut ailleurs = banc.fiches()["lac"].clone();
    (ailleurs.id, ailleurs.titre, ailleurs.dossier) = (nouvel_id(), "nouvelle".into(), "nouvelle".into());
    ailleurs.pieces.clear();
    fs::write(banc.fichier_fiche(&ailleurs.id), serde_json::to_vec(&ailleurs).unwrap()).unwrap();
    assert_eq!(banc.relire().ajoutees, 0);
    assert_eq!(banc.fiches().len(), 4);
}

#[test]
fn un_dossier_deplace_se_designe_a_nouveau() {
    let banc = trois_videos();
    let source = banc.sources()[0].id.clone();
    let avant = banc.fiches();
    deplacer(&banc, "s", "ailleurs/mes vidéos");
    banc.poser("autre/x.mp4", "rien à voir", 0);
    let vers = |lieu: &str| banc.agir(json!({ "type": "retrouver_source", "source": source, "lieu": banc.autoriser(lieu) }));
    assert_eq!(code(vers("autre")), CodeErreur::DemandeInvalide);
    let Reponse::RetrouverSource(bilan) = vers("ailleurs/mes vidéos").unwrap() else { unreachable!() };
    assert_eq!((bilan.ajoutees, bilan.introuvables), (0, 0));
    assert_eq!(banc.fiches(), avant);
    assert_eq!(banc.relire().sources_absentes, 0);
}
