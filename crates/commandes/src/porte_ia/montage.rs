//! `lire_montage` : le montage en clair, compact, coupé à un début de plan, de texte ou de phrase s'il ne tient pas dans une réponse.
use super::lectures::TEXTE_MAX;
use super::{montage_ecrit as ecrit, style_pret};
use crate::erreurs::refus;
use crate::montages::{phrases_vues, pour_l_ia, Lu, PhraseVue, PourIa};
use crate::pose::mixage::fin_de;
use crate::Regie;
use regie_formats::{CodeErreur, ContenuDessus, Erreur, Id, Phrase, SousTitres};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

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
    let vues = phrases_vues(&lu.montage);
    let reponse = |de, a| reponse(&lu, &plans, &vues, de, a);
    let tout = reponse(de, a);
    if tient(&tout) {
        return Ok(tout);
    }
    // Les débuts de plan, de texte et de phrase après `de` : on rend le plus long morceau qui tient, et au moins jusqu'au premier.
    let debuts = plans.iter().map(|p| p.de_s).chain(lu.montage.dessus.iter().map(|d| ms(d.debut_s))).chain(vues.iter().map(|v| ms(v.debut_s)));
    let mut coupes: Vec<f64> = debuts.filter(|&s| s > de && s < a).collect();
    coupes.sort_by(f64::total_cmp);
    coupes.dedup();
    let tiennent = coupes.partition_point(|&coupe| tient(&reponse(de, coupe)));
    let Some(&coupe) = coupes.get(tiennent.saturating_sub(1)) else { return Ok(tout) };
    let mut partie = reponse(de, coupe);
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
        Place { de_s, a_s, valeur: compact(json!(plan), &ecrit::depart_plan(), [("de_s", de_s), ("a_s", a_s)]) }
    }).collect()
}

fn reponse(lu: &Lu, plans: &[Place], vues: &[PhraseVue], de: f64, a: f64) -> Value {
    let touche = |debut: f64, fin: f64| fin > de && debut < a;
    let montage = &lu.montage;
    let duree_s = montage.duree_s();
    let pistes: Vec<Value> = montage.pistes.iter().filter_map(|piste| {
        let sons: Vec<Value> = piste.parties.iter().filter_map(|son| {
            let fin_s = ms(fin_de(son.debut_s, son.duree_s, montage.reste_s(son), duree_s));
            if !touche(ms(son.debut_s), fin_s) && !(fin_s <= son.debut_s && de <= son.debut_s && son.debut_s < a) {
                return None;
            }
            let mut rendu = compact(json!(son), &ecrit::depart_son(), [("fin_s", fin_s)]);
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
    let style_de_depart = style_pret::style_de_depart();
    let dessus: Vec<Value> = montage.dessus.iter().filter(|d| touche(ms(d.debut_s), ms(d.debut_s + d.duree_s))).map(|d| {
        let mut rendu = compact(json!(d), &ecrit::depart_dessus(), [("fin_s", ms(d.debut_s + d.duree_s))]);
        rendu["contenu"] = match d.contenu {
            ContenuDessus::Texte { ref style, .. } => {
                let mut contenu = compact(rendu["contenu"].take(), &json!({ "style": style_de_depart }), []);
                if let Some(nom) = style_pret::nom_du_texte(style).filter(|_| contenu.get("style").is_some()) {
                    contenu["style"] = nom.into();
                    // Un style nommé apporte son arrivée : reposé tel qu'il se lit, ce texte doit garder la sienne.
                    rendu["arrivee"] = json!(d.arrivee);
                }
                contenu
            }
            ContenuDessus::Media { .. } => compact(rendu["contenu"].take(), &json!({ "depart_s": 0.0 }), []),
        };
        rendu
    }).collect();
    if !dessus.is_empty() {
        rendu["dessus"] = dessus.into();
    }
    if !montage.sous_titres.medias.is_empty() {
        rendu["sous_titres"] = sous_titres(&montage.sous_titres, vues.iter().filter(|v| touche(ms(v.debut_s), ms(v.fin_s))));
    }
    rendu
}

/// Les phrases qu'on voit, une ligne chacune, sans leurs mots. Leur place dans le fichier est celle que `poser_phrase` demande.
fn sous_titres<'v>(tous: &SousTitres, vues: impl Iterator<Item = &'v PhraseVue>) -> Value {
    let entieres: HashMap<(&Id, &Id), &Phrase> = tous.medias.iter().flat_map(|m| m.phrases.iter().map(move |p| ((&m.media, &p.id), p))).collect();
    let phrases: Vec<Value> = vues.filter_map(|vue| {
        let entiere = entieres.get(&(&vue.media, &vue.id))?;
        let texte = vue.mots.iter().map(|m| m.texte.as_str()).collect::<Vec<_>>().join(" ");
        let mut rendu = json!({ "media": vue.media, "id": vue.id, "de_s": ms(vue.debut_s), "a_s": ms(vue.fin_s), "texte": texte, "dans_le_media": [entiere.debut_s, entiere.fin_s] });
        // Une coupe n'en laisse voir qu'une partie : la corriger sur ce seul texte perdrait le reste.
        if entiere.texte() != texte {
            rendu["phrase_entiere"] = entiere.texte().into();
        }
        Some(rendu)
    }).collect();
    let style = style_pret::nom_des_sous_titres(&tous.style).map_or_else(|| json!(tous.style), Value::from);
    arrondi(json!({ "style": style, "hauteur": tous.hauteur, "mot_par_mot": tous.mot_par_mot, "phrases": phrases }))
}

/// L'objet tel qu'une action le donne, sans les champs à leur valeur de départ, les temps au millième, avec sa place.
fn compact(objet: Value, departs: &Value, places: impl IntoIterator<Item = (&'static str, f64)>) -> Value {
    let Value::Object(mut champs) = arrondi(objet) else { return Value::Null };
    champs.retain(|nom, valeur| departs.get(nom).is_none_or(|depart| depart != valeur && depart.as_f64().is_none_or(|d| valeur.as_f64() != Some(d))));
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
