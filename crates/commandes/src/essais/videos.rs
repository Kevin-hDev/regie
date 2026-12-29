use super::*;
use crate::sources::PENDANT;
use regie_formats::{CodeErreur, EtatPose, Exigence, Role};
use std::sync::{Arc, Mutex};

fn en_cours(etape: &str) -> Value {
    json!({ "type": "en_cours", "liste": "video-courte", "etape": etape })
}

#[test]
fn classer_300_videos_est_une_seule_action() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(300);
    let Reponse::Classer(fait) = banc.ok(json!({ "type": "classer", "videos": ids, "etape": en_cours("script") })) else { unreachable!() };
    let Reponse::Historique(liste) = banc.ok(json!({ "type": "historique" })) else { unreachable!() };
    assert_eq!(liste[0].quoi, "Étape changée pour 300 vidéos");
    banc.ok(json!({ "type": "annuler", "action": fait.action }));
    assert!(ids.iter().all(|id| banc.fiche(id).etape == Etape::ATrier));
}

#[test]
fn une_etape_inconnue_est_refusee_et_rien_a_changer_ne_note_rien() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    assert_eq!(code(banc.agir(json!({ "type": "classer", "videos": [id], "etape": en_cours("nulle-part") }))), CodeErreur::DemandeInvalide);
    let Reponse::Renommer(fait) = banc.ok(json!({ "type": "renommer", "video": id, "titre": "Vidéo 0" })) else { unreachable!() };
    assert!(fait.action.is_none());
}

#[test]
fn changer_les_listes_ne_perd_aucune_video() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": en_cours("script") }));
    let listes = json!([{ "id": "video-courte", "nom": "Courte", "etapes": [{ "id": "idee", "nom": "Idée", "exigences": [] }, { "id": "prete", "nom": "Prête", "exigences": [] }] }]);
    let erreur = banc.agir(json!({ "type": "changer_listes", "listes": listes })).unwrap_err();
    assert!(erreur.message.contains("1 vidéo"), "{}", erreur.message);
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": en_cours("idee") }));
    banc.ok(json!({ "type": "changer_listes", "listes": listes }));
}

const RIEN_DE_FAIT: crate::etapes::Constate = crate::etapes::Constate { pose: EtatPose::Jamais, ecrit: false, prete: false, montage: false };

#[test]
fn ce_qui_manque_suit_l_etape() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let listes = crate::etapes::listes(regie_formats::Modele::VideoCourte);
    let manque = |etape: Value| {
        let mut fiche = banc.fiche(&id);
        fiche.etape = serde_json::from_value(etape).unwrap();
        crate::etapes::manquants(&fiche, &listes, RIEN_DE_FAIT).into_iter().map(|m| (m.quoi, m.maintenant)).collect::<Vec<_>>()
    };
    for calme in ["a_trier", "publiee", "abandonnee"] {
        assert!(manque(json!({ "type": calme })).is_empty());
    }
    use Exigence::{AucunRetour, Couverture, Legende, Musique, Script, Video};
    assert_eq!(manque(en_cours("script")), [(Script, true), (Video, false), (Musique, false), (Couverture, false), (Legende, false)]);
    banc.retour(&id, "à reprendre").unwrap();
    assert_eq!(manque(en_cours("finition")), [(Musique, true), (Couverture, true), (Legende, true), (AucunRetour, true)]);
}

/// Ajoutée dans l'application du réseau, la musique ne se pose pas ici : l'attendre bloquerait la vidéo pour toujours.
#[test]
fn une_musique_de_l_application_du_reseau_ne_manque_plus() {
    use regie_formats::ChoixMusique;
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let mut listes = crate::etapes::listes(regie_formats::Modele::VideoCourte);
    listes[0].etapes.iter_mut().find(|e| e.id.to_string() == "finition").unwrap().exigences = vec![Exigence::Musique];
    let mut fiche = banc.fiche(&id);
    fiche.etape = serde_json::from_value(en_cours("finition")).unwrap();
    for (choix, attendue) in [(ChoixMusique::AChoisir, 1), (ChoixMusique::DansLeReseau, 0), (ChoixMusique::DejaDedans, 0), (ChoixMusique::Sans, 0)] {
        fiche.musique.choix = choix;
        assert_eq!(crate::etapes::manquants(&fiche, &listes, RIEN_DE_FAIT).len(), attendue, "{choix:?}");
    }
}

#[test]
fn designer_un_fichier_puis_le_retirer() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/final.mp4"), vec![7; 200_000]).unwrap();
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "v0/final.mp4" }));
    let piece = banc.fiche(&id).pieces.remove(&Role::Finale).unwrap();
    assert!(piece.choisi && piece.repere.octets == 200_000 && piece.repere.bouts.len() == 64);
    assert!(banc.regie.fichier(&id, "v0/final.mp4").is_ok());
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": null }));
    // Le rôle vidé exprès reste noté, pour ne pas être redeviné à la relecture ; désigner à nouveau l'efface.
    let fiche = banc.fiche(&id);
    assert!(fiche.pieces.is_empty() && fiche.ecartes.contains(&Role::Finale));
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "v0/final.mp4" }));
    assert!(banc.fiche(&id).ecartes.is_empty());
}

/// Le sous-dossier peut être énorme : son relevé ne retient personne, et ce qui change pendant ce temps n'est pas écrasé.
#[test]
fn rendre_le_choix_a_regie_laisse_l_appli_libre_pendant_le_releve() {
    let banc = Arc::new(Banc::pret());
    let id = banc.poser_fiches(1).remove(0);
    banc.poser("videos/v0/film.mp4", "film", 1);
    let rendre = || banc.agir(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": null }));
    let (dehors, la) = (Arc::clone(&banc), id.clone());
    PENDANT.set(Some(Box::new(move || {
        assert!(dehors.regie.etat.try_lock().is_ok(), "le relevé tient l'état");
        dehors.ok(json!({ "type": "renommer", "video": la, "titre": "Neuf" }));
    })));
    assert_eq!(code(rendre()), CodeErreur::ChangeAilleurs);
    assert!(banc.fiche(&id).titre == "Neuf" && banc.fiche(&id).pieces.is_empty());
    let annonces = banc.ecouter();
    rendre().unwrap();
    let piece = &banc.fiche(&id).pieces[&Role::Regarder];
    assert!(piece.chemin == "v0/film.mp4" && !piece.choisi);
    assert_eq!(annonces.try_recv(), Ok(regie_formats::Evenement::Videos { videos: None }));
}

#[test]
fn les_retours_s_ajoutent_se_modifient_se_retirent_et_sont_bornes() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "coupe ici").unwrap();
    let retour = banc.fiche(&id).retours[0].id.clone();
    banc.ok(json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": null, "etat": "fait", "reponse": "coupé" }));
    let lu = banc.fiche(&id).retours.remove(0);
    assert_eq!((lu.texte.as_str(), lu.reponse.as_deref()), ("coupe ici", Some("coupé")));
    banc.ok(json!({ "type": "retirer_retour", "video": id, "retour": retour }));
    assert!(banc.fiche(&id).retours.is_empty());
    assert_eq!(code(banc.agir(json!({ "type": "retirer_retour", "video": id, "retour": retour }))), CodeErreur::Introuvable);
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    let fiche = atelier.fiches.par_id.get_mut(&id).unwrap();
    let modele = regie_formats::Retour { id: nouvel_id(), instant_s: 0.0, texte: "x".into(), point: None, etat: regie_formats::EtatRetour::Clos, reponse: None, reponse_par: Default::default(), par: Default::default(), cree_le: maintenant() };
    fiche.retours = vec![modele; 500];
    fs::write(banc.fichier_fiche(&id), serde_json::to_vec(fiche).unwrap()).unwrap();
    drop(etat);
    assert_eq!(code(banc.retour(&id, "un de trop")), CodeErreur::Plein);
}

#[test]
fn retirer_une_source_garde_les_fichiers_et_s_annule() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    fs::write(banc.chemin("videos/v0/film.mp4"), "x").unwrap();
    banc.ok(json!({ "type": "retirer_source", "source": "s" }));
    assert!(ids.iter().all(|id| !banc.fichier_fiche(id).exists()) && banc.chemin("videos/v0/film.mp4").exists());
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(ids.iter().all(|id| banc.fichier_fiche(id).exists()));
}

#[test]
fn les_changements_sont_annonces_et_l_oreille_peut_rappeler() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let recus = Arc::new(Mutex::new(Vec::new()));
    let copie = recus.clone();
    banc.regie.ecouter(Box::new(move |e| copie.lock().unwrap().push(e)));
    banc.retour(&id, "là").unwrap();
    assert_eq!(*recus.lock().unwrap(), [regie_formats::Evenement::Videos { videos: None }]);
}

#[test]
fn une_video_retiree_est_ignoree_a_la_relecture_et_l_annulation_l_oublie() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let ignores = |banc: &Banc| crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap().sources.remove(0).ignores;
    banc.ok(json!({ "type": "retirer_videos", "videos": [ids[0]] }));
    assert_eq!(ignores(&banc), ["v0"]);
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(ignores(&banc).is_empty() && banc.fichier_fiche(&ids[0]).is_file());
    // Plusieurs à la fois : un seul geste, donc une seule annulation. Une inconnue dans le lot : rien n'est retiré.
    let inconnue = "00000000-0000-4000-8000-000000000000";
    assert_eq!(code(banc.agir(json!({ "type": "retirer_videos", "videos": [ids[0], inconnue] }))), CodeErreur::Introuvable);
    assert!(ignores(&banc).is_empty() && banc.fichier_fiche(&ids[0]).is_file());
    banc.ok(json!({ "type": "retirer_videos", "videos": ids }));
    assert_eq!(ignores(&banc).into_iter().collect::<std::collections::BTreeSet<_>>(), ["v0".into(), "v1".into()].into());
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert!(ignores(&banc).is_empty() && ids.iter().all(|id| banc.fichier_fiche(id).is_file()));
}
