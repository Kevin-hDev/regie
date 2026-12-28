//! Annuler et rétablir : un même basculement, dans les deux sens, aussi loin que l'historique remonte.
use super::historique::{actions, basculer, dernier, nu};
use super::*;
use regie_formats::CodeErreur;

/// Critère 1.
#[test]
fn cent_annulations_puis_cent_retablissements_rendent_chaque_etat() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let mut etats = Vec::new();
    for i in 0..101 {
        if i % 2 == 0 {
            banc.ok(json!({ "type": "renommer", "video": id, "titre": format!("T{i}") }));
        } else {
            banc.retour(&id, &format!("retour {i}")).unwrap();
        }
        etats.push(nu(&banc, &id));
    }
    for etat in etats.iter().rev().skip(1) {
        let rendue = basculer(&banc, "annuler");
        assert!(rendue.annulee && rendue.annulable);
        assert_eq!(nu(&banc, &id), *etat);
    }
    let passees = actions(&banc, Some(&id));
    assert!(passees.len() == 100 && passees.iter().all(|a| a.annulee));
    for etat in &etats[1..] {
        basculer(&banc, "retablir");
        assert_eq!(nu(&banc, &id), *etat);
    }
    assert!(actions(&banc, Some(&id)).iter().all(|a| !a.annulee));
}

/// Critère 4, et la phrase juste pour chaque refus.
#[test]
fn ce_qui_est_annule_se_retablit_apres_une_reouverture() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let refus = |banc: &Banc, demande: Value| {
        let refus = banc.agir(demande).unwrap_err();
        assert_eq!(refus.code, CodeErreur::Introuvable);
        refus.message
    };
    let rien_a_retablir = refus(&banc, json!({ "type": "retablir", "action": null }));
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Neuf" }));
    let action = dernier(&banc).id;
    let pas_annulee = refus(&banc, json!({ "type": "retablir", "action": action }));
    banc.ok(json!({ "type": "annuler", "action": action }));
    assert_eq!(banc.fiche(&id).titre, "Vidéo 0");
    let deja = refus(&banc, json!({ "type": "annuler", "action": action }));
    banc.relancer();
    let vue = dernier(&banc);
    assert!(vue.annulee && vue.annulable && vue.id == action);
    banc.ok(json!({ "type": "retablir", "action": action }));
    assert_eq!(banc.fiche(&id).titre, "Neuf");
    let inconnue = refus(&banc, json!({ "type": "annuler", "action": "absente" }));
    // Il reste la source, annulée à son tour, puis plus rien. Posée sans historique, sa vidéo la retiendrait.
    banc.ok(json!({ "type": "annuler", "action": null }));
    fs::remove_file(banc.fichier_fiche(&id)).unwrap();
    banc.relancer();
    banc.ok(json!({ "type": "annuler", "action": null }));
    let rien_a_annuler = refus(&banc, json!({ "type": "annuler", "action": null }));
    let phrases: std::collections::BTreeSet<_> = [rien_a_retablir, pas_annulee, deja, inconnue, rien_a_annuler].into();
    assert_eq!(phrases.len(), 5, "{phrases:?}");
}

#[test]
fn le_retablissement_rend_la_derniere_annulee_quelle_que_soit_la_video() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    banc.retour(&ids[0], "un").unwrap();
    let premiere = dernier(&banc).id;
    banc.retour(&ids[1], "deux").unwrap();
    // La plus ancienne d'abord : c'est la date de l'annulation qui compte, pas celle de l'action.
    banc.ok(json!({ "type": "annuler", "action": premiere }));
    banc.ok(json!({ "type": "annuler", "action": null }));
    basculer(&banc, "retablir");
    assert_eq!((banc.fiche(&ids[0]).retours.len(), banc.fiche(&ids[1]).retours.len()), (0, 1));
    basculer(&banc, "retablir");
    assert_eq!(banc.fiche(&ids[0]).retours.len(), 1);
}

#[test]
fn un_texte_ecrit_et_un_texte_cree_vont_et_viennent() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let (script, notes) = (banc.chemin("videos/v0/script.txt"), banc.chemin("videos/v0/notes.txt"));
    fs::write(&script, "avant").unwrap();
    let empreinte = crate::reperes::empreinte(b"avant");
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": "après", "empreinte": empreinte }));
    banc.ok(json!({ "type": "creer_texte", "video": id, "nom": "notes", "role": "legende" }));
    let lire = || (fs::read_to_string(&script).unwrap(), fs::read_to_string(&notes).ok(), banc.fiche(&id).pieces.len());
    let etats = [("avant".into(), None, 0), ("après".into(), None, 0), ("après".into(), Some(String::new()), 1)];
    for _ in 0..12 {
        assert_eq!(lire(), etats[2]);
        basculer(&banc, "annuler");
        assert_eq!(lire(), etats[1]);
        basculer(&banc, "annuler");
        assert_eq!(lire(), etats[0]);
        basculer(&banc, "retablir");
        basculer(&banc, "retablir");
    }
    // Un fichier apparu entre-temps au même endroit n'est pas recouvert, et un texte rempli n'est pas effacé.
    basculer(&banc, "annuler");
    fs::write(&notes, "à moi").unwrap();
    assert!(!dernier(&banc).annulable);
    assert_eq!(code(banc.agir(json!({ "type": "retablir", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(fs::read_to_string(&notes).unwrap(), "à moi");
}

/// Critère 5.
#[test]
fn revenir_a_un_moment_dans_les_deux_sens() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let mut moments = vec![(None, nu(&banc, &ids[0]))];
    for i in 0..5 {
        banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": format!("T{i}") }));
        moments.push((Some(dernier(&banc).id), nu(&banc, &ids[0])));
        banc.retour(&ids[1], "à côté").unwrap();
    }
    for rang in [2, 5, 0, 3, 3, 1, 4] {
        let (action, etat) = &moments[rang];
        let Reponse::RevenirA(fait) = banc.ok(json!({ "type": "revenir_a", "video": ids[0], "action": action })) else { unreachable!() };
        assert!(fait.action.is_none() && nu(&banc, &ids[0]) == *etat, "moment {rang}");
        assert_eq!(actions(&banc, Some(&ids[0])).iter().filter(|a| !a.annulee).count(), rang);
    }
    assert_eq!(banc.fiche(&ids[1]).retours.len(), 5);
    // Une action d'une autre vidéo n'est pas un moment de celle-ci.
    let ailleurs = actions(&banc, Some(&ids[1])).remove(0).id;
    assert_eq!(code(banc.agir(json!({ "type": "revenir_a", "video": ids[0], "action": ailleurs }))), CodeErreur::Introuvable);
}

/// Deux actions qui passent chacune, et pas ensemble : rien ne se défait à moitié. Creux, les fichiers ne prennent pas de place sur le disque.
#[test]
fn revenir_a_un_moment_trop_lourd_ne_commence_pas() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    for titre in ["A", "B"] {
        banc.ok(json!({ "type": "renommer", "video": id, "titre": titre }));
    }
    for entree in fs::read_dir(banc.chemin(&format!("Regie/Données de Régie/historique/{id}"))).unwrap().flatten().filter(|e| e.path().is_file()) {
        fs::File::options().write(true).open(entree.path()).unwrap().set_len(300 << 20).unwrap();
    }
    assert_eq!(code(banc.agir(json!({ "type": "revenir_a", "video": id, "action": null }))), CodeErreur::DemandeInvalide);
    assert_eq!(banc.fiche(&id).titre, "B");
}

/// Critère 5 : arrêté par un changement venu d'ailleurs, l'état reste celui d'un des moments.
#[test]
fn revenir_a_un_moment_s_arrete_au_premier_refus() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/script.txt"), "avant").unwrap();
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "A" }));
    let empreinte = crate::reperes::empreinte(b"avant");
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": "après", "empreinte": empreinte }));
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "B" }));
    fs::write(banc.chemin("videos/v0/script.txt"), "d'un autre programme").unwrap();
    let annonces = banc.ecouter();
    assert_eq!(code(banc.agir(json!({ "type": "revenir_a", "video": id, "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!((banc.fiche(&id).titre.as_str(), actions(&banc, Some(&id)).iter().map(|a| a.annulee).collect::<Vec<_>>()), ("A", vec![true, false, false]));
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/script.txt")).unwrap(), "d'un autre programme");
    // Ce qui a bougé avant le refus se voit quand même aux écrans.
    assert!(annonces.try_iter().any(|e| e == regie_formats::Evenement::Videos { videos: Some(vec![id.clone()]) }));
}
