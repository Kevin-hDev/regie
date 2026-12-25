#![allow(clippy::unwrap_used)]
use regie_formats::*;
use serde_json::{from_value, json};
use std::collections::BTreeSet;
use ts_rs::{Config, TS};

fn noms(declaration: &str) -> BTreeSet<String> {
    declaration.split("\"type\": \"").skip(1).filter_map(|suite| suite.split('"').next()).map(String::from).collect()
}

#[test]
fn chaque_action_a_sa_reponse() {
    let config = Config::new();
    let (actions, reponses) = (noms(&Action::decl(&config)), noms(&Reponse::decl(&config)));
    assert!(actions.len() > 25, "la lecture des noms a changé : {actions:?}");
    assert_eq!(actions, reponses);
}

/// ts-rs ne traduit que des types : les limites dont les écrans se servent s'écrivent ici.
#[test]
fn les_ecrans_recoivent_les_memes_limites() {
    let entieres = [
        ("ETAPES_MIN", bornes::ETAPES_MIN),
        ("ETAPES_MAX", bornes::ETAPES_MAX),
        ("ETIQUETTES_MAX", bornes::ETIQUETTES_MAX),
        ("ETIQUETTE_CARACTERES", bornes::ETIQUETTE_CARACTERES),
        ("LEGENDE_CARACTERES", bornes::LEGENDE_CARACTERES),
        ("LIEN_CARACTERES", bornes::LIEN_CARACTERES),
        ("LISTES_MAX", bornes::LISTES_MAX),
        ("NOM_CARACTERES", bornes::NOM_CARACTERES),
        ("ONDE_BARRES", bornes::ONDE_BARRES),
        ("PARTIES_MAX", bornes::PARTIES_MAX),
        ("PISTES_MAX", bornes::PISTES_MAX),
        ("POINTS_VOLUME_MAX", bornes::POINTS_VOLUME_MAX),
        ("POINTS_VOLUME_MIN", bornes::POINTS_VOLUME_MIN),
        ("PREUVES_MAX", bornes::PREUVES_MAX),
        ("RECHERCHE_CARACTERES", bornes::RECHERCHE_CARACTERES),
        ("RETOUR_CARACTERES", bornes::RETOUR_CARACTERES),
        ("TROUVAILLES_MAX", bornes::TROUVAILLES_MAX),
    ];
    let reelles = [
        ("FONDU_MAX_S", bornes::FONDU_MAX_S),
        ("PARTIE_MIN_S", bornes::PARTIE_MIN_S),
        ("VITESSE_MAX", bornes::VITESSE_MAX),
        ("VITESSE_MIN", bornes::VITESSE_MIN),
        ("VOLUME_MAX_DB", bornes::VOLUME_MAX_DB),
        ("VOLUME_MIN_DB", bornes::VOLUME_MIN_DB),
    ];
    let lignes = entieres.map(|(nom, valeur)| (nom, valeur.to_string())).into_iter().chain(reelles.map(|(nom, valeur)| (nom, valeur.to_string())));
    let texte: String = lignes.map(|(nom, valeur)| format!("export const {nom} = {valeur};\n")).collect();
    let ici = Config::from_env().out_dir().join("bornes.ts");
    std::fs::write(ici, format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/bornes.rs. Ne se modifie pas à la main.\n{texte}")).unwrap();
}

/// Une table de faits, pas un type : elle s'écrit comme les limites.
#[test]
fn les_ecrans_recoivent_la_meme_table_des_licences() {
    let table = serde_json::to_string_pretty(&Licence::TOUTES.map(Licence::connue)).unwrap();
    let texte = format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/licences.rs. Ne se modifie pas à la main.\nimport type {{ LicenceConnue }} from './LicenceConnue.ts';\n\nexport const LICENCES: LicenceConnue[] = {table};\n");
    std::fs::write(Config::from_env().out_dir().join("licences.ts"), texte).unwrap();
}

#[test]
fn une_demande_inconnue_ou_tordue_est_refusee() {
    for tordue in [
        json!({ "type": "effacer_tout" }),
        json!({ "type": "video", "video": "../secret" }),
        json!({ "type": "video", "video": "ABC" }),
        json!({ "type": "video", "video": "a", "en_plus": 1 }),
        json!({ "type": "videos", "en_plus": 1 }),
        json!({ "type": "renommer", "video": "a" }),
        json!({ "type": "designer", "video": "a", "role": "patron", "chemin": null }),
    ] {
        assert!(from_value::<Action>(tordue.clone()).is_err(), "acceptée : {tordue}");
    }
}

fn refusee(demande: serde_json::Value) -> bool {
    from_value::<Action>(demande).unwrap().verifier().is_err()
}

#[test]
fn les_bornes_tiennent() {
    let retour = |instant: f64, texte: &str, x: f64| json!({ "type": "ajouter_retour", "video": "a", "instant_s": instant, "texte": texte, "point": { "x": x, "y": 0.5 } });
    assert!(!refusee(retour(0.0, "Trop long ici", 1.0)));
    assert!(!refusee(retour(1.0, &"é".repeat(bornes::RETOUR_CARACTERES), 0.0)));
    assert!(refusee(retour(-0.1, "x", 0.5)));
    assert!(refusee(retour(bornes::INSTANT_MAX_S + 1.0, "x", 0.5)));
    assert!(refusee(retour(1.0, "  \n", 0.5)));
    assert!(refusee(retour(1.0, &"é".repeat(bornes::RETOUR_CARACTERES + 1), 0.5)));
    assert!(refusee(retour(1.0, "x", 1.01)));
    assert!(refusee(json!({ "type": "renommer", "video": "a", "titre": "deux\nlignes" })));
    assert!(refusee(json!({ "type": "classer", "videos": [], "etape": { "type": "publiee" } })));
    assert!(refusee(json!({ "type": "lire_texte", "video": "a", "chemin": "" })));
    assert!(refusee(json!({ "type": "modifier_retour", "video": "a", "retour": "b", "texte": null, "etat": null, "reponse": null })));
    let etape = |id: &str| json!({ "id": id, "nom": "Écrire", "exigences": ["script"] });
    let listes = |etapes: serde_json::Value| json!({ "type": "changer_listes", "listes": [{ "id": "l", "nom": "Courte", "etapes": etapes }] });
    assert!(!refusee(listes(json!([etape("a"), etape("b")]))));
    assert!(refusee(listes(json!([etape("a")]))));
    assert!(refusee(listes(json!([etape("a"), etape("a")]))));
}

#[test]
fn une_fiche_ancienne_ou_plus_recente_se_lit() {
    let fiche: Fiche = from_value(json!({
        "version": 1, "id": "a", "revision": 3, "titre": "T", "source": "s", "dossier": "", "etape": { "type": "a_trier" },
        "creee_le": "2026-12-25T03:00:00Z", "modifiee_le": "2026-12-25T03:00:00Z", "venu_du_futur": { "x": 1 }
    })).unwrap();
    assert!(fiche.retours.is_empty() && fiche.pieces.is_empty() && fiche.musique == Musique::default() && fiche.fabriques.is_empty());
}
