//! Reposer notre changement sur la version du disque, quand il porte sur autre chose.
use serde_json::{Map, Value};

/// `base` : ce qu'on avait lu. `notre` : ce qu'on veut. `disque` : ce qui y est. `None` : les deux ont changé la même chose.
pub(crate) fn fusionner(base: &Value, notre: &Value, disque: &Value) -> Option<Value> {
    if notre == base || notre == disque {
        return Some(disque.clone());
    }
    if disque == base {
        return Some(notre.clone());
    }
    match (base, notre, disque) {
        (Value::Object(b), Value::Object(n), Value::Object(d)) => objets(b, n, d).map(Value::Object),
        (Value::Array(b), Value::Array(n), Value::Array(d)) => listes(b, n, d).map(Value::Array),
        _ => None,
    }
}

fn objets(base: &Map<String, Value>, notre: &Map<String, Value>, disque: &Map<String, Value>) -> Option<Map<String, Value>> {
    let mut rendu = disque.clone();
    for cle in base.keys().chain(notre.keys()) {
        let (b, n, d) = (base.get(cle), notre.get(cle), disque.get(cle));
        if n == b || n == d {
            continue;
        }
        match (n, d) {
            _ if d == b => match n {
                Some(valeur) => rendu.insert(cle.clone(), valeur.clone()),
                None => rendu.remove(cle),
            },
            (Some(n), Some(d)) => rendu.insert(cle.clone(), fusionner(b.unwrap_or(&Value::Null), n, d)?),
            _ => return None,
        };
    }
    Some(rendu)
}

/// Des listes d'objets qui portent un `id` (retours, listes, sources) : chacun se compare à son jumeau.
/// L'ordre du disque est gardé, nos ajouts viennent à la suite.
fn listes(base: &[Value], notre: &[Value], disque: &[Value]) -> Option<Vec<Value>> {
    let cle = |v: &Value| v.get("id").and_then(Value::as_str).map(str::to_owned);
    let indexer = |liste: &[Value]| liste.iter().map(|v| Some((cle(v)?, v.clone()))).collect::<Option<Map<String, Value>>>();
    let mut rendu = objets(&indexer(base)?, &indexer(notre)?, &indexer(disque)?)?;
    Some(disque.iter().chain(notre).filter_map(|v| rendu.remove(&cle(v)?)).collect())
}
