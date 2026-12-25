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
fn un_atelier_existant_est_ouvert_tel_quel_et_un_dossier_plein_refuse() {
    let banc = Banc::nu();
    fs::create_dir(banc.chemin("plein")).unwrap();
    fs::write(banc.chemin("plein/film.mov"), "x").unwrap();
    assert_eq!(code(choisir(&banc, "plein")), CodeErreur::DemandeInvalide);
    assert_eq!(fs::read_dir(banc.chemin("plein")).unwrap().count(), 1);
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
    fs::copy(banc.fichier_fiche(&ids[0]), banc.chemin(&format!("Regie/fiches/{copie}"))).unwrap();
    fs::copy(banc.fichier_fiche(&ids[0]), banc.chemin("Regie/fiches/abc-pc-bureau.json")).unwrap();
    fs::write(banc.chemin("Regie/fiches/abime.json"), "{").unwrap();
    let mut valeur: Value = serde_json::from_slice(&fs::read(banc.fichier_fiche(&ids[1])).unwrap()).unwrap();
    valeur["venu_du_futur"] = json!(1);
    fs::write(banc.fichier_fiche(&ids[1]), valeur.to_string()).unwrap();
    banc.relancer();
    let vu = demarrage(&banc.regie);
    assert_eq!(vu.conflits.len(), 2);
    assert_eq!(vu.illisibles, ["abime.json"]);
    assert!(banc.chemin(&format!("Regie/fiches/{copie}")).exists() && banc.chemin("Regie/fiches/abime.json").exists());
    assert_eq!(vu.atelier.unwrap().sources[0].videos, 2);
}

#[test]
fn des_reglages_illisibles_sont_mis_de_cote() {
    let banc = Banc::nu();
    fs::write(banc.chemin("ordi/reglages.json"), "pas du json").unwrap();
    let regie = ouvrir(banc.dossier.path(), "ordi");
    assert!(demarrage(&regie).atelier.is_none());
    assert!(banc.chemin("ordi/reglages.illisible.json").exists());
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
    let lues = crate::fiches::charger(&banc.chemin("Regie")).unwrap();
    // Le chiffre du contrat vaut pour la version optimisée ; la marge couvre la version d'essai.
    let borne = if cfg!(debug_assertions) { 1_500 } else { 300 };
    println!("2 000 fiches : {:?}", debut.elapsed());
    assert_eq!(lues.par_id.len(), 2_000);
    assert!(debut.elapsed().as_millis() < borne);
}
