//! Le son des plans, aux vecteurs que la page lit aussi.
use crate::montages::{appliquer, sons_des_plans};
use regie_formats::{ChangementMontage, Montage, Partie};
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
    sons: Vec<Partie>,
}

#[test]
fn les_plans_donnent_les_sons_des_vecteurs() {
    let vecteurs: Vecteurs = serde_json::from_str(include_str!("../../montages/vecteurs-sons.json")).unwrap();
    assert!(vecteurs.avant.verifier().is_ok() && vecteurs.cas.len() >= 17);
    for cas in vecteurs.cas {
        let apres = appliquer(&vecteurs.avant, true, &cas.changements).unwrap();
        assert_eq!(sons_des_plans(&apres), cas.sons, "{}", cas.nom);
    }
}
