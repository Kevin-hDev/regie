//! Récrire une phrase : les mots gardés gardent leur instant, les neufs se partagent le temps, et tout s'annule.
use super::*;
use crate::essais::historique::{actions, basculer};
use regie_formats::{CodeErreur, Evenement};

const CHANGEE: &str = "Cette phrase a changé entre-temps. Relis-la, puis recommence.";

fn mots(scene: &Scene, rang: usize) -> Vec<(String, f64, f64)> {
    scene.ecoute().phrases[rang].mots.iter().map(|m| (m.texte.clone(), m.debut_s, m.fin_s)).collect()
}

fn dits(attendus: &[(&str, f64, f64)]) -> Vec<(String, f64, f64)> {
    attendus.iter().map(|(t, de, a)| ((*t).to_owned(), *de, *a)).collect()
}

/// La phrase : « On » 1,0 à 1,2 ; « plante » à 1,5 ; « des » à 1,6 ; « radis. » à 1,9.
#[test]
fn seuls_les_mots_changes_prennent_un_nouvel_instant() {
    for (texte, attendus) in [
        // Changé : il prend le temps de l'ancien.
        ("On mange des radis.", &[("On", 1.0, 1.2), ("mange", 1.2, 1.5), ("des", 1.5, 1.6), ("radis.", 1.6, 1.9)][..]),
        // Un mot pour deux, au prorata des longueurs.
        ("On sèmera ici des radis.", &[("On", 1.0, 1.2), ("sèmera", 1.2, 1.4), ("ici", 1.4, 1.5), ("des", 1.5, 1.6), ("radis.", 1.6, 1.9)]),
        // Retiré.
        ("On plante radis.", &[("On", 1.0, 1.2), ("plante", 1.2, 1.5), ("radis.", 1.6, 1.9)]),
        // Ajouté entre deux mots qui se touchent : aucun temps à prendre, mais sa place dans l'ordre.
        ("On plante vite des radis.", &[("On", 1.0, 1.2), ("plante", 1.2, 1.5), ("vite", 1.5, 1.5), ("des", 1.5, 1.6), ("radis.", 1.6, 1.9)]),
        // Tout récrit, sur toute la phrase.
        ("Rien ne va", &[("Rien", 1.0, 1.45), ("ne", 1.45, 1.675), ("va", 1.675, 1.9)]),
        // Les espaces en trop ne font pas de mots.
        ("  On \n plante\tdes  choux. ", &[("On", 1.0, 1.2), ("plante", 1.2, 1.5), ("des", 1.5, 1.6), ("choux.", 1.6, 1.9)]),
    ] {
        let scene = Scene::prete().ecoutee();
        assert!(scene.corriger(1, texte).unwrap().action.is_some());
        assert_eq!(mots(&scene, 1), dits(attendus), "{texte}");
        let phrase = scene.ecoute().phrases.remove(1);
        assert!((phrase.debut_s, phrase.fin_s, phrase.corrigee) == (1.0, 1.9, true));
    }
}

#[test]
fn annulee_puis_retablie_au_mot_pres() {
    let scene = Scene::prete().ecoutee();
    let (avant, recu) = (scene.ecoute(), scene.banc.ecouter());
    scene.corriger(0, "Bonsoir à toutes.").unwrap();
    assert!(recu.try_iter().any(|e| matches!(e, Evenement::Videos { videos: Some(v) } if v == [scene.id.clone()])));
    let apres = scene.ecoute();
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.ecoute(), avant);
    basculer(&scene.banc, "retablir");
    assert_eq!(scene.ecoute(), apres);
    // L'historique garde la phrase, pas le fichier.
    let entree = fs::read_dir(scene.banc.chemin(&format!("Regie/Données de Régie/historique/{}", scene.id))).unwrap().map(|e| fs::read_to_string(e.unwrap().path()).unwrap()).find(|t| t.contains("Phrase corrigée")).unwrap();
    assert!(!entree.contains("radis"), "{entree}");
}

#[test]
fn videe_elle_s_en_va_et_revient_a_sa_place() {
    let scene = Scene::prete().ecoutee();
    let avant = scene.ecoute();
    scene.corriger(0, "  ").unwrap();
    assert_eq!(scene.textes(), ["On plante des radis."]);
    assert_eq!(actions(&scene.banc, Some(&scene.id))[0].quoi, "Phrase retirée");
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.ecoute(), avant);
    basculer(&scene.banc, "retablir");
    assert_eq!(scene.textes(), ["On plante des radis."]);
    // La dernière aussi : il reste une écoute, sans phrase.
    scene.corriger(0, "").unwrap();
    assert!(scene.textes().is_empty() && scene.vues().ecoute.is_some());
    (0..2).for_each(|_| drop(basculer(&scene.banc, "annuler")));
    assert_eq!(scene.ecoute(), avant);
}

/// Deux phrases au même instant : l'ordre d'avant revient quand même.
#[test]
fn deux_phrases_du_meme_instant_gardent_leur_ordre() {
    let scene = Scene::prete();
    scene.entendra(resultat("fr", &[(500, 1000, &[(b" Un.", 500, 1000)]), (500, 1000, &[(b" Deux.", 500, 1000)]), (500, 1000, &[(b" Trois.", 500, 1000)])]));
    scene.reecouter();
    scene.corriger(1, "").unwrap();
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.textes(), ["Un.", "Deux.", "Trois."]);
}

#[test]
fn le_meme_texte_ne_s_inscrit_pas() {
    let scene = Scene::prete().ecoutee();
    let (avant, historique) = (scene.gardees(), scene.banc.historique());
    for pareil in ["Bonjour à tous.", " Bonjour  à tous. "] {
        assert_eq!(scene.corriger(0, pareil).unwrap().action, None);
    }
    assert_eq!((scene.gardees(), scene.banc.historique()), (avant, historique));
}

#[test]
fn une_phrase_changee_ou_partie_entre_temps_ne_se_recrit_pas() {
    let scene = Scene::prete().ecoutee();
    let phrase = scene.ecoute().phrases.remove(0);
    scene.corriger(0, "Bonsoir à tous.").unwrap();
    let avant = scene.gardees();
    assert_eq!(refuse(scene.recrire(&phrase.id, "Bonjour à tous.", "Salut."), CHANGEE), CodeErreur::ChangeAilleurs);
    let inconnue = Id::try_from("inconnue".to_owned()).unwrap();
    assert_eq!(refuse(scene.recrire(&inconnue, "Bonsoir à tous.", "Salut."), CHANGEE), CodeErreur::ChangeAilleurs);
    assert_eq!(scene.gardees(), avant);
    // Réécoutée, la phrase d'avant n'existe plus.
    scene.reecouter();
    assert_eq!(refuse(scene.recrire(&phrase.id, "Bonjour à tous.", "Salut."), CHANGEE), CodeErreur::ChangeAilleurs);
    let jamais = Scene::prete();
    assert_eq!(refuse(jamais.recrire(&phrase.id, "Bonjour à tous.", "Salut."), CHANGEE), CodeErreur::ChangeAilleurs);
}

/// La phrase corrigée ailleurs depuis : l'annuler effacerait ce que l'autre a écrit. Une autre phrase changée n'empêche rien.
#[test]
fn une_correction_ne_s_annule_que_sur_la_phrase_qu_elle_a_laissee() {
    let ailleurs = |scene: &Scene, rang: usize| {
        let mut paroles = scene.gardees();
        paroles.phrases[rang].mots[0].texte = "Ailleurs".into();
        paroles.revision += 1;
        fs::write(scene.fichier(), serde_json::to_vec(&paroles).unwrap()).unwrap();
    };
    let scene = Scene::prete().ecoutee();
    scene.corriger(0, "Bonsoir à tous.").unwrap();
    ailleurs(&scene, 1);
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.textes(), ["Bonjour à tous.", "Ailleurs plante des radis."]);
    basculer(&scene.banc, "retablir");
    ailleurs(&scene, 0);
    assert_eq!(code(scene.banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(scene.textes()[0], "Ailleurs à tous.");
}

#[test]
fn trop_long_ou_d_une_video_absente_c_est_refuse() {
    let scene = Scene::prete().ecoutee();
    let avant = scene.gardees();
    assert_eq!(code(scene.corriger(0, &"a ".repeat(501)).map(Reponse::CorrigerPhrase)), CodeErreur::DemandeInvalide);
    // Mille caractères justes passent, et se relisent.
    scene.corriger(0, &"a".repeat(1000)).unwrap();
    assert_eq!(scene.textes()[0].len(), 1000);
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.gardees().phrases, avant.phrases);
    scene.banc.ok(json!({ "type": "retirer_videos", "videos": [scene.id] }));
    assert_eq!(code(scene.recrire(&avant.phrases[0].id, "Bonjour à tous.", "Salut.").map(Reponse::CorrigerPhrase)), CodeErreur::Introuvable);
}
