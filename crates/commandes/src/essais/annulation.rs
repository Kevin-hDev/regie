//! Point 6 : chaque action s'annule, et seulement si rien n'a changé depuis.
use super::*;
use crate::reperes::empreinte;
use regie_formats::CodeErreur;

fn historique(banc: &Banc) -> Vec<regie_formats::ActionPassee> {
    let Reponse::Historique(liste) = banc.ok(json!({ "type": "historique" })) else { unreachable!() };
    liste
}

fn atelier_nu(banc: &Banc) -> Value {
    let mut valeur: Value = serde_json::from_slice(&fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap()).unwrap();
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
        assert_eq!((historique(&banc).len(), historique(&banc)[0].annulee), (nombre, true));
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

/// Une vidéo, et une action écrite par quelqu'un d'autre dans l'historique, la plus récente de toutes.
fn forger(cible: &str, contenu: &[u8], sorte: &str) -> Banc {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos").join(cible), contenu).unwrap();
    let versions = banc.chemin(&format!("Regie/Données de Régie/textes/{id}/{}", &empreinte(cible.as_bytes())[..32]));
    fs::create_dir_all(&versions).unwrap();
    fs::write(versions.join("aaaa.txt"), "d'un autre").unwrap();
    let defaire = json!({ "type": sorte, "video": id, "chemin": cible, "version": "aaaa", "apres": empreinte(contenu) });
    let entree = json!({ "version": 1, "id": "zzzz", "le": "2026-12-25T10:00:00Z", "quoi": "Titre changé", "video": id, "defaire": [defaire] });
    let lieu = forgees(&banc);
    fs::create_dir_all(&lieu).unwrap();
    fs::write(lieu.join("zzzz.json"), entree.to_string()).unwrap();
    banc
}

/// Où cette action se range : elle ne vise qu'une vidéo.
fn forgees(banc: &Banc) -> PathBuf {
    banc.chemin(&format!("Regie/Données de Régie/historique/{}", banc.fiches()["Vidéo 0"].id))
}

#[test]
fn annuler_ne_touche_qu_a_des_textes_et_n_efface_qu_un_texte_vide() {
    let seul: &[u8] = b"le seul exemplaire";
    for (cible, contenu, sorte) in [("v0/film.mp4", seul, "cree"), ("v0/film.mp4", seul, "texte"), ("v0/script.txt", seul, "cree"), ("../dehors.txt", b"", "cree"), ("../dehors.txt", seul, "texte")] {
        let banc = forger(cible, contenu, sorte);
        assert!(!historique(&banc)[0].annulable, "{cible} {sorte}");
        assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs, "{cible} {sorte}");
        assert_eq!(fs::read(banc.chemin("videos").join(cible)).unwrap(), contenu, "{cible} {sorte}");
    }
}

/// Chaque morceau fait relire son texte : une seule entrée forgée pourrait en répéter un gros des milliers de fois.
#[test]
fn une_action_qui_vise_plusieurs_textes_ne_vient_pas_de_regie() {
    let banc = forger("v0/script.txt", b"x", "texte");
    assert!(historique(&banc)[0].annulable);
    let lieu = forgees(&banc).join("zzzz.json");
    let mut entree: Value = serde_json::from_slice(&fs::read(&lieu).unwrap()).unwrap();
    entree["defaire"] = json!([entree["defaire"][0], entree["defaire"][0]]);
    fs::write(&lieu, entree.to_string()).unwrap();
    assert!(!historique(&banc)[0].annulable);
}

/// Chaque entrée fait relire un texte : un dossier rempli par quelqu'un d'autre occuperait l'appli des heures.
#[test]
fn cent_actions_au_plus_sont_lues() {
    let banc = forger("v0/script.txt", b"x", "texte");
    let texte = fs::read_to_string(forgees(&banc).join("zzzz.json")).unwrap();
    for i in 0..150 {
        fs::write(forgees(&banc).join(format!("z{i}.json")), texte.replace("zzzz", &format!("z{i}"))).unwrap();
    }
    assert_eq!(historique(&banc).len(), 100);
}

#[test]
fn une_action_dont_la_version_d_avant_manque_ne_s_annule_pas() {
    let banc = forger("v0/script.txt", b"x", "texte");
    assert!(historique(&banc)[0].annulable);
    fs::remove_dir_all(banc.chemin("Regie/Données de Régie/textes")).unwrap();
    assert!(!historique(&banc)[0].annulable);
}

#[test]
fn une_action_qui_vise_un_texte_enorme_ne_s_annule_pas() {
    let banc = forger("v0/script.txt", &vec![b'x'; 20 * 1024 * 1024 + 1], "texte");
    assert!(!historique(&banc)[0].annulable);
}

#[cfg(unix)]
#[test]
fn une_action_qui_vise_un_tube_ne_fige_pas_l_historique() {
    let banc = forger("v0/script.txt", b"", "cree");
    let piege = banc.chemin("videos/v0/script.txt");
    fs::remove_file(&piege).unwrap();
    super::fabrique::tube(&piege);
    let Reponse::Historique(liste) = super::fabrique::sans_figer(&banc, json!({ "type": "historique" }), &piege).unwrap() else { unreachable!() };
    assert!(!liste[0].annulable);
}

/// Une action écrite par quelqu'un d'autre, sous un nom qui la range après toutes les vraies.
fn poser_action(banc: &Banc, nom: &str, quoi: &str, le: &str, defaire: Value) {
    let entree = json!({ "version": 1, "id": nom, "le": le, "quoi": quoi, "video": null, "defaire": defaire });
    fs::write(banc.chemin(&format!("Regie/Données de Régie/historique/{nom}.json")), entree.to_string()).unwrap();
}

#[test]
fn une_action_au_libelle_demesure_ne_se_montre_pas() {
    let banc = Banc::pret();
    let (juste, trop) = ("é".repeat(200), "é".repeat(201));
    poser_action(&banc, "zzz1", &juste, "2026-12-25T10:00:00Z", json!([]));
    poser_action(&banc, "zzz2", &trop, "2026-12-25T10:00:00Z", json!([]));
    poser_action(&banc, "zzz3", "Titre changé", &trop, json!([]));
    let montrees: Vec<_> = historique(&banc).into_iter().map(|a| a.quoi).collect();
    assert_eq!(montrees, [juste.as_str(), "Source d'essai"]);
}

/// Lu une fois par action, un gros `atelier.json` figerait l'appli des minutes. Comparé à une seule action : pas de seuil en secondes.
#[test]
fn cent_actions_sur_les_dossiers_ne_lisent_l_atelier_qu_une_fois() {
    let banc = Banc::pret();
    let lieu = banc.chemin("Regie/Données de Régie/atelier.json");
    let mut octets = fs::read(&lieu).unwrap();
    let fiche: Value = serde_json::from_slice(&octets).unwrap();
    octets.resize(4 * 1024 * 1024, b' ');
    fs::write(&lieu, octets).unwrap();
    // La meilleure de trois : l'ordinateur peut faire autre chose pendant l'une d'elles.
    let mesurer = || {
        let une = || {
            let debut = std::time::Instant::now();
            (historique(&banc).len(), debut.elapsed())
        };
        [une(), une(), une()].into_iter().min_by_key(|(_, duree)| *duree).unwrap()
    };
    let (_, une) = mesurer();
    (0..99).for_each(|i| poser_action(&banc, &format!("zz{i:02}"), "Dossier retiré", "2026-12-25T10:00:00Z", json!([{ "type": "atelier", "avant": fiche, "apres": "0" }])));
    let (nombre, cent) = mesurer();
    assert_eq!(nombre, 100);
    assert!(cent < une * 20, "une action : {une:?}, cent : {cent:?}");
}

#[test]
fn annuler_un_retrait_ne_depasse_pas_le_nombre_de_videos() {
    let mut banc = Banc::pret();
    let ids = banc.poser_fiches(regie_formats::bornes::VIDEOS_MAX);
    banc.ok(json!({ "type": "retirer_videos", "videos": [ids[0]] }));
    let retrait = historique(&banc)[0].id.clone();
    banc.poser("videos/neuf/film.mp4", "film", 1);
    assert_eq!(banc.relire().ajoutees, 1);
    let refus = banc.agir(json!({ "type": "annuler", "action": retrait })).unwrap_err();
    assert_eq!(refus.code, CodeErreur::Plein);
    // Ce que la phrase conseille marche.
    assert!(refus.message.contains("Annule d'abord"), "{}", refus.message);
    banc.ok(json!({ "type": "annuler", "action": null }));
    banc.ok(json!({ "type": "annuler", "action": retrait }));
    banc.relancer();
    assert!(banc.demarrage().illisibles.is_empty() && banc.fichier_fiche(&ids[0]).is_file());
}

/// Le dossier ajouté, puis une vidéo de plus trouvée dedans : défaire l'ajout la laisserait sans dossier.
#[test]
fn une_source_ne_repart_pas_sous_les_videos_arrivees_apres_elle() {
    let banc = Banc::sans_source();
    banc.poser("clips/un/a.mp4", "a", 1);
    banc.ajouter("clips", "dossier");
    let ajout = historique(&banc)[0].id.clone();
    banc.poser("clips/deux/b.mp4", "b", 1);
    assert_eq!(banc.relire().ajoutees, 1);
    assert!(!historique(&banc)[1].annulable);
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": ajout }))), CodeErreur::ChangeAilleurs);
    assert_eq!((banc.sources().len(), banc.videos().len()), (1, 2));
    // Dans l'ordre, tout se défait.
    (0..2).for_each(|_| drop(banc.ok(json!({ "type": "annuler", "action": null }))));
    assert_eq!((banc.sources().len(), banc.videos().len()), (0, 0));
}
