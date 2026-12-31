//! Ce qui bouge quand un plan change. Les mêmes vecteurs que la page.
use super::plan;
use crate::montages::{appliquer, recouper};
use regie_formats::{ChangementMontage, CodeErreur, Id, Montage, Mouvement, Volume};
use serde::Deserialize;
use serde_json::{from_value, json, Value};
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Vecteurs {
    avant: Montage,
    cas: Vec<Cas>,
}

#[derive(Deserialize)]
struct Cas {
    nom: String,
    aimant: bool,
    changements: Value,
    #[serde(default)]
    refuse: bool,
    duree_s: Option<f64>,
    #[serde(default)]
    plans: Vec<Attendu>,
    #[serde(default)]
    sons: BTreeMap<String, f64>,
    #[serde(default)]
    durees: BTreeMap<String, f64>,
    pistes: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default)]
    dessus: Vec<Pose>,
    #[serde(default)]
    phrases: BTreeMap<String, Vec<String>>,
    #[serde(default = "hauteur")]
    hauteur: f64,
}

fn hauteur() -> f64 {
    0.18
}

#[derive(Deserialize)]
struct Pose {
    id: String,
    debut_s: f64,
    duree_s: f64,
}

#[derive(Deserialize)]
struct Attendu {
    id: String,
    place_s: f64,
    debut_s: f64,
    duree_s: f64,
    mouvement: Option<Mouvement>,
    #[serde(default)]
    transition_s: f64,
}

fn vecteurs() -> Vecteurs {
    serde_json::from_str(include_str!("../../montages/vecteurs-changer.json")).unwrap()
}

fn changements(valeur: Value) -> Vec<ChangementMontage> {
    from_value(valeur).unwrap()
}

/// Au dix-millionième de seconde : une image en dure au moins seize millièmes.
fn pareil(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-7
}

fn places(montage: &Montage) -> Vec<f64> {
    let mut place = 0;
    montage.plans.iter().map(|p| {
        let ici = montage.format.instant_de(place);
        place += montage.format.image_de(p.duree_s);
        ici
    }).collect()
}

#[test]
fn chaque_geste_deplace_ce_que_disent_les_vecteurs() {
    let vecteurs = vecteurs();
    assert!(vecteurs.avant.verifier().is_ok() && vecteurs.cas.len() >= 77);
    for cas in vecteurs.cas {
        let rendu = appliquer(&vecteurs.avant, cas.aimant, &changements(cas.changements));
        assert_eq!(rendu.is_err(), cas.refuse, "{}", cas.nom);
        let Ok(apres) = rendu else { continue };
        assert_eq!(apres.plans.len(), cas.plans.len(), "{}", cas.nom);
        for ((plan, place), voulu) in apres.plans.iter().zip(places(&apres)).zip(&cas.plans) {
            let zoom = match (plan.mouvement, voulu.mouvement) {
                (Some(a), Some(b)) => pareil(a.de, b.de) && pareil(a.a, b.a),
                (a, b) => a == b,
            };
            let temps = pareil(place, voulu.place_s) && pareil(plan.debut_s, voulu.debut_s) && pareil(plan.duree_s, voulu.duree_s);
            assert!(plan.id.as_str() == voulu.id && temps && zoom && pareil(plan.transition.map_or(0.0, |t| t.duree_s), voulu.transition_s), "{} : {plan:?} à {place}", cas.nom);
        }
        let sons: BTreeMap<_, _> = apres.sons().map(|s| (s.id.as_str().to_owned(), s.debut_s)).collect();
        assert!(sons.len() == cas.sons.len() && sons.iter().zip(&cas.sons).all(|(a, b)| a.0 == b.0 && pareil(*a.1, *b.1)), "{} : {sons:?}", cas.nom);
        let durees = cas.durees.iter().all(|(id, voulue)| apres.sons().any(|s| s.id.as_str() == id && s.duree_s.is_some_and(|duree| pareil(duree, *voulue))));
        let pistes: BTreeMap<_, Vec<_>> = apres.pistes.iter().map(|p| (p.id.to_string(), p.parties.iter().map(|s| s.id.to_string()).collect())).collect();
        assert!(durees && cas.pistes.is_none_or(|voulues| pistes == voulues), "{} : {:?}", cas.nom, apres.pistes);
        let dessus = apres.dessus.iter().zip(&cas.dessus).all(|(a, b)| a.id.as_str() == b.id && pareil(a.debut_s, b.debut_s) && pareil(a.duree_s, b.duree_s));
        assert!(apres.dessus.len() == cas.dessus.len() && dessus, "{} : {:?}", cas.nom, apres.dessus);
        let phrases: BTreeMap<_, Vec<_>> = apres.sous_titres.medias.iter().map(|m| (m.media.to_string(), m.phrases.iter().map(|p| p.id.to_string()).collect())).collect();
        assert_eq!((phrases, apres.sous_titres.hauteur), (cas.phrases, cas.hauteur), "{}", cas.nom);
        assert!(cas.duree_s.is_none_or(|duree_s| pareil(apres.duree_s(), duree_s)), "{} : dure {}", cas.nom, apres.duree_s());
    }
}

#[derive(Deserialize)]
struct Recoupe {
    nom: String,
    volume: Volume,
    de_s: f64,
    a_s: Option<f64>,
    attendu: Volume,
}

#[test]
fn chaque_moitie_garde_le_volume_qu_on_y_entendait() {
    #[derive(Deserialize)]
    struct Tous {
        cas: Vec<Recoupe>,
    }
    let tous: Tous = serde_json::from_str(include_str!("../../montages/vecteurs-recouper.json")).unwrap();
    assert!(tous.cas.len() >= 9);
    for cas in tous.cas {
        assert_eq!(recouper(&cas.volume, cas.de_s, cas.a_s.unwrap_or(f64::INFINITY)), cas.attendu, "{}", cas.nom);
    }
}

#[test]
fn les_durees_se_calent_sur_les_images_et_changer_de_cadence_recale_tout() {
    let avant = vecteurs().avant;
    let poser = |duree: f64| changements(json!([{ "quoi": "poser_plan", "plan": plan("d", 1.234, duree), "rang": null }]));
    let cale = appliquer(&avant, true, &poser(0.34)).unwrap();
    // Le départ dans le fichier, lui, ne bouge pas : une coupe déjà faite se verrait.
    assert_eq!((cale.plans[3].debut_s, cale.plans[3].duree_s), (1.234, 10.0 / 30.0));
    let format = json!([{ "quoi": "format", "format": { "proportions": "1:1", "images_par_s": 24, "fond": "blanc" } }]);
    let a_24 = appliquer(&cale, true, &changements(format)).unwrap();
    assert!(a_24.plans.iter().all(|p| pareil(p.duree_s * 24.0, (p.duree_s * 24.0).round())));
    assert!(a_24.sons().all(|s| pareil(s.debut_s * 24.0, (s.debut_s * 24.0).round())));
    assert_eq!(a_24.duree_s(), places(&a_24)[3] + a_24.plans[3].duree_s);
}

#[test]
fn un_plan_se_coupe_a_trois_images_de_ses_bords_au_plus_pres() {
    let avant = vecteurs().avant;
    let couper = |a_s: f64| appliquer(&avant, true, &changements(json!([{ "quoi": "couper_plan", "id": "plan-b", "a_s": a_s, "neuf": "neuf" }])));
    for (a_s, passe) in [(4.0 + 3.0 / 30.0, true), (4.0 + 2.0 / 30.0, false), (10.0 - 3.0 / 30.0, true), (10.0 - 2.0 / 30.0, false), (2.0, false), (12.0, false)] {
        assert_eq!(couper(a_s).err().map(|e| e.message), (!passe).then(|| "Un plan ne se coupe pas si près de son bord.".to_owned()), "à {a_s} s");
    }
    let deux_fois = appliquer(&avant, true, &changements(json!([{ "quoi": "couper_plan", "id": "plan-b", "a_s": 7.0, "neuf": "plan-a" }])));
    assert_eq!(deux_fois.unwrap_err().code, CodeErreur::DemandeInvalide);
}

/// Le contrôle porte sur le plan qu'on pose : un fichier remplacé depuis par un plus court ne bloque pas les autres gestes.
#[test]
fn un_plan_pose_ne_depasse_pas_la_fin_de_son_fichier() {
    let mut avant = vecteurs().avant;
    let poser = |debut: f64, duree: f64| changements(json!([{ "quoi": "poser_plan", "plan": plan("d", debut, duree), "rang": null }]));
    assert!(appliquer(&avant, true, &poser(56.0, 4.0)).is_ok() && appliquer(&avant, true, &poser(56.0, 4.0 + 1.0 / 30.0)).is_ok());
    assert_eq!(appliquer(&avant, true, &poser(56.0, 4.0 + 2.0 / 30.0)).unwrap_err().code, CodeErreur::DemandeInvalide);
    avant.medias[0].mesures.duree_s = 5.0;
    assert!(appliquer(&avant, true, &changements(json!([{ "quoi": "plans_muets", "muets": true }]))).is_ok());
    assert!(appliquer(&avant, true, &changements(json!([{ "quoi": "retirer_plan", "id": "plan-c" }]))).is_ok());
}

#[test]
fn les_pistes_se_rangent_et_ce_qui_ne_sert_plus_s_en_va() {
    let avant = vecteurs().avant;
    let voix = Id::try_from("pv".to_owned()).unwrap();
    let ordre = |m: &Montage| m.pistes.iter().map(|p| p.id.to_string()).collect::<Vec<_>>();
    // Une seconde piste Voix va après la première, avant la musique.
    let mut son = serde_json::to_value(&avant.pistes[0].parties[0]).unwrap();
    son["id"] = json!("v2");
    let deux = appliquer(&avant, true, &changements(json!([{ "quoi": "poser_piste", "id": "pv2", "sorte": "voix", "coupee": false }, { "quoi": "poser_son", "piste": "pv2", "son": son }]))).unwrap();
    assert_eq!((ordre(&avant), ordre(&deux)), (vec!["pv".into(), "pm".into(), "pb".into()], vec!["pv".into(), "pv2".into(), "pm".into(), "pb".into()]));
    let sans_voix = appliquer(&avant, true, &changements(json!([{ "quoi": "retirer_son", "id": "v" }, { "quoi": "retirer_plan", "id": "plan-a" }]))).unwrap();
    assert!(sans_voix.pistes.iter().all(|p| p.id != voix));
    // Le son de la bibliothèque part, la photo que l'utilisateur a apportée reste.
    assert_eq!(sans_voix.medias.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["film", "photo", "air", "pas"]);
}
