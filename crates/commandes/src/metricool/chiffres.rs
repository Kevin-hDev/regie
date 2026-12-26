//! Les tableaux de chiffres de Metricool, une ligne par vidéo en ligne.
use super::lecture::{court, incomplet, Publications, TITRE_CARACTERES};
use super::liens::{numero, propre};
use super::rapprochement::meme_moment;
use crate::horloge::relue;
use regie_formats::bornes::{CHIFFRE_MAX, INSTANT_MAX_S, PUBLICATIONS_MAX, PUBLICATION_CARACTERES};
use regie_formats::{Chiffres, Erreur, EtatPublication, PublicationLue, PublicationReseau, Reseau};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// Un réseau dont Metricool donne les chiffres vidéo par vidéo.
pub(super) struct Tableau {
    reseau: Reseau,
    /// Son nom dans les réglages d'une marque.
    pub branche: &'static str,
    pub date: &'static str,
    pub lien: &'static str,
    pub texte: &'static str,
    pub mesures: &'static [(&'static str, Mesure)],
}

#[derive(Clone, Copy)]
pub(super) enum Mesure {
    Vues,
    Jaime,
    Commentaires,
    Partages,
    Enregistrements,
    TempsMoyen,
    PartisAvant3,
}

use Mesure::*;
pub(super) const TABLEAUX: [Tableau; 3] = [
    Tableau { reseau: Reseau::Instagram, branche: "instagramData", date: "IGRE02", lien: "IGRE06", texte: "IGRE03", mesures: &[("IGRE23", Vues), ("IGRE10", Jaime), ("IGRE07", Commentaires), ("IGRE21", Partages), ("IGRE12", Enregistrements), ("IGRE24", TempsMoyen), ("IGRE30", PartisAvant3)] },
    Tableau { reseau: Reseau::Tiktok, branche: "tiktokData", date: "TKPO02", lien: "TKPO03", texte: "TKPO05", mesures: &[("TKPO07", Vues), ("TKPO08", Jaime), ("TKPO09", Commentaires), ("TKPO10", Partages), ("TKPO23", Enregistrements), ("TKPO15", TempsMoyen)] },
    Tableau { reseau: Reseau::Youtube, branche: "youtubeData", date: "YTVV02", lien: "YTVV05", texte: "YTVV17", mesures: &[("YTVV06", Vues), ("YTVV09", Jaime), ("YTVV11", Commentaires), ("YTVV12", Partages), ("YTVV08", TempsMoyen)] },
];

pub(super) type ParLien = HashMap<(Reseau, String), String>;

pub(super) fn par_lien(publications: &Publications) -> ParLien {
    let liens = publications.iter().flat_map(|(cle, p)| p.reseaux.iter().filter_map(move |(reseau, r)| Some(((*reseau, numero(*reseau, &r.lien)?), cle.clone()))));
    liens.collect()
}

pub(super) fn noter(tableau: &Tableau, reponse: &Value, publications: &mut Publications, par_lien: &mut ParLien) -> Result<(), Erreur> {
    let colonnes: Vec<&str> = reponse.pointer("/headers/0/columns").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let lignes = reponse.get("rows").and_then(Value::as_array).ok_or_else(incomplet)?;
    let rang = |nom: &str| colonnes.iter().position(|c| *c == nom);
    // Sans date ou sans lien, les lignes se liraient de travers.
    if !lignes.is_empty() && (rang(tableau.date).is_none() || rang(tableau.lien).is_none()) {
        return Err(incomplet());
    }
    for ligne in lignes.iter().take(PUBLICATIONS_MAX) {
        let case = |nom: &str| ligne.get(rang(nom)?);
        let texte = |nom: &str| case(nom).and_then(Value::as_str).unwrap_or_default();
        let lien = propre(texte(tableau.lien));
        let (Some(numero), Some(le)) = (numero(tableau.reseau, &lien), le_quatorze(texte(tableau.date))) else { continue };
        let mut chiffres = Chiffres::default();
        for (nom, mesure) in tableau.mesures {
            if let Some(valeur) = case(nom).and_then(nombre) {
                mesure.poser(&mut chiffres, valeur);
            }
        }
        let cle = match par_lien.get(&(tableau.reseau, numero.clone())) {
            Some(cle) => cle.clone(),
            None => sans_lien(tableau.reseau, &le, publications).unwrap_or_else(|| format!("{}-{numero}", tableau.branche.trim_end_matches("Data"))),
        };
        par_lien.insert((tableau.reseau, numero), cle.clone());
        let publication = publications.entry(cle).or_insert_with(|| seule(tableau.reseau, le, texte(tableau.texte)));
        let ici = publication.reseaux.entry(tableau.reseau).or_insert(PublicationReseau { etat: EtatPublication::EnLigne, lien: String::new(), chiffres: None });
        if ici.lien.is_empty() {
            ici.lien = lien;
        }
        ici.chiffres = (chiffres != Chiffres::default()).then_some(chiffres);
    }
    Ok(())
}

/// Metricool l'a mise en ligne sans dire son lien : la seule sortie de ce réseau à cette heure-là.
fn sans_lien(reseau: Reseau, le: &str, publications: &Publications) -> Option<String> {
    let mut proches = publications.iter().filter(|(_, p)| meme_moment(&p.le, le) && p.reseaux.get(&reseau).is_some_and(|r| r.etat == EtatPublication::EnLigne && r.lien.is_empty()));
    let (cle, _) = proches.next()?;
    proches.next().is_none().then(|| cle.clone())
}

/// Sortie sans passer par Metricool. YouTube donne un titre, les autres un texte.
fn seule(reseau: Reseau, le: String, brut: &str) -> PublicationLue {
    let (titre, texte) = if reseau == Reseau::Youtube { (court(brut, TITRE_CARACTERES), String::new()) } else { (String::new(), court(brut, PUBLICATION_CARACTERES)) };
    PublicationLue { le, titre, texte, reseaux: BTreeMap::new() }
}

/// « 20261225160243 », en temps universel (comparé aux heures de sortie de sept vidéos le 26 décembre 2026).
fn le_quatorze(brut: &str) -> Option<String> {
    if brut.len() != 14 || !brut.bytes().all(|o| o.is_ascii_digit()) {
        return None;
    }
    let deux = |de: usize| brut.get(de..de + 2);
    relue(&format!("{}-{}-{}T{}:{}:{}Z", brut.get(..4)?, deux(4)?, deux(6)?, deux(8)?, deux(10)?, deux(12)?))
}

/// Metricool écrit ses nombres en texte, et null quand il n'a pas la mesure.
fn nombre(case: &Value) -> Option<f64> {
    case.as_f64().or_else(|| case.as_str()?.trim().parse().ok()).filter(|n| n.is_finite() && *n >= 0.0)
}

impl Mesure {
    /// Une valeur impossible reste « pas notée ».
    fn poser(self, chiffres: &mut Chiffres, valeur: f64) {
        let entier = (valeur <= CHIFFRE_MAX as f64).then_some(valeur.round() as u64);
        match self {
            Vues => chiffres.vues = entier,
            Jaime => chiffres.jaime = entier,
            Commentaires => chiffres.commentaires = entier,
            Partages => chiffres.partages = entier,
            Enregistrements => chiffres.enregistrements = entier,
            TempsMoyen => chiffres.temps_moyen_s = (valeur <= INSTANT_MAX_S).then_some((valeur * 10.0).round() / 10.0),
            PartisAvant3 => chiffres.partis_avant_3_s = (valeur <= 100.0).then_some((valeur * 10.0).round() / 10.0),
        }
    }
}
