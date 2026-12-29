//! `outils.json` est écrit à la main : ces essais le tiennent égal à `DemandeIa`, qui fait foi.
#![allow(clippy::unwrap_used)]
use regie_formats::{DemandeIa, Reseau};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

fn outils() -> Vec<Value> {
    serde_json::from_str(include_str!("../src/outils.json")).unwrap()
}

/// Les noms entre accents graves dans ce que serde répond, après le premier : celui qu'il refuse.
fn attendus(demande: Value) -> BTreeSet<String> {
    let refus = serde_json::from_value::<DemandeIa>(demande).unwrap_err().to_string();
    refus.split('`').skip(3).step_by(2).map(str::to_owned).collect()
}

fn cles(objet: &Value) -> BTreeSet<String> {
    objet.as_object().unwrap().keys().cloned().collect()
}

/// Une valeur que ce schéma permet, avec tous ses champs.
fn exemple(schema: &Value) -> Value {
    if let Some(valeurs) = schema["enum"].as_array() {
        return valeurs[0].clone();
    }
    match schema["type"].as_str().unwrap() {
        "string" => json!("abc"),
        "integer" => json!(1),
        "number" => json!(1.5),
        "boolean" => json!(true),
        "array" => json!([exemple(&schema["items"])]),
        "object" => schema["properties"].as_object().map(|p| p.iter().map(|(cle, s)| (cle.clone(), exemple(s))).collect::<Map<_, _>>()).unwrap_or_default().into(),
        autre => unreachable!("{autre}"),
    }
}

/// `poser` met l'objet à sa place dans la demande. Un champ absent se refuse si le schéma le dit obligatoire, et seulement alors.
fn verifier(nom: &str, schema: &Value, poser: &dyn Fn(Value) -> Value) {
    assert_eq!(schema["additionalProperties"], json!(false), "{nom}");
    let obligatoires: BTreeSet<&str> = schema["required"].as_array().into_iter().flatten().map(|r| r.as_str().unwrap()).collect();
    let entier = exemple(schema);
    let comprise = |objet: Value| serde_json::from_value::<DemandeIa>(poser(objet));
    comprise(entier.clone()).unwrap_or_else(|e| unreachable!("{nom} : {e}"));
    for (champ, sous_schema) in schema["properties"].as_object().into_iter().flatten() {
        let mut ampute = entier.clone();
        ampute.as_object_mut().unwrap().remove(champ);
        assert_eq!(comprise(ampute).is_err(), obligatoires.contains(champ.as_str()), "{nom}.{champ}");
        for valeur in sous_schema["enum"].as_array().into_iter().flatten() {
            let mut change = entier.clone();
            change[champ] = valeur.clone();
            comprise(change).unwrap_or_else(|e| unreachable!("{nom}.{champ} = {valeur} : {e}"));
        }
        if sous_schema["type"] == "object" {
            verifier(&format!("{nom}.{champ}"), sous_schema, &|objet| {
                let mut autour = entier.clone();
                autour[champ] = objet;
                poser(autour)
            });
        }
    }
}

/// Une demande nouvelle passe pour une écriture tant qu'elle n'est pas nommée ici.
fn lit(demande: &DemandeIa) -> bool {
    use DemandeIa::*;
    matches!(demande, LireVideos { .. } | LireVideo { .. } | LireDossier { .. } | LireRetours { .. } | LireTexte { .. } | LireParoles { .. })
        || matches!(demande, LireMontage { .. } | VoirMontage { .. })
        || matches!(demande, Guide { .. } | AFaire {} | LireErreurs {} | LireIdees {} | LireAutomations {} | LireChiffres {} | Chercher { .. })
}

#[test]
fn chaque_outil_est_une_demande_avec_les_memes_champs() {
    let outils = outils();
    let noms: BTreeSet<String> = outils.iter().map(|o| o["name"].as_str().unwrap().to_owned()).collect();
    assert_eq!((noms.len(), &noms), (outils.len(), &attendus(json!({ "type": "?" }))));
    for outil in &outils {
        let (nom, schema) = (outil["name"].as_str().unwrap(), &outil["inputSchema"]);
        let nomme = |mut objet: Value| {
            objet["type"] = nom.into();
            objet
        };
        let champs = schema.get("properties").map(cles).unwrap_or_default();
        assert_eq!(champs, attendus(nomme(json!({ "?": 1 }))), "{nom}");
        verifier(nom, schema, &nomme);
        let demande: DemandeIa = serde_json::from_value(nomme(exemple(schema))).unwrap();
        assert_eq!(outil["annotations"]["readOnlyHint"], json!(lit(&demande)), "{nom}");
        // Un champ inconnu y passe sans bruit : leurs clés se comparent donc à ce qu'ils écrivent.
        match demande {
            DemandeIa::NoterIdee { note } => assert_eq!(cles(&schema["properties"]["note"]["properties"]), cles(&json!(note))),
            DemandeIa::NoterChiffres { chiffres, .. } => assert_eq!(cles(&schema["properties"]["chiffres"]["properties"]), cles(&json!(chiffres))),
            _ => {}
        }
        if let Some(reseau) = schema["properties"].get("reseau") {
            assert_eq!(reseau["enum"], json!(Reseau::TOUS), "{nom}");
        }
        assert!(outil["description"].as_str().is_some_and(|d| d.len() > 40), "{nom}");
    }
}
