//! `lire_montage` : le montage en clair, compact, coupé à un début de plan s'il ne tient pas dans une réponse.
use super::lectures::TEXTE_MAX;
use crate::erreurs::refus;
use crate::montages::{pour_l_ia, Lu, PourIa};
use crate::pose::mixage::fin_de;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Id};
use serde_json::{json, Map, Value};

const AUCUN: &str = "Cette vidéo n'a pas de montage. Pour en créer un, lis le guide montage : avec agir, l'action monter.";
const ILLISIBLE: &str = "Le montage de cette vidéo est abîmé. Répare-le avec agir et reprendre_montage : il rend celui de la dernière sauvegarde, ou repart de la vidéo. Puis relis.";
const TROP_RECENT: &str = "Ce montage vient d'une version plus récente de Régie. Demande à l'utilisateur de mettre Régie à jour, puis relis.";

pub(super) fn lire(regie: &Regie, video: Id, de_s: Option<f64>, a_s: Option<f64>) -> Result<Value, Erreur> {
    let lu = match pour_l_ia(regie, &video)? {
        PourIa::Aucun => return Err(refus(CodeErreur::Introuvable, AUCUN)),
        PourIa::Illisible => return Err(refus(CodeErreur::FichierIllisible, ILLISIBLE)),
        PourIa::TropRecent => return Err(refus(CodeErreur::DemandeInvalide, TROP_RECENT)),
        PourIa::Lu(lu) => *lu,
    };
    let de = de_s.unwrap_or(0.0);
    let a = a_s.unwrap_or(f64::INFINITY);
    let plans = plans(&lu);
    let tout = reponse(&lu, &plans, de, a);
    if tient(&tout) {
        return Ok(tout);
    }
    // Les débuts de plan après `de` : on rend le plus long morceau qui tient, et au moins jusqu'au premier.
    let coupes: Vec<f64> = plans.iter().map(|p| p.de_s).filter(|&s| s > de && s < a).collect();
    let tiennent = coupes.partition_point(|&coupe| tient(&reponse(&lu, &plans, de, coupe)));
    let Some(&coupe) = coupes.get(tiennent.saturating_sub(1)) else { return Ok(tout) };
    let mut partie = reponse(&lu, &plans, de, coupe);
    partie["suite_a_s"] = coupe.into();
    Ok(partie)
}

fn tient(reponse: &Value) -> bool {
    reponse.to_string().len() <= TEXTE_MAX
}

struct Place {
    de_s: f64,
    a_s: f64,
    valeur: Value,
}

fn ms(s: f64) -> f64 {
    (s * 1000.0).round() / 1000.0
}

fn plans(lu: &Lu) -> Vec<Place> {
    let format = lu.montage.format;
    let mut images = 0;
    lu.montage.plans.iter().map(|plan| {
        let debut = images;
        images += format.image_de(plan.duree_s);
        let (de_s, a_s) = (ms(format.instant_de(debut)), ms(format.instant_de(images)));
        let defauts = [("volume", json!(0.0)), ("muet", json!(false)), ("compte_comme_voix", json!(false)), ("fondu_debut_s", json!(0.0)), ("fondu_fin_s", json!(0.0)), ("debut_s", json!(0.0)), ("cadrage", json!({ "mode": "remplir", "zoom": 1.0, "rotation": 0.0, "x": 0.0, "y": 0.0, "opacite": 1.0, "miroir": false, "coupe": { "gauche": 0.0, "haut": 0.0, "droite": 0.0, "bas": 0.0 } }))];
        Place { de_s, a_s, valeur: compact(json!(plan), &defauts, [("de_s", de_s), ("a_s", a_s)]) }
    }).collect()
}

fn reponse(lu: &Lu, plans: &[Place], de: f64, a: f64) -> Value {
    let touche = |debut: f64, fin: f64| fin > de && debut < a;
    let montage = &lu.montage;
    let duree_s = montage.duree_s();
    let pistes: Vec<Value> = montage.pistes.iter().filter_map(|piste| {
        let sons: Vec<Value> = piste.parties.iter().filter_map(|son| {
            let fin_s = ms(fin_de(son.debut_s, son.duree_s, montage.reste_s(son), duree_s));
            if !touche(ms(son.debut_s), fin_s) && !(fin_s <= son.debut_s && de <= son.debut_s && son.debut_s < a) {
                return None;
            }
            let defauts = [("depart_s", json!(0.0)), ("duree_s", Value::Null), ("vitesse", json!(1.0)), ("garder_hauteur", json!(true)), ("volume", json!(0.0)), ("fondu_debut_s", json!(0.0)), ("fondu_fin_s", json!(0.0))];
            let mut rendu = compact(json!(son), &defauts, [("fin_s", fin_s)]);
            rendu["crete_db"] = json!(lu.cretes.get(&son.id));
            Some(rendu)
        }).collect();
        (!sons.is_empty()).then(|| json!({ "id": piste.id, "sorte": piste.sorte, "coupee": piste.coupee, "sons": sons }))
    }).collect();
    let medias: Vec<Value> = montage.medias.iter().map(|m| {
        let mut rendu = json!({ "id": m.id, "nom": m.nom, "genre": m.genre });
        if m.mesures.duree_s > 0.0 {
            rendu["duree_s"] = ms(m.mesures.duree_s).into();
        }
        if let Some(panne) = lu.pannes.get(&m.id) {
            rendu["panne"] = panne.as_str().into();
        }
        rendu
    }).collect();
    let voix: Vec<(f64, f64)> = lu.voix.iter().copied().filter(|&(debut, fin)| touche(debut, fin)).map(|(debut, fin)| (ms(debut), ms(fin))).collect();
    let mut rendu = json!({
        "video": montage.video, "revision": montage.revision, "format": montage.format, "duree_s": ms(duree_s),
        "plans": plans.iter().filter(|p| touche(p.de_s, p.a_s)).map(|p| p.valeur.clone()).collect::<Vec<_>>(),
        "pistes": pistes, "medias": medias, "voix": voix,
    });
    if montage.plans_muets {
        rendu["plans_muets"] = true.into();
    }
    rendu
}

/// L'objet tel qu'une action le donne, sans les champs à leur valeur de départ, les temps au millième, avec sa place.
fn compact(objet: Value, defauts: &[(&str, Value)], places: impl IntoIterator<Item = (&'static str, f64)>) -> Value {
    let Value::Object(mut champs) = arrondi(objet) else { return Value::Null };
    champs.retain(|nom, valeur| !defauts.iter().any(|(n, depart)| n == nom && (depart == valeur || depart.as_f64().is_some_and(|d| valeur.as_f64() == Some(d)))));
    champs.extend(places.into_iter().map(|(nom, s)| (nom.to_owned(), s.into())).collect::<Map<_, _>>());
    champs.into()
}

fn arrondi(valeur: Value) -> Value {
    match valeur {
        Value::Number(n) if n.is_f64() => ms(n.as_f64().unwrap_or_default()).into(),
        Value::Array(valeurs) => valeurs.into_iter().map(arrondi).collect(),
        Value::Object(champs) => champs.into_iter().map(|(nom, valeur)| (nom, arrondi(valeur))).collect::<Map<_, _>>().into(),
        autre => autre,
    }
}
