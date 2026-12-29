//! Les guides montrent des actions, des outils et des sujets : chacun existe vraiment.
use crate::guide::texte;
use regie_formats::{Action, GuideIa};
use serde_json::Value;
use GuideIa::{Actions, Avancer, Chiffres, Finition, Idees, Ranger, Sorties};

const SUJETS: [Option<GuideIa>; 7] = [None, Some(Ranger), Some(Avancer), Some(Finition), Some(Sorties), Some(Chiffres), Some(Idees)];

fn exemples(texte: &str) -> Vec<Value> {
    texte.match_indices("{ \"type\": ").filter(|(i, _)| *i == 0 || matches!(texte.as_bytes()[i - 1], b'`' | b'\n')).map(|(i, _)| serde_json::Deserializer::from_str(&texte[i..]).into_iter::<Value>().next().unwrap().unwrap()).collect()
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

#[test]
fn chaque_mot_de_code_nomme_un_outil_une_action_ou_un_champ() {
    let outils = include_str!("../../../../ia/src/outils.json");
    let formes = texte(Some(Actions));
    let lectures = concat!(include_str!("../../porte_ia/lectures.rs"), include_str!("../../porte_ia/lots.rs"), include_str!("../../porte_ia/metricool.rs"));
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
    for sujet in [Ranger, Avancer, Finition, Sorties, Chiffres, Idees, Actions] {
        let nom = serde_json::to_value(sujet).unwrap();
        assert!(principal.contains(&format!("`{}`", nom.as_str().unwrap())), "{nom}");
    }
}
