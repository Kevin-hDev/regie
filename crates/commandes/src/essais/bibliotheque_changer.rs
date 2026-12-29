//! Changer un élément, noter une réclamation, retirer : tout s'annule, et rien ne s'écrit pour rien.
use super::collection::son;
use super::historique::{actions, basculer};
use super::*;
use regie_formats::{ChoixMusique, CodeErreur, Element, Fabrique, Role};

/// Sans son numéro ni sa date d'écriture.
fn nu(banc: &Banc, id: &Id) -> Element {
    Element { revision: 0, modifie_le: String::new(), ..banc.elements().remove(id).unwrap() }
}

/// Critère 4.
#[test]
fn chaque_champ_se_change_s_annule_et_se_retablit_et_la_meme_valeur_n_ecrit_rien() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    let champs = [
        (json!({ "type": "titre", "texte": "Le lac" }), "Musique : titre changé"),
        (json!({ "type": "auteur", "texte": "Une autrice" }), "Musique : auteur changé"),
        (json!({ "type": "lien", "texte": "https://exemple.test/lac" }), "Musique : lien changé"),
        (json!({ "type": "credit", "texte": "Merci à elle\net aux autres" }), "Musique : crédit changé"),
        (json!({ "type": "etiquettes", "etiquettes": ["calme", "pluie"] }), "Musique : étiquettes changées"),
        (json!({ "type": "licence", "licence": { "licence": "cc_by", "version_cc": "3.0", "precision": "", "fin": "2027-01-31" } }), "Musique : licence changée"),
        (json!({ "type": "content_id", "content_id": "oui" }), "Musique : Content ID changé"),
        (json!({ "type": "rayon", "rayon": "bruitage" }), "Musique : rubrique changée"),
    ];
    for (champ, nom) in champs {
        let avant = nu(&banc, &id);
        assert!(banc.champ(&id, champ.clone()).unwrap().is_some(), "{nom}");
        let apres = nu(&banc, &id);
        assert!(apres != avant && banc.element(&id).element.titre == apres.titre);
        assert_eq!(banc.historique()[0], nom);
        basculer(&banc, "annuler");
        assert_eq!(nu(&banc, &id), avant, "{nom}");
        basculer(&banc, "retablir");
        assert_eq!(nu(&banc, &id), apres, "{nom}");
        let photo = banc.photo("Regie");
        let recu = banc.ecouter();
        assert_eq!(banc.champ(&id, champ).unwrap(), None, "{nom}");
        assert!(banc.photo("Regie") == photo && !recu.try_iter().any(|e| matches!(e, regie_formats::Evenement::Bibliotheque)), "{nom} : écrit pour rien");
    }
    let refuse = banc.champ(&id, json!({ "type": "rayon", "rayon": "image" })).unwrap_err();
    assert!(refuse.code == CodeErreur::DemandeInvalide && refuse.message.contains("images"));
    let absent = banc.champ(&Id::try_from("nulle-part".to_owned()).unwrap(), json!({ "type": "titre", "texte": "x" })).unwrap_err();
    assert_eq!(absent.code, CodeErreur::Introuvable);
}

#[test]
fn une_reclamation_se_note_se_regle_et_se_retire() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let id = banc.musique(1);
    banc.geste(json!({ "type": "ajouter_reclamation", "element": id, "texte": "Son coupé", "video": video, "reseau": "youtube" })).unwrap();
    let notee = nu(&banc, &id).reclamations.remove(0);
    assert_eq!((notee.texte.as_str(), notee.video, notee.reglee), ("Son coupé", Some(video), false));
    let regler = |reglee: bool| banc.geste(json!({ "type": "regler_reclamation", "element": id, "reclamation": notee.id, "reglee": reglee })).unwrap();
    assert!(regler(true).is_some() && regler(true).is_none() && nu(&banc, &id).reclamations[0].reglee);
    assert!(regler(false).is_some());
    banc.geste(json!({ "type": "retirer_reclamation", "element": id, "reclamation": notee.id })).unwrap();
    assert!(nu(&banc, &id).reclamations.is_empty());
    let noms: Vec<String> = actions(&banc, None).into_iter().take(4).map(|a| a.quoi).collect();
    assert_eq!(noms, ["Réclamation retirée", "Réclamation rouverte", "Réclamation réglée", "Réclamation notée"]);
    basculer(&banc, "annuler");
    assert_eq!(nu(&banc, &id).reclamations.len(), 1);

    let inconnue = json!({ "type": "ajouter_reclamation", "element": id, "texte": "x", "video": "partie", "reseau": null });
    assert_eq!(banc.geste(inconnue).unwrap_err().code, CodeErreur::Introuvable);
    for _ in 1..regie_formats::bornes::RECLAMATIONS_MAX {
        banc.geste(json!({ "type": "ajouter_reclamation", "element": id, "texte": "x", "video": null, "reseau": null })).unwrap();
    }
    assert_eq!(banc.geste(json!({ "type": "ajouter_reclamation", "element": id, "texte": "x", "video": null, "reseau": null })).unwrap_err().code, CodeErreur::Plein);
}

/// Critère 5.
#[test]
fn ce_qui_sert_dans_une_video_ne_se_retire_pas() {
    let mut banc = Banc::pret();
    let videos = banc.poser_fiches(3);
    let (posee, dedans, couverture, libre) = (banc.musique(1), banc.musique(2), banc.musique(3), banc.musique(4));
    let piste = json!({ "id": "p", "coupee": true, "parties": [{ "id": "a", "morceau": posee, "debut_s": 0.0, "depart_s": 0.0, "duree_s": null, "vitesse": 1.0, "garder_hauteur": true, "volume": -12.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0 }] });
    banc.ailleurs(&videos[0], |f| (f.musique.choix, f.musique.pistes) = (ChoixMusique::Ici, vec![serde_json::from_value(piste).unwrap()]));
    banc.ailleurs(&videos[1], |f| (f.musique.choix, f.musique.deja) = (ChoixMusique::DejaDedans, [dedans.clone(), posee.clone()].into()));
    let fabrique = Fabrique { chemin: "couverture.jpg".into(), empreintes: Default::default(), sous_titres: Vec::new(), depart: None, reglages: String::new(), element: Some(couverture.clone()), le: maintenant() };
    banc.ailleurs(&videos[2], |f| drop(f.fabriques.insert(Role::Couverture, fabrique)));
    banc.relancer();
    let avant = banc.photo("Regie/Données de Régie/bibliotheque");
    let retirer = |ids: &[&Id]| banc.geste(json!({ "type": "retirer_elements", "elements": ids }));
    for (seul, combien) in [(&posee, "2 vidéos s'en servent encore"), (&dedans, "Une vidéo s'en sert encore"), (&couverture, "Une vidéo s'en sert encore")] {
        let refus = retirer(&[seul]).unwrap_err();
        assert!(refus.code == CodeErreur::DemandeInvalide && refus.message.starts_with(combien), "{}", refus.message);
    }
    // Le lot entier reste, même ce qui ne sert pas.
    assert!(retirer(&[&libre, &dedans, &couverture]).unwrap_err().message.starts_with("Rien n'a été retiré : 2 vidéos se servent encore de 2 de ces éléments."));
    assert!(banc.photo("Regie/Données de Régie/bibliotheque") == avant);
    let vus = banc.bibliotheque();
    let sert = |id: &Id| vus.iter().find(|v| v.id == *id).unwrap().videos;
    assert_eq!((sert(&posee), sert(&dedans), sert(&couverture), sert(&libre)), (2, 1, 1, 0));
    assert_eq!(banc.element(&posee).videos.iter().map(|v| v.titre.as_str()).collect::<std::collections::BTreeSet<_>>(), ["Vidéo 0", "Vidéo 1"].into());

    banc.ailleurs(&videos[1], |f| f.musique.choix = ChoixMusique::Sans);
    banc.relancer();
    let retirer = |ids: &[&Id]| banc.geste(json!({ "type": "retirer_elements", "elements": ids }));
    retirer(&[&libre, &dedans]).unwrap();
    assert_eq!((banc.historique()[0].as_str(), banc.elements().len()), ("2 musiques retirées", 2));
    basculer(&banc, "annuler");
    assert!(banc.elements().len() == 4 && banc.bibliotheque().iter().all(|v| v.adresse.is_some()));
}

#[test]
fn retirer_de_plusieurs_rayons_les_nomme_elements() {
    let banc = Banc::sans_source();
    banc.poser("vrac/porte.wav", son(9), 1);
    let (musique, bruit) = (banc.musique(1), banc.ajouter_elements("bruitage", &["vrac/porte.wav"]).ajoutes.remove(0));
    banc.geste(json!({ "type": "retirer_elements", "elements": [musique, bruit] })).unwrap();
    assert_eq!(banc.historique()[0], "2 éléments retirés");
}
