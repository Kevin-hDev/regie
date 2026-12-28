//! Ce qu'une action enlève : après elle, l'historique en garde seul une copie.
use super::Defaire;
use crate::erreurs::disque;
use regie_formats::Erreur;
use serde::Serialize;
use serde_json::Value;

/// Une phrase de moins, ou toutes : une nouvelle écoute les remplace, corrections comprises. Une couverture remplacée ne se retrouve
/// que par l'historique, elle aussi.
pub(super) fn retire(morceau: &Defaire) -> bool {
    matches!(morceau, Defaire::Paroles { avant: Some(_), .. } | Defaire::Phrase { avant: Some(_), apres: None, .. } | Defaire::Couverture { avant: Some(_), .. })
}

/// Vrai si `apres` n'a plus quelque chose qu'`avant` avait. Récrite, une valeur est toujours là.
pub(super) fn perd<T: Serialize>(avant: &T, apres: &T) -> Result<bool, Erreur> {
    let valeur = |t: &T| serde_json::to_value(t).map_err(|e| disque(e.into()));
    Ok(manque(&valeur(avant)?, &valeur(apres)?))
}

fn manque(avant: &Value, apres: &Value) -> bool {
    match (avant, apres) {
        (Value::Null, _) => false,
        // D'une étape à l'autre, les champs ne sont pas les mêmes.
        (Value::Object(a), Value::Object(b)) => a.get("type") == b.get("type") && a.iter().any(|(cle, valeur)| manque(valeur, b.get(cle).unwrap_or(&Value::Null))),
        (Value::Array(a), Value::Array(b)) => a.iter().any(|valeur| match valeur.get("id") {
            Some(id) => manque(valeur, b.iter().find(|v| v.get("id") == Some(id)).unwrap_or(&Value::Null)),
            None => !b.contains(valeur),
        }),
        (Value::String(a), Value::String(b)) => b.is_empty() && !a.is_empty(),
        (_, apres) => apres.is_null(),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use serde_json::json;

    #[test]
    fn retirer_se_distingue_de_changer() {
        let avant = json!({ "titre": "Le lac", "note": "", "etape": { "type": "en_cours", "etape": "a" }, "retours": [{ "id": "r", "texte": "Trop lent", "reponse": "Fait" }], "mots": ["un"], "vues": 3 });
        let avec = |change: &dyn Fn(&mut Value)| {
            let mut apres = avant.clone();
            change(&mut apres);
            perd(&avant, &apres).unwrap()
        };
        let changer: [&dyn Fn(&mut Value); 5] = [&|_| {}, &|v| v["titre"] = json!("La mer"), &|v| v["etape"] = json!({ "type": "publiee" }), &|v| v["retours"] = json!([{ "id": "s" }, { "id": "r", "texte": "Lent", "reponse": "Non" }]), &|v| v["neuf"] = json!(1)];
        let retirer: [&dyn Fn(&mut Value); 6] = [&|v| v["titre"] = json!(""), &|v| v["vues"] = Value::Null, &|v| drop(v.as_object_mut().unwrap().remove("mots")), &|v| v["mots"] = json!(["deux"]), &|v| v["retours"] = json!([{ "id": "s", "texte": "Trop lent", "reponse": "Fait" }]), &|v| v["retours"][0]["reponse"] = json!("")];
        assert_eq!((changer.map(avec), retirer.map(avec)), ([false; 5], [true; 6]));
        assert!(perd(&Some(1), &None).unwrap() && !perd(&None, &Some(1)).unwrap());
    }
}
