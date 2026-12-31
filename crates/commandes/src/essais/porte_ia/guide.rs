//! Les guides montrent des actions, des outils et des sujets : chacun existe vraiment.
use crate::guide::texte;
use regie_formats::{Action, DemandeIa, GuideIa};
use serde_json::{json, Value};
use GuideIa::{Actions, Avancer, Chiffres, Finition, Idees, Montage, Ranger, Sorties};

const SUJETS: [Option<GuideIa>; 8] = [None, Some(Ranger), Some(Avancer), Some(Finition), Some(Montage), Some(Sorties), Some(Chiffres), Some(Idees)];

fn exemples(texte: &str) -> Vec<Value> {
    ouverts_par(texte, "{ \"type\": ")
}

fn ouverts_par(texte: &str, debut: &str) -> Vec<Value> {
    texte.match_indices(debut).filter(|(i, _)| *i == 0 || matches!(texte.as_bytes()[i - 1], b'`' | b'\n')).map(|(i, _)| serde_json::Deserializer::from_str(&texte[i..]).into_iter::<Value>().next().unwrap().unwrap()).collect()
}

#[test]
fn chaque_action_montree_passe_le_vrai_controle() {
    let mut vues = 0;
    for texte in SUJETS.map(texte) {
        for exemple in exemples(&texte) {
            let action: Action = serde_json::from_value(exemple.clone()).unwrap_or_else(|e| panic!("{exemple} : {e}"));
            action.verifier().unwrap_or_else(|e| panic!("{exemple} : {}", e.message));
            vues += 1;
        }
    }
    assert!(vues >= 15, "{vues}");
}

/// Les changements d'un montage et les réglages de ses deux outils ne sont pas des actions à eux seuls.
#[test]
fn chaque_exemple_du_montage_est_une_demande_que_regie_comprend() {
    let texte = texte(Some(Montage));
    let changements = ouverts_par(&texte, "{ \"quoi\": ");
    assert!(changements.len() >= 20, "{}", changements.len());
    for changement in changements {
        let mut entier = json!({ "type": "changer_montage", "video": "a1", "revision": 1, "geste": "ajouter", "aimant": true, "changements": [changement] });
        crate::porte_ia::montage_ecrit::completer(&mut entier);
        let action: Action = serde_json::from_value(entier.clone()).unwrap_or_else(|e| panic!("{entier} : {e}"));
        action.verifier().unwrap_or_else(|e| panic!("{entier} : {}", e.message));
    }
    let outils = ouverts_par(&texte, "{ \"video\": ");
    assert_eq!(outils.len(), 2);
    for mut reglages in outils {
        reglages["type"] = if reglages["instants"].is_null() { "lire_montage".into() } else { "voir_montage".into() };
        let demande: DemandeIa = serde_json::from_value(reglages.clone()).unwrap_or_else(|e| panic!("{reglages} : {e}"));
        demande.verifier().unwrap_or_else(|e| panic!("{reglages} : {}", e.message));
    }
}

#[test]
fn chaque_mot_de_code_nomme_un_outil_une_action_ou_un_champ() {
    let outils = include_str!("../../../../ia/src/outils.json");
    let formes = texte(Some(Actions));
    let lectures = concat!(include_str!("../../porte_ia/lectures.rs"), include_str!("../../porte_ia/lots.rs"), include_str!("../../porte_ia/metricool.rs"), include_str!("../../porte_ia/montage.rs"));
    for texte in SUJETS.map(texte) {
        let hors_blocs: String = texte.split("```").step_by(2).collect();
        for mot in hors_blocs.split('`').skip(1).step_by(2).filter(|mot| mot.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
            let connu = [outils, formes.as_str(), lectures].iter().any(|ou| ou.contains(&format!("\"{mot}\"")) || ou.contains(&format!("{mot}: ")) || ou.contains(&format!("{mot}?: ")));
            assert!(connu || mot == "true" || mot == "null", "{mot}");
        }
    }
}

#[test]
fn la_forme_des_actions_les_donne_toutes_avec_ce_qu_elles_contiennent() {
    let formes = texte(Some(Actions));
    for morceau in ["\"type\": \"planifier\"", "type Etape =", "type Partie =", "type Chiffres =", "type Exigence ="] {
        assert!(formes.contains(morceau), "{morceau}");
    }
    assert!(formes.len() < 40_000, "{}", formes.len());
}

#[test]
fn le_guide_principal_s_ouvre_sur_son_titre_et_nomme_tous_les_sujets() {
    let principal = texte(None);
    assert!(principal.starts_with("# Régie"));
    for sujet in [Ranger, Avancer, Finition, Montage, Sorties, Chiffres, Idees, Actions] {
        let nom = serde_json::to_value(sujet).unwrap();
        assert!(principal.contains(&format!("`{}`", nom.as_str().unwrap())), "{nom}");
    }
}

/// Ce que le lecteur d'actions ne sait pas : qu'un bruitage ou une police du guide existe.
#[test]
fn les_cles_du_montage_existent() {
    let texte = texte(Some(Montage));
    let cles: Vec<&str> = texte.split("\"cle\": \"").skip(1).map(|suite| suite.split('"').next().unwrap()).filter(|c| !c.starts_with("perso-")).collect();
    assert!(!cles.is_empty() && cles.iter().all(|c| crate::bruitages_livres::trouver(c).is_ok()), "{cles:?}");
    let polices = include_str!("../../../../../ecrans/montage/polices.ts");
    let attendues: Vec<&str> = polices.split("cle: '").skip(1).map(|suite| suite.split('\'').next().unwrap()).collect();
    assert_eq!(attendues.len(), 60);
    let familles = texte.split("Les polices livrées s'écrivent par leur clé").nth(1).unwrap().split("Celles que l'utilisateur").next().unwrap();
    let mut dites: Vec<&str> = familles.lines().filter(|l| l.starts_with("- ")).flat_map(|l| l.split(" : ").nth(1).unwrap().split(", ")).collect();
    let mut attendues = attendues;
    dites.sort_unstable();
    attendues.sort_unstable();
    assert_eq!(dites, attendues);
}

/// Une IA ne choisit un style par son nom que si le guide le lui dit : ceux des volets, tous, dans le même ordre.
#[test]
fn les_styles_prets_y_sont_tous() {
    let texte = texte(Some(Montage));
    let sous_titres: Vec<&str> = crate::porte_ia::style_pret::SOUS_TITRES.iter().map(|un| un.cle.as_str()).collect();
    assert!(texte.contains(&format!("Styles de sous-titres : {}.", sous_titres.join(", "))), "{sous_titres:?}");
    let listes = texte.split("Styles de texte, par familles :").nth(1).unwrap().split("`lire_montage`").next().unwrap();
    let dites: Vec<&str> = listes.lines().filter_map(|ligne| ligne.strip_prefix("- ")?.strip_suffix('.')?.split_once(" : ")).flat_map(|(_, cles)| cles.split(", ")).collect();
    assert_eq!(dites, crate::porte_ia::style_pret::TEXTES.iter().map(|un| un.cle.as_str()).collect::<Vec<_>>());
}
