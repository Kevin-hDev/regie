//! Ce qui est entendu, en lignes de sous-titres : où ça se coupe, sans perdre un mot ni quitter son temps.
use super::*;
use crate::paroles::raccourcir;
use regie_formats::{MotDit, Phrase};

fn phrase(mots: &[(&str, f64, f64)]) -> Phrase {
    let mots: Vec<MotDit> = mots.iter().map(|(texte, debut_s, fin_s)| MotDit { debut_s: *debut_s, fin_s: *fin_s, texte: (*texte).into() }).collect();
    Phrase { id: Id::try_from("p".to_owned()).unwrap(), debut_s: mots[0].debut_s, fin_s: mots[mots.len() - 1].fin_s, mots, corrigee: false }
}

/// Chaque mot dure un quart de seconde, sans pause.
fn d_un_trait(texte: &str) -> Phrase {
    let mots: Vec<(&str, f64, f64)> = texte.split(' ').enumerate().map(|(rang, mot)| (mot, rang as f64 * 0.25, (rang + 1) as f64 * 0.25)).collect();
    phrase(&mots)
}

/// Chaque ligne tient dans un montage, et tous les mots y sont, dans l'ordre.
fn lignes(phrase: Phrase) -> Vec<Phrase> {
    let entiere = phrase.clone();
    let lignes = raccourcir(vec![phrase]);
    let dit = |phrases: &[Phrase]| phrases.iter().flat_map(|p| &p.mots).map(|m| m.texte.as_str()).collect::<String>();
    assert_eq!(dit(&lignes), dit(std::slice::from_ref(&entiere)));
    let instants: Vec<f64> = lignes.iter().flat_map(|p| [p.debut_s, p.fin_s]).collect();
    assert!(instants.is_sorted() && instants[0] >= entiere.debut_s && instants[instants.len() - 1] <= entiere.fin_s, "{instants:?}");
    assert!(lignes.iter().all(|p| p.texte().chars().count() <= 32), "{:?}", textes(&lignes));
    let poser = json!({ "quoi": "poser_phrases", "media": "prise", "phrases": lignes });
    action(json!({ "type": "changer_montage", "video": "tomates", "revision": 1, "geste": "sous_titres", "aimant": false, "changements": [poser] })).verifier().unwrap();
    lignes
}

fn textes(phrases: &[Phrase]) -> Vec<String> {
    phrases.iter().map(Phrase::texte).collect()
}

fn coupees(texte: &str) -> Vec<String> {
    textes(&lignes(d_un_trait(texte)))
}

#[test]
fn une_ligne_va_jusqu_au_dernier_espace_qui_tient() {
    assert_eq!(coupees("On plante des radis"), ["On plante des radis"]);
    // Trente-deux caractères tiennent, trente-trois non.
    assert_eq!(coupees("On plante les radis au potager ce"), ["On plante les radis au potager", "ce"]);
    assert_eq!(coupees("On plante les radis au potager à"), ["On plante les radis au potager à"]);
}

#[test]
fn une_ponctuation_coupe_avant_l_espace_et_une_fin_de_phrase_toujours() {
    assert_eq!(coupees("Quand il pleut assez, les semis poussent tout seuls"), ["Quand il pleut assez,", "les semis poussent tout seuls"]);
    // Trop tôt, une virgule laisserait un bout de ligne tout seul.
    assert_eq!(coupees("Bon, les semis poussent tout seuls quand il pleut"), ["Bon, les semis poussent tout", "seuls quand il pleut"]);
    assert_eq!(coupees("Il pleut. On rentre"), ["Il pleut.", "On rentre"]);
    // Écrit à part, le signe reste avec le mot qu'il suit.
    assert_eq!(coupees("Il pleut ! On rentre"), ["Il pleut !", "On rentre"]);
    assert_eq!(coupees("On plante les radis au potager oui !"), ["On plante les radis au potager", "oui !"]);
}

#[test]
fn un_silence_coupe_a_partir_de_quatre_dixiemes() {
    let a = |reprise_s: f64| textes(&lignes(phrase(&[("On", 0.0, 0.5), ("arrose", 0.5, 1.0), ("demain", reprise_s, reprise_s + 0.5)])));
    assert_eq!(a(1.39), ["On arrose demain"]);
    assert_eq!(a(1.41), ["On arrose", "demain"]);
}

#[test]
fn chaque_ligne_a_les_instants_de_ses_mots() {
    let vues = lignes(phrase(&[("Il", 1.0, 1.2), ("pleut.", 1.2, 2.0), ("On", 2.1, 2.3), ("rentre", 2.3, 3.0)]));
    assert_eq!(vues.iter().map(|p| (p.debut_s, p.fin_s)).collect::<Vec<_>>(), [(1.0, 2.0), (2.1, 3.0)]);
    assert!(vues[0].id != vues[1].id && vues.iter().all(|p| !p.corrigee));
}

#[test]
fn un_mot_geant_et_une_phrase_de_mille_caracteres_se_decoupent() {
    assert_eq!(coupees(&"a".repeat(70)).iter().map(|t| t.len()).collect::<Vec<_>>(), [32, 32, 6]);
    let longue = coupees(vec!["radis"; 166].join(" ").as_str());
    assert!(longue.len() >= 31 && longue.iter().all(|t| t.len() >= 5));
    // Des centaines de signes à la suite tiennent aussi dans leurs lignes.
    assert_eq!(coupees(&format!("Radis{}", " .".repeat(400))).len(), 26);
}

#[test]
fn sans_instant_de_mot_le_temps_de_la_phrase_se_partage() {
    let mut muette = phrase(&[("On", 1.0, 1.0), ("arrose.", 1.0, 1.0), ("Demain", 1.0, 1.0)]);
    muette.fin_s = 4.0;
    let vues = lignes(muette);
    assert_eq!(textes(&vues), ["On arrose.", "Demain"]);
    assert!(vues[0].debut_s == 1.0 && vues[0].fin_s == vues[1].debut_s && vues[1].fin_s == 4.0);
    // Une phrase qui ne dure rien ne se voit pas : elle s'en va, avec ses mots.
    assert!(raccourcir(vec![phrase(&[("On", 1.0, 1.0)])]).is_empty());
}
