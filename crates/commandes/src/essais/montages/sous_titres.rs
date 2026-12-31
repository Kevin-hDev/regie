//! Les sous-titres qu'on voit, et leur style de départ, aux valeurs que la page lit aussi.
use crate::montages::{appliquer, phrases_vues, PhraseVue};
use regie_formats::{ChangementMontage, Id, Montage, MotDit, SousTitres};
use serde::Deserialize;

#[derive(Deserialize)]
struct Vecteurs {
    avant: Montage,
    cas: Vec<Cas>,
}

#[derive(Deserialize)]
struct Cas {
    nom: String,
    changements: Vec<ChangementMontage>,
    attendu: Vec<Attendue>,
}

#[derive(Deserialize)]
struct Attendue {
    media: Id,
    id: Id,
    debut_s: f64,
    fin_s: f64,
    mots: Vec<MotDit>,
}

fn pareille(vue: &PhraseVue, voulue: &Attendue) -> bool {
    let pareil = |a: f64, b: f64| (a - b).abs() < 1e-7;
    let mots = vue.mots.len() == voulue.mots.len() && vue.mots.iter().zip(&voulue.mots).all(|(a, b)| a.texte == b.texte && pareil(a.debut_s, b.debut_s) && pareil(a.fin_s, b.fin_s));
    vue.media == voulue.media && vue.id == voulue.id && pareil(vue.debut_s, voulue.debut_s) && pareil(vue.fin_s, voulue.fin_s) && mots
}

#[test]
fn chaque_phrase_se_montre_quand_on_l_entend() {
    let vecteurs: Vecteurs = serde_json::from_str(include_str!("../../montages/vecteurs-sous-titres.json")).unwrap();
    assert!(vecteurs.avant.verifier().is_ok() && vecteurs.cas.len() >= 10);
    for cas in vecteurs.cas {
        let vues = phrases_vues(&appliquer(&vecteurs.avant, true, &cas.changements).unwrap());
        assert!(vues.len() == cas.attendu.len() && vues.iter().zip(&cas.attendu).all(|(a, b)| pareille(a, b)), "{} : {vues:#?}", cas.nom);
    }
}

/// La page l'écrit de son côté, dans `ecrans/montage/neutre.ts`.
#[test]
fn le_style_de_depart_est_celui_de_la_page() {
    let page: SousTitres = serde_json::from_str(include_str!("../../montages/vecteurs-sous-titres-neutres.json")).unwrap();
    assert_eq!(SousTitres::default(), page);
}
