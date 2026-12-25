//! Un historique par vidéo : ce qui s'y range, ce qui s'y oublie, ce qui n'y entre pas, ce qu'une entrée forgée ne peut pas faire.
use super::*;
use crate::historique::{noter_reperes, Defaire};
use crate::reperes::empreinte;
use regie_formats::{ActionPassee, CodeErreur, Fabrique, Piece, Role};

pub(super) fn actions(banc: &Banc, video: Option<&Id>) -> Vec<ActionPassee> {
    let Reponse::Historique(liste) = banc.ok(json!({ "type": "historique", "video": video })) else { unreachable!() };
    liste
}

pub(super) fn dernier(banc: &Banc) -> ActionPassee {
    actions(banc, None).remove(0)
}

/// `annuler` ou `retablir` la dernière.
pub(super) fn basculer(banc: &Banc, sens: &str) -> ActionPassee {
    match banc.ok(json!({ "type": sens, "action": null })) {
        Reponse::Annuler(passee) | Reponse::Retablir(passee) => passee,
        autre => unreachable!("{autre:?}"),
    }
}

/// La fiche telle qu'elle est écrite, sans son numéro ni sa date d'écriture.
pub(super) fn nu(banc: &Banc, id: &Id) -> String {
    serde_json::to_string_pretty(&Fiche { revision: 0, modifiee_le: String::new(), ..banc.fiche(id) }).unwrap()
}

fn dossier(banc: &Banc, id: &Id) -> PathBuf {
    banc.chemin(&format!("Regie/historique/{id}"))
}

fn libelles(liste: &[ActionPassee]) -> Vec<&str> {
    liste.iter().map(|a| a.quoi.as_str()).collect()
}

/// Critère 2.
#[test]
fn seules_les_douze_dernieres_videos_touchees_gardent_leur_historique() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(13);
    banc.ok(json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } }));
    let commun = |banc: &Banc| fs::read_dir(banc.chemin("Regie/historique")).unwrap().filter(|e| e.as_ref().unwrap().path().is_file()).count();
    assert_eq!(commun(&banc), 2);
    for id in &ids[..12] {
        banc.retour(id, "un").unwrap();
    }
    // La première, touchée de nouveau, n'est plus la plus ancienne.
    banc.retour(&ids[0], "deux").unwrap();
    assert!(ids[..12].iter().all(|id| dossier(&banc, id).is_dir()));
    banc.retour(&ids[12], "un").unwrap();
    let restent: Vec<bool> = ids.iter().map(|id| dossier(&banc, id).exists()).collect();
    assert_eq!(restent.iter().enumerate().filter(|(_, reste)| !**reste).map(|(rang, _)| rang).collect::<Vec<_>>(), [1]);
    assert_eq!((commun(&banc), actions(&banc, Some(&ids[0])).len(), actions(&banc, None).len()), (2, 2, 15));
    // Le contenu décide de la place, pas le champ `video` : une source retirée touche toutes les vidéos et l'atelier.
    banc.ok(json!({ "type": "retirer_source", "source": "s" }));
    assert_eq!(commun(&banc), 3);
}

/// Critère 3.
#[test]
fn une_nouvelle_action_oublie_les_annulees_de_la_meme_video_seulement() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    banc.retour(&ids[0], "un").unwrap();
    banc.retour(&ids[0], "deux").unwrap();
    basculer(&banc, "annuler");
    basculer(&banc, "annuler");
    banc.retour(&ids[1], "ailleurs").unwrap();
    assert_eq!(actions(&banc, Some(&ids[0])).iter().map(|a| a.annulee).collect::<Vec<_>>(), [true, true]);
    basculer(&banc, "retablir");
    assert_eq!(banc.fiche(&ids[0]).retours[0].texte, "un");
    banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": "Autre chose" }));
    assert_eq!(libelles(&actions(&banc, Some(&ids[0]))), ["Titre changé", "Retour ajouté"]);
    assert_eq!(code(banc.agir(json!({ "type": "retablir", "action": null }))), CodeErreur::Introuvable);
}

/// Une frappe ne se regroupe ni avec une action annulée, ni par-dessus des actions annulées.
#[test]
fn une_frappe_apres_une_annulation_est_une_nouvelle_action() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let ecrire = |avant: &str, apres: &str| banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": apres, "empreinte": empreinte(avant.as_bytes()) }));
    fs::write(banc.chemin("videos/v0/s.txt"), "a").unwrap();
    ecrire("a", "ab");
    basculer(&banc, "annuler");
    ecrire("a", "ac");
    ecrire("ac", "acd");
    assert_eq!(actions(&banc, Some(&id)).len(), 1);
    basculer(&banc, "annuler");
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "a");
}

fn piece(chemin: &str, choisi: bool) -> Piece {
    Piece { chemin: chemin.into(), repere: crate::reperes::inconnu(3), choisi }
}

/// Ce que fera la pose : la fiche change par la porte commune, sans entrée.
fn poser_la_musique(banc: &Banc, id: &Id) {
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    let mut fiche = atelier.video(id).unwrap().clone();
    let fabrique = Fabrique { chemin: "v0/film-finale.mp4".into(), empreintes: vec![empreinte(b"son")], depart: None, reglages: String::new(), element: None, le: maintenant() };
    fiche.fabriques.insert(Role::Finale, fabrique);
    fiche.pieces.insert(Role::Finale, piece("v0/film-finale.mp4", false));
    noter_reperes(atelier, vec![Changement::Fiche(id.clone(), Some(Box::new(fiche)))]).unwrap();
}

/// Critère 6.
#[test]
fn ce_que_regie_fabrique_ou_devine_entre_deux_gestes_n_en_est_pas_un() {
    let banc = Banc::sans_source();
    banc.poser("s/v0/film.mp4", "film", 0);
    assert_eq!(banc.ajouter("s", "dossier").ajoutees, 1);
    let id = banc.fiches().into_values().next().unwrap().id;
    banc.retour(&id, "un").unwrap();
    banc.retour(&id, "deux").unwrap();
    poser_la_musique(&banc, &id);
    // Un script arrive, et le dossier change de nom : Régie retrouve tout.
    banc.poser("s/v0/script.txt", "texte", 1);
    fs::rename(banc.chemin("s/v0"), banc.chemin("s/autre nom")).unwrap();
    banc.relire();
    let fabriquee = banc.fiche(&id);
    assert!(fabriquee.pieces.contains_key(&Role::Script) && fabriquee.dossier == "autre nom");
    assert_eq!(libelles(&actions(&banc, None)), ["Retour ajouté", "Retour ajouté", "Dossier de vidéos ajouté"]);
    for retours in [1, 0] {
        assert_eq!(basculer(&banc, "annuler").quoi, "Retour ajouté");
        let fiche = banc.fiche(&id);
        assert_eq!((fiche.retours.len(), &fiche.pieces, &fiche.fabriques, &fiche.dossier), (retours, &fabriquee.pieces, &fabriquee.fabriques, &fabriquee.dossier));
    }
    basculer(&banc, "retablir");
    basculer(&banc, "retablir");
    assert_eq!(banc.fiche(&id).retours, fabriquee.retours);
}

/// Critère 7, et un rôle vidé : c'est aussi un choix, donc le fichier deviné revient avec lui.
#[test]
fn une_version_choisie_puis_remplacee_revient() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    for nom in ["a.mp4", "b.mp4"] {
        fs::write(banc.chemin(&format!("videos/v0/{nom}")), nom).unwrap();
    }
    let finale = |banc: &Banc| banc.fiche(&id).pieces.get(&Role::Finale).map(|p| (p.chemin.clone(), p.choisi));
    let designer = |chemin: Option<&str>| banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": chemin }));
    designer(Some("v0/a.mp4"));
    designer(Some("v0/b.mp4"));
    basculer(&banc, "annuler");
    assert_eq!(finale(&banc), Some(("v0/a.mp4".into(), true)));
    basculer(&banc, "retablir");
    assert_eq!(finale(&banc), Some(("v0/b.mp4".into(), true)));
    basculer(&banc, "annuler");
    basculer(&banc, "annuler");
    assert_eq!(finale(&banc), None);
    poser_la_musique(&banc, &id);
    designer(None);
    assert_eq!(finale(&banc), None);
    basculer(&banc, "annuler");
    assert_eq!(finale(&banc), Some(("v0/film-finale.mp4".into(), false)));
}

/// Une action écrite par quelqu'un d'autre, à la place qu'il veut.
pub(super) fn forger(banc: &Banc, lieu: &str, id: &str, defaire: Value) {
    let entree = json!({ "version": 1, "id": id, "le": "2026-12-25T10:00:00Z", "quoi": "Titre changé", "video": null, "defaire": defaire });
    let lieu = banc.chemin(&format!("Regie/historique/{lieu}.json"));
    fs::create_dir_all(lieu.parent().unwrap()).unwrap();
    fs::write(lieu, entree.to_string()).unwrap();
}

/// Critère 11.
#[test]
fn une_entree_forgee_ne_vise_que_sa_video_et_rien_de_l_utilisateur() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let vers = |id: &Id, titre: &str| json!([Defaire::Fiche { id: id.clone(), avant: Some(Box::new(Fiche { titre: titre.into(), ..banc.fiche(id) })), apres: Some(crate::fiches::trace(&banc.fiche(id)).unwrap()) }]);
    // Bien rangée, elle vaut une vraie. Dans le dossier d'une autre vidéo, au dossier commun ou sous un autre nom, elle n'existe pas.
    forger(&banc, &format!("{}/zz1", ids[0]), "zz1", vers(&ids[0], "forgé"));
    assert!(dernier(&banc).annulable);
    fs::remove_file(dossier(&banc, &ids[0]).join("zz1.json")).unwrap();
    for (lieu, id) in [(format!("{}/zz2", ids[1]), "zz2"), ("zz3".into(), "zz3"), (format!("{}/zz4", ids[0]), "zz5")] {
        forger(&banc, &lieu, id, vers(&ids[0], "forgé"));
        assert_eq!(dernier(&banc).quoi, "Source d'essai", "{lieu}");
        assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": id }))), CodeErreur::Introuvable);
    }
    // Une fiche d'avant qui en est une autre.
    let mut autre = vers(&ids[0], "forgé");
    autre[0]["avant"]["id"] = json!(ids[1]);
    forger(&banc, &format!("{}/zz6", ids[0]), "zz6", autre);
    assert!(!dernier(&banc).annulable);
    // Un fichier de l'utilisateur, à effacer ou à créer, ou qui n'est pas un texte.
    fs::write(banc.chemin("videos/v0/script.txt"), "à moi").unwrap();
    fs::write(banc.chemin("videos/v0/film.mp4"), "").unwrap();
    for (i, (sorte, chemin, apres)) in [("cree", "v0/script.txt", "à moi"), ("cree", "v0/film.mp4", ""), ("efface", "v0/script.txt", ""), ("efface", "v0/neuf.mp4", ""), ("efface", "../neuf.txt", ""), ("efface", "absent/neuf.txt", "")].into_iter().enumerate() {
        forger(&banc, &format!("{}/zzz{i}", ids[0]), &format!("zzz{i}"), json!([{ "type": sorte, "video": ids[0], "chemin": chemin, "apres": empreinte(apres.as_bytes()) }]));
        assert!(!dernier(&banc).annulable, "{sorte} {chemin}");
        assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs, "{sorte} {chemin}");
    }
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/script.txt")).unwrap(), "à moi");
    assert!(banc.chemin("videos/v0/film.mp4").is_file() && !banc.chemin("videos/neuf.txt").exists() && !banc.chemin("neuf.txt").exists());
}

/// Critère 11 : cent actions de 500 Mo dans autant de dossiers ne se lisent pas pour en montrer la liste.
#[test]
fn les_entrees_trop_grosses_ne_se_lisent_pas_dossier_apres_dossier() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(12);
    for id in &ids {
        for rang in 0..9 {
            forger(&banc, &format!("{id}/zz{rang}"), &format!("zz{rang}"), json!([]));
            // Creux : 500 Mo pour le système, rien sur le disque.
            fs::OpenOptions::new().write(true).open(dossier(&banc, id).join(format!("zz{rang}.json"))).unwrap().set_len(500 << 20).unwrap();
        }
    }
    let debut = std::time::Instant::now();
    actions(&banc, None);
    banc.agir(json!({ "type": "annuler", "action": null })).unwrap_err();
    banc.retour(&ids[0], "un").unwrap();
    assert!(debut.elapsed().as_secs() < 20, "{:?}", debut.elapsed());
}
