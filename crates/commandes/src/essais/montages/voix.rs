//! Les passages parlés : la règle aux vecteurs, puis quels sons on écoute.
use crate::montages::{parlantes, passages, Parle};
use regie_formats::{Montage, Partie};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Vecteurs {
    cas: Vec<Cas>,
}

#[derive(Deserialize)]
struct Cas {
    nom: String,
    /// Où le WAV, à sa vitesse, est à -12 dB ; le reste est muet.
    parle: Vec<(f64, f64)>,
    volume: f64,
    vitesse: f64,
    #[serde(default)]
    depart_s: f64,
    passages: Vec<(f64, f64)>,
}

#[test]
fn les_niveaux_donnent_les_passages_des_vecteurs() {
    let vecteurs: Vecteurs = serde_json::from_str(include_str!("../../montages/vecteurs-voix.json")).unwrap();
    assert!(vecteurs.cas.len() >= 6);
    for cas in vecteurs.cas {
        let mut niveaux = vec![255_u8; 1_000];
        for (de, a) in &cas.parle {
            niveaux[(de * 100.0).round() as usize..(a * 100.0).round() as usize].fill(24);
        }
        let partie: Partie = serde_json::from_value(json!({ "id": "a", "morceau": "v", "debut_s": 0.0, "depart_s": cas.depart_s, "duree_s": null, "vitesse": cas.vitesse, "garder_hauteur": true, "volume": cas.volume, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0 })).unwrap();
        let rendu = passages(&[Parle { partie: &partie, niveaux: &niveaux, duree_s: 12.0 }], 10.0);
        assert_eq!(rendu, cas.passages, "{}", cas.nom);
    }
}

#[test]
fn on_n_ecoute_ni_une_piste_coupee_ni_un_plan_qui_ne_compte_pas() {
    let vecteurs: serde_json::Value = serde_json::from_str(include_str!("../../montages/vecteurs-sons.json")).unwrap();
    let mut montage: Montage = serde_json::from_value(vecteurs["avant"].clone()).unwrap();
    let son = |id: &str| json!({ "id": id, "morceau": "film", "debut_s": 0.0, "depart_s": 0.0, "duree_s": 1.0, "vitesse": 1.0, "garder_hauteur": true, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0 });
    montage.pistes = serde_json::from_value(json!([{ "id": "v", "sorte": "voix", "coupee": false, "parties": [son("dite")] }, { "id": "m", "sorte": "musique", "coupee": false, "parties": [son("air")] }])).unwrap();
    let ecoutes = |montage: &Montage| parlantes(montage).iter().map(|p| p.id.as_str().to_owned()).collect::<Vec<_>>();
    assert_eq!(ecoutes(&montage), ["dite", "plan-a"]);
    montage.plans[0].compte_comme_voix = false;
    montage.pistes[0].coupee = true;
    assert!(ecoutes(&montage).is_empty());
}
