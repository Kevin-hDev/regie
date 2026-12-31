//! Ce que l'éditeur vidéo ouvre à une IA, et ce qu'il garde à l'utilisateur.
use super::*;
use regie_formats::DroitIa;

#[test]
fn le_micro_n_est_qu_a_l_utilisateur() {
    let porte = Porte::ouverte(Banc::pret());
    for demande in [
        json!({ "type": "commencer_prise", "video": "v0" }),
        json!({ "type": "finir_prise", "prise": "p", "video": "v0", "a_s": 0.0, "remplace": null }),
        json!({ "type": "abandonner_prise", "prise": "p" }),
    ] {
        let phrase = porte.une(demande).unwrap_err();
        assert!(phrase.contains("le micro de l'utilisateur"), "{phrase}");
    }
}

#[test]
fn dupliquer_une_video_et_toucher_aux_polices_suivent_leurs_cases() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    banc.poser("choix/jardin.ttf", b"OTTO et la suite", 1);
    let lieu = banc.chemin("choix/jardin.ttf");
    let porte = Porte::ouverte(banc);
    let essais = [
        (DroitIa::Videos, json!({ "type": "dupliquer_video", "video": video })),
        (DroitIa::Dossiers, json!({ "type": "ajouter_police", "lieu": lieu })),
        (DroitIa::Retirer, json!({ "type": "retirer_police", "cle": "perso-jardin" })),
    ];
    for (droit, demande) in &essais {
        porte.refuser(&[*droit]);
        assert!(porte.une(demande.clone()).unwrap_err().contains("ne laisse pas son IA"), "{droit:?}");
        porte.une(json!({ "type": "lire_polices" })).unwrap();
    }
    porte.refuser(&[]);
    for (droit, demande) in essais {
        porte.une(demande).unwrap_or_else(|phrase| panic!("{droit:?} : {phrase}"));
    }
}

/// Le compilateur refuse une action sans règle tant que la liste de `droits.rs` n'a pas de branche attrape-tout.
#[test]
fn aucune_action_ne_passe_sans_sa_regle() {
    let droits = include_str!("../../porte_ia/droits.rs");
    assert!(droits.contains("match action {") && !droits.contains("_ =>"));
}
