use super::*;
use regie_formats::CodeErreur;

fn choisir(banc: &Banc, dossier: &str) -> Result<Reponse, Erreur> {
    let lieu = banc.autoriser(dossier);
    banc.agir(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "podcast" }))
}

fn demarrage(regie: &Regie) -> regie_formats::Demarrage {
    match regie.agir(action(json!({ "type": "demarrage" }))).unwrap() {
        Reponse::Demarrage(d) => d,
        autre => unreachable!("{autre:?}"),
    }
}

#[test]
fn le_premier_lancement_propose_un_dossier_deja_autorise() {
    let banc = Banc::nu();
    let vu = demarrage(&banc.regie);
    assert!(vu.atelier.is_none() && vu.atelier_perdu.is_none());
    let modeles: Vec<_> = vu.modeles.iter().map(|m| (m.modele, m.liste.nom.as_str(), m.liste.etapes.len())).collect();
    use regie_formats::Modele::*;
    assert_eq!(modeles, [(VideoCourte, "Vidéo courte", 5), (VideoLongue, "Vidéo longue", 6), (Podcast, "Podcast", 5), (Vide, "Vide", 2)]);
    banc.ok(json!({ "type": "choisir_atelier", "lieu": vu.propose, "modele": "video_courte" }));
    let atelier = demarrage(&banc.regie).atelier.unwrap();
    assert_eq!(atelier.fiche.listes[0].nom, "Vidéo courte");
    assert_eq!(atelier.fiche.listes[0].etapes.len(), 5);
}

#[test]
fn un_atelier_existant_est_ouvert_tel_quel_et_une_place_prise_refusee() {
    let banc = Banc::nu();
    fs::create_dir_all(banc.chemin("plein/Régie")).unwrap();
    fs::write(banc.chemin("plein/Régie/film.mov"), "x").unwrap();
    assert_eq!(code(choisir(&banc, "plein")), CodeErreur::DemandeInvalide);
    assert_eq!(fs::read_dir(banc.chemin("plein/Régie")).unwrap().count(), 1);
    // Les fichiers que le système pose tout seul ne comptent pas.
    fs::create_dir(banc.chemin("vide")).unwrap();
    fs::write(banc.chemin("vide/.DS_Store"), "x").unwrap();
    choisir(&banc, "vide").unwrap();
    let lieu = banc.autoriser("vide");
    let Reponse::ChoisirAtelier(vu) = banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" })) else { unreachable!() };
    assert_eq!(vu.fiche.listes[0].nom, "Podcast");
}

#[test]
fn une_seconde_ouverture_est_occupee_puis_libre() {
    let banc = Banc::pret();
    let autre = ouvrir(banc.dossier.path(), "autre");
    let lieu = autre.autoriser(&[banc.chemin("Regie")]).unwrap().remove(0);
    let demande = action(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    assert_eq!(autre.agir(demande.clone()).unwrap_err().code, CodeErreur::Occupe);
    let meme_ordinateur = ouvrir(banc.dossier.path(), "ordi");
    assert_eq!(meme_ordinateur.agir(action(json!({ "type": "demarrage" }))).unwrap_err().code, CodeErreur::Occupe);
    banc.regie.fermer();
    autre.agir(demande).unwrap();
    assert_eq!(banc.agir(json!({ "type": "historique" })).unwrap_err().code, CodeErreur::Arrete);
}

#[test]
fn le_journal_dit_chaque_ouverture_et_une_seule_fermeture() {
    let banc = Banc::pret();
    banc.regie.fermer();
    banc.regie.fermer();
    let journal = fs::read_to_string(banc.chemin("ordi/journal.jsonl")).unwrap();
    let combien = |mot: &str| journal.lines().filter(|l| l.contains(&format!("\"evenement\":\"{mot}\""))).count();
    assert_eq!((combien("ouverture"), combien("fermeture")), (1, 1), "{journal}");
    assert!(journal.lines().last().unwrap().contains("fermeture"));
}

#[test]
fn un_atelier_deplace_est_dit_perdu() {
    let mut banc = Banc::pret();
    banc.regie.fermer();
    fs::rename(banc.chemin("Regie"), banc.chemin("ailleurs")).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    let vu = demarrage(&banc.regie);
    assert!(vu.atelier.is_none() && vu.atelier_perdu.is_some());
    // Un dossier sans atelier est refusé et reste tel quel ; le bon est repris avec ses étapes.
    fs::create_dir(banc.chemin("vide")).unwrap();
    let vide = banc.autoriser("vide");
    assert_eq!(code(banc.agir(json!({ "type": "retrouver_atelier", "lieu": vide }))), CodeErreur::Introuvable);
    assert_eq!(fs::read_dir(banc.chemin("vide")).unwrap().count(), 0);
    let lieu = banc.autoriser("ailleurs");
    let Reponse::RetrouverAtelier(retrouve) = banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu })) else { unreachable!() };
    assert_eq!(retrouve.fiche.listes[0].nom, "Vidéo courte");
    assert!(demarrage(&banc.regie).atelier_perdu.is_none());
}

#[test]
fn fichiers_abimes_copies_en_conflit_et_champs_inconnus() {
    let mut banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let copie = format!("{} 2.json", ids[0]);
    fs::copy(banc.fichier_fiche(&ids[0]), banc.chemin(&format!("Regie/Données de Régie/fiches/{copie}"))).unwrap();
    fs::copy(banc.fichier_fiche(&ids[0]), banc.chemin("Regie/Données de Régie/fiches/abc-pc-bureau.json")).unwrap();
    fs::write(banc.chemin("Regie/Données de Régie/fiches/abime.json"), "{").unwrap();
    let mut valeur: Value = serde_json::from_slice(&fs::read(banc.fichier_fiche(&ids[1])).unwrap()).unwrap();
    valeur["venu_du_futur"] = json!(1);
    fs::write(banc.fichier_fiche(&ids[1]), valeur.to_string()).unwrap();
    banc.relancer();
    let vu = demarrage(&banc.regie);
    assert_eq!(vu.conflits.len(), 2);
    assert_eq!(vu.illisibles, ["abime.json"]);
    assert!(banc.chemin(&format!("Regie/Données de Régie/fiches/{copie}")).exists() && banc.chemin("Regie/Données de Régie/fiches/abime.json").exists());
    assert_eq!(vu.atelier.unwrap().sources[0].videos, 2);
}

/// Ce que ces champs peuvent porter au plus, d'après ce qu'un écran a le droit de demander et ce qu'un disque sait nommer.
fn remplir(fiche: &mut Fiche, de_plus: [usize; 7]) {
    let long = |max: usize, rang: usize| "é".repeat(max + de_plus[rang]);
    fiche.titre = long(200, 0);
    fiche.dossier = "d".repeat(4_096 + de_plus[1]);
    let repere = regie_formats::Repere { octets: 1, bouts: long(200, 2) };
    fiche.pieces.insert(regie_formats::Role::Script, regie_formats::Piece { chemin: "c".repeat(4_096 + de_plus[3]), repere, choisi: true });
    let retour = regie_formats::Retour {
        id: nouvel_id(), instant_s: 1.0, texte: long(2_000, 4), point: None, etat: regie_formats::EtatRetour::Ouvert,
        reponse: Some(long(2_000, 5)), reponse_par: Default::default(), par: Default::default(), cree_le: maintenant(),
    };
    fiche.retours = vec![retour; 500 + de_plus[6]];
}

/// Une fiche venue de quelqu'un d'autre : ce que Régie n'aurait pas pu écrire se signale, et reste tel quel sur le disque.
#[test]
fn une_fiche_hors_des_limites_est_signalee_et_jamais_ecrasee() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ailleurs(&id, |f| remplir(f, [0; 7]));
    banc.relancer();
    assert_eq!((demarrage(&banc.regie).illisibles.len(), banc.videos().len()), (0, 1), "tout juste dans les limites");
    for rang in 0..7 {
        let mut de_plus = [0; 7];
        de_plus[rang] = 1;
        banc.ailleurs(&id, |f| remplir(f, de_plus));
        let avant = fs::read(banc.fichier_fiche(&id)).unwrap();
        // Ouverte pendant ce temps, l'appli ne l'écrase pas non plus.
        assert_eq!(code(banc.agir(json!({ "type": "renommer", "video": id, "titre": "Neuf" }))), CodeErreur::FichierIllisible, "{rang}");
        banc.relancer();
        assert_eq!((demarrage(&banc.regie).illisibles, banc.videos().len()), (vec![format!("{id}.json")], 0), "{rang}");
        assert_eq!(fs::read(banc.fichier_fiche(&id)).unwrap(), avant, "{rang}");
        banc.ailleurs(&id, |f| remplir(f, [0; 7]));
        banc.relancer();
    }
}

/// Réunis, les retours de deux ordinateurs dépassent ce que chacun a le droit d'écrire : la fiche ne se relirait plus.
#[test]
fn deux_ordinateurs_ne_remplissent_pas_une_fiche_au_dela_de_sa_limite() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "un").unwrap();
    let un = banc.fiche(&id).retours.remove(0);
    let serie = |nombre: usize| (0..nombre).map(|_| regie_formats::Retour { id: nouvel_id(), ..un.clone() }).collect::<Vec<_>>();
    banc.ailleurs(&id, |f| f.retours.extend(serie(498)));
    banc.relancer();
    banc.ailleurs(&id, |f| f.retours.extend(serie(1)));
    let refus = banc.retour(&id, "de trop").unwrap_err();
    assert!(refus.message.contains("500 retours"), "{refus}");
    banc.relancer();
    assert_eq!((demarrage(&banc.regie).illisibles.len(), banc.fiche(&id).retours.len()), (0, 500));
}

#[test]
fn un_atelier_plein_refuse_un_retour_de_plus_mais_laisse_en_supprimer() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "un").unwrap();
    banc.regie.etat().unwrap().atelier(&banc.regie.lieux.donnees).unwrap().fiches.octets = regie_formats::bornes::FICHES_OCTETS;
    let avant = fs::read(banc.fichier_fiche(&id)).unwrap();
    assert_eq!(code(banc.retour(&id, "deux")), CodeErreur::Plein);
    assert_eq!(fs::read(banc.fichier_fiche(&id)).unwrap(), avant);
    let retour = banc.fiche(&id).retours[0].id.clone();
    banc.ok(json!({ "type": "retirer_retour", "video": id, "retour": retour }));
    banc.retour(&id, "un").unwrap();
}

/// Réécrit `atelier.json` à la main, rouvre, et rend ce que l'appli en dit.
fn rouvrir_avec(banc: &mut Banc, changer: impl FnOnce(&mut Value)) -> Result<Reponse, Erreur> {
    let lieu = banc.chemin("Regie/Données de Régie/atelier.json");
    let mut valeur: Value = serde_json::from_slice(&fs::read(&lieu).unwrap()).unwrap();
    changer(&mut valeur);
    banc.regie.fermer();
    fs::write(&lieu, serde_json::to_string_pretty(&valeur).unwrap()).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    banc.agir(json!({ "type": "demarrage" }))
}

#[test]
fn un_atelier_en_poupees_russes_est_illisible_et_regie_reste_debout() {
    let mut banc = Banc::pret();
    banc.regie.fermer();
    fs::write(banc.chemin("Regie/Données de Régie/atelier.json"), super::fabrique::poupees_russes()).unwrap();
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    assert_eq!(code(banc.agir(json!({ "type": "demarrage" }))), CodeErreur::FichierIllisible);
}

#[test]
fn un_atelier_retouche_a_la_main_s_ouvre_mais_pas_un_atelier_demesure() {
    let mut banc = Banc::pret();
    rouvrir_avec(&mut banc, |a| a["listes"][0]["etapes"].as_array_mut().unwrap().truncate(1)).unwrap();
    rouvrir_avec(&mut banc, |a| a["sources"][0]["ignores"] = json!(vec!["x".repeat(4_096); 20])).unwrap();
    let sain = fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap();
    let long = "é".repeat(201);
    let trop = [
        ("/listes/0/nom", json!(long)), ("/listes/0/etapes/0/nom", json!(long)), ("/sources/0/nom", json!(long)), ("/cree_le", json!(long)),
        ("/sources/0/ignores", json!(["x".repeat(4_097)])), ("/sources/0/ignores", json!(vec!["x"; 20_001])),
    ];
    for (ou, valeur) in trop {
        assert_eq!(code(rouvrir_avec(&mut banc, |a| *a.pointer_mut(ou).unwrap() = valeur)), CodeErreur::FichierIllisible, "{ou}");
        fs::write(banc.chemin("Regie/Données de Régie/atelier.json"), &sain).unwrap();
    }
    for (ou, max) in [("/listes", 20), ("/listes/0/etapes", 12), ("/sources", 50)] {
        let repeter = |a: &mut Value| {
            let liste = a.pointer_mut(ou).unwrap().as_array_mut().unwrap();
            *liste = vec![liste[0].clone(); max + 1];
        };
        assert_eq!(code(rouvrir_avec(&mut banc, repeter)), CodeErreur::FichierIllisible, "{ou}");
        fs::write(banc.chemin("Regie/Données de Régie/atelier.json"), &sain).unwrap();
    }
    rouvrir_avec(&mut banc, |_| ()).unwrap();
}

/// Écrit quand même, `atelier.json` ne se relirait plus : tout l'atelier serait fermé pour une vidéo retirée.
#[test]
fn un_retrait_qui_ferait_deborder_atelier_json_est_refuse_avant_d_ecrire() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let max = regie_formats::bornes::ATELIER_OCTETS as usize;
    let remplir = |a: &mut Value| {
        let mut ignores = vec!["x".repeat(4_000); max / 4_020];
        a["sources"][0]["ignores"] = json!(ignores);
        // De quoi laisser moins de place que n'en demande « v0 ».
        let mut reste = max - serde_json::to_string_pretty(a).unwrap().len() - 5;
        for ignore in &mut ignores {
            let ajout = reste.min(90);
            ignore.push_str(&"x".repeat(ajout));
            reste -= ajout;
        }
        assert_eq!(reste, 0);
        a["sources"][0]["ignores"] = json!(ignores);
    };
    rouvrir_avec(&mut banc, remplir).unwrap();
    let avant = banc.photo("Regie");
    let refus = banc.agir(json!({ "type": "retirer_videos", "videos": [id] })).unwrap_err();
    assert_eq!(refus.code, CodeErreur::Plein, "{refus}");
    assert!(banc.photo("Regie") == avant, "quelque chose a été écrit");
    banc.relancer();
    assert_eq!(banc.videos().len(), 1);
}

#[test]
fn des_reglages_illisibles_sont_mis_de_cote() {
    let banc = Banc::nu();
    fs::write(banc.chemin("ordi/reglages.json"), "pas du json").unwrap();
    let regie = ouvrir(banc.dossier.path(), "ordi");
    assert!(demarrage(&regie).atelier.is_none());
    assert!(banc.chemin("ordi/reglages.illisible.json").exists());
}

/// Huit gigaoctets annoncés et vides : les lire en entier prendrait la mémoire de l'ordinateur.
fn geant(chemin: &std::path::Path) {
    fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    fs::File::create(chemin).unwrap().set_len(8 << 30).unwrap();
}

#[test]
fn des_fichiers_geants_ne_se_lisent_pas_en_entier() {
    let banc = Banc::nu();
    for nom in ["reglages.json", "mesures.json", "journal.jsonl"] {
        geant(&banc.chemin(&format!("ordi/{nom}")));
    }
    let regie = ouvrir(banc.dossier.path(), "ordi");
    assert!(demarrage(&regie).atelier.is_none());
    assert_eq!(fs::metadata(banc.chemin("ordi/reglages.illisible.json")).unwrap().len(), 8 << 30);
    assert!(fs::metadata(banc.chemin("ordi/journal.jsonl")).unwrap().len() < regie_formats::bornes::JOURNAL_OCTETS);
}

#[cfg(unix)]
#[test]
fn un_tube_a_la_place_du_journal_ou_des_reglages_ne_fige_rien() {
    use super::fabrique::{sans_figer, tube};
    let banc = Banc::nu();
    let journal = banc.chemin("ordi/journal.jsonl");
    // Ouvrir Régie a pu écrire une première ligne.
    fs::remove_file(&journal).ok();
    tube(&journal);
    sans_figer(&banc, json!({ "type": "demarrage" }), &journal).unwrap();
    let reglages = banc.chemin("autre/reglages.json");
    fs::create_dir_all(banc.chemin("autre")).unwrap();
    tube(&reglages);
    assert!(crate::reglages::lire(&banc.chemin("autre")).unwrap().1);
}

#[test]
fn une_version_plus_recente_est_en_lecture_seule() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ailleurs(&id, |f| f.version = 2);
    banc.relancer();
    for demande in [json!({ "type": "renommer", "video": id, "titre": "Autre" }), json!({ "type": "retirer_videos", "videos": [id] })] {
        assert_eq!(code(banc.agir(demande)), CodeErreur::FichierIllisible);
    }
    assert_eq!(banc.fiche(&id).titre, "Vidéo 0");
}

#[test]
fn le_journal_reste_borne_et_ne_dit_rien_de_prive() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "titre-secret" }));
    let journal = fs::read_to_string(banc.chemin("ordi/journal.jsonl")).unwrap();
    assert!(journal.contains("Renommer") && !journal.contains("secret") && !journal.contains("Regie/"));
    assert!(journal.lines().all(|l| serde_json::from_str::<Value>(l).is_ok()));
    let petit = crate::journal::Journal::new(&banc.chemin("petit")).borne_d_essai(600);
    let op = nouvel_id();
    for _ in 0..50 {
        petit.noter(crate::journal::Ligne { op: &op, evenement: "debut", action: Some("Videos"), detail: None });
    }
    let texte = fs::read_to_string(banc.chemin("petit/journal.jsonl")).unwrap();
    assert!(texte.len() <= 600 && texte.lines().all(|l| serde_json::from_str::<Value>(l).is_ok()));
}

#[test]
fn deux_mille_fiches_se_chargent_vite() {
    let banc = Banc::pret();
    banc.poser_fiches(2_000);
    let debut = std::time::Instant::now();
    let lues = crate::fiches::charger::<Fiche>(&banc.chemin("Regie/Données de Régie")).unwrap();
    // Le chiffre du contrat vaut pour la version optimisée ; la marge couvre la version d'essai.
    let borne = if cfg!(debug_assertions) { 1_500 } else { 300 };
    println!("2 000 fiches : {:?}", debut.elapsed());
    assert_eq!(lues.par_id.len(), 2_000);
    assert!(debut.elapsed().as_millis() < borne);
}
