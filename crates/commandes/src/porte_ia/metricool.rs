//! Metricool raconté à une IA : ce qui attend une réponse, et seulement le compte du reste. Chaque ligne rendue prend de sa mémoire.
use regie_formats::{MetricoolVu, PublicationVue, Reponse};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// `None` : cette réponse ne vient pas de Metricool.
pub(super) fn abreger(reponse: &Reponse) -> Option<Value> {
    Some(match reponse {
        Reponse::LireMetricool(lu) | Reponse::RelierPublications(lu) => {
            let mut rendu = en_attente(&lu.metricool);
            rendu["videos"] = lu.videos.into();
            rendu["action"] = json!(lu.action);
            rendu
        }
        Reponse::RevoirPublications(vu) => en_attente(vu),
        // La seule à tout donner : c'est ce qu'elle demande.
        Reponse::Metricool(vu) => json!({
            "connecte": vu.connecte,
            "lu_le": vu.lu_le,
            "a_relier": publications(&vu.a_relier, |p| p.video.is_some()),
            "pas_parties": publications(&vu.pas_parties, |_| true),
            "sans_video": publications(&vu.a_relier, |p| p.video.is_none()),
        }),
        _ => return None,
    })
}

fn en_attente(vu: &MetricoolVu) -> Value {
    json!({
        "a_relier": publications(&vu.a_relier, |p| p.video.is_some()),
        "pas_parties": publications(&vu.pas_parties, |_| true),
        "combien_sans_video": vu.a_relier.iter().filter(|p| p.video.is_none()).count(),
    })
}

/// Sans leurs chiffres : ils ne disent pas de quelle vidéo il s'agit, et une fois reliées ils sont dans sa fiche.
fn publications(vues: &[PublicationVue], garder: fn(&&PublicationVue) -> bool) -> Vec<Value> {
    vues.iter().filter(garder).map(|p| {
        let reseaux: BTreeMap<_, _> = p.reseaux.iter().map(|(reseau, ici)| (reseau, json!({ "etat": ici.etat, "lien": ici.lien }))).collect();
        json!({ "publication": p.publication, "le": p.le, "texte": p.texte, "reseaux": reseaux, "video": p.video })
    }).collect()
}
