//! Ce que la fenêtre déclare reste d'accord avec ce qu'elle sert.
#![allow(clippy::unwrap_used)]
use std::collections::BTreeSet;

/// Les noms d'une liste écrite entre `debut` et le prochain `]`.
fn noms(texte: &str, debut: &str) -> BTreeSet<String> {
    let suite = texte.split_once(debut).unwrap().1.split_once(']').unwrap().0;
    suite.split(',').map(|n| n.trim().trim_matches('"').trim_start_matches("commandes::").to_string()).filter(|n| !n.is_empty()).collect()
}

#[test]
fn commandes_declarees_servies_et_permises_sont_les_memes() {
    let declarees = noms(include_str!("../build.rs"), "let commandes = &[");
    let servies = noms(include_str!("../src/lib.rs"), "generate_handler![");
    assert_eq!(declarees, servies);
    let fichier: serde_json::Value = serde_json::from_str(include_str!("../capabilities/fenetre.json")).unwrap();
    let permises: BTreeSet<String> = fichier["permissions"].as_array().unwrap().iter().filter_map(|p| p.as_str()?.strip_prefix("allow-")).map(|p| p.replace('-', "_")).collect();
    assert_eq!(declarees, permises);
    let ecrans = include_str!("../../../ecrans/plateforme/fenetre.ts");
    for commande in &declarees {
        assert!(ecrans.contains(&format!("'{commande}'")), "les écrans n'appellent pas {commande}");
    }
}

#[test]
fn la_regle_de_contenu_est_celle_de_la_page() {
    let reglages: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let regle = reglages["app"]["security"]["csp"].as_str().unwrap();
    assert!(include_str!("../../../ecrans/index.html").contains(&format!("content=\"{regle}\"")));
}
