//! Les styles prêts de l'éditeur : une IA les donne par leur nom, et les lit de même. Les mêmes listes que les volets Textes et
//! Sous-titres.
use regie_formats::{Animation, StyleSousTitres, StyleTexte};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::LazyLock;

/// Illisibles, elles seraient vides et chaque nom serait refusé : un essai les lit en entier.
pub(crate) static TEXTES: LazyLock<Vec<TextePret>> = LazyLock::new(|| lire(include_str!("../../../../ecrans/ecrans/montage/styles/stylesDeTexte.json")));
pub(crate) static SOUS_TITRES: LazyLock<Vec<SousTitresPrets>> = LazyLock::new(|| lire(include_str!("../../../../ecrans/ecrans/montage/styles/stylesDeSousTitres.json")));

/// Celui d'un texte posé sans style.
const DE_DEPART: &str = "phrase";
/// Celle des sous-titres d'un montage neuf.
const HAUTEUR: f64 = 0.18;

#[derive(Deserialize)]
pub(crate) struct TextePret {
    pub cle: String,
    pub style: StyleTexte,
    #[serde(default)]
    pub arrivee: Animation,
}

#[derive(Deserialize)]
pub(crate) struct SousTitresPrets {
    pub cle: String,
    pub style: StyleSousTitres,
    pub mot_par_mot: bool,
    pub hauteur: Option<f64>,
}

pub(super) fn style_de_depart() -> Value {
    nomme(DE_DEPART).map_or(Value::Null, |pret| json!(pret.style))
}

/// Un texte dont le style est un nom : celui de la liste, avec son arrivée quand l'IA n'en dit rien.
pub(super) fn nommer_le_texte(dessus: &mut Value) {
    let Some(pret) = dessus.pointer("/contenu/style").and_then(Value::as_str).and_then(nomme) else { return };
    dessus["contenu"]["style"] = json!(pret.style);
    ajouter(dessus, "arrivee", json!(pret.arrivee));
}

pub(super) fn nommer_les_sous_titres(changement: &mut Value) {
    let Some(pret) = changement["style"].as_str().and_then(|cle| SOUS_TITRES.iter().find(|un| un.cle == cle)) else { return };
    changement["style"] = json!(pret.style);
    ajouter(changement, "mot_par_mot", pret.mot_par_mot.into());
    ajouter(changement, "hauteur", pret.hauteur.unwrap_or(HAUTEUR).into());
}

pub(super) fn nom_du_texte(style: &StyleTexte) -> Option<&'static str> {
    TEXTES.iter().find(|un| un.style == *style).map(|un| un.cle.as_str())
}

pub(super) fn nom_des_sous_titres(style: &StyleSousTitres) -> Option<&'static str> {
    SOUS_TITRES.iter().find(|un| un.style == *style).map(|un| un.cle.as_str())
}

fn nomme(cle: &str) -> Option<&'static TextePret> {
    TEXTES.iter().find(|un| un.cle == cle)
}

fn ajouter(objet: &mut Value, nom: &str, valeur: Value) {
    if let Some(champs) = objet.as_object_mut() {
        champs.entry(nom).or_insert(valeur);
    }
}

fn lire<Pret: serde::de::DeserializeOwned>(liste: &str) -> Vec<Pret> {
    serde_json::from_str(liste).unwrap_or_default()
}
