//! Ce que whisper a écrit, en phrases. Il coupe entre deux jetons au milieu d'une lettre de plusieurs octets : son fichier n'est
//! alors plus de l'UTF-8. Les mots se lisent donc dans le texte entier du segment, et les jetons ne donnent que leurs instants.
use super::instants::{etaler, morceler, ranger};
use crate::horloge::nouvel_id;
use regie_formats::bornes::{INSTANT_MAX_S, PHRASE_CARACTERES};
use regie_formats::{Langue, MotDit, Phrase};
use serde::de::{Deserializer, Error, Visitor};
use serde::Deserialize;
use std::fmt;
use std::ops::Range;

/// Une phrase inventée déborde parfois un peu du silence où elle est née.
const DEBORD_S: f64 = 0.1;

pub(crate) struct Entendu {
    pub phrases: Vec<Phrase>,
    /// `None` : personne ne parle, ou une langue que Régie ne propose pas.
    pub langue: Option<Langue>,
}

/// Un texte tel quel, valable ou non.
struct Octets(Vec<u8>);

impl<'de> Deserialize<'de> for Octets {
    fn deserialize<D: Deserializer<'de>>(lecteur: D) -> Result<Self, D::Error> {
        struct Tels;
        impl Visitor<'_> for Tels {
            type Value = Octets;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("un texte")
            }

            fn visit_bytes<E: Error>(self, octets: &[u8]) -> Result<Octets, E> {
                Ok(Octets(octets.to_vec()))
            }
        }
        lecteur.deserialize_bytes(Tels)
    }
}

#[derive(Deserialize)]
struct Resultat {
    result: Reconnue,
    transcription: Vec<Segment>,
}

#[derive(Deserialize)]
struct Reconnue {
    language: Octets,
}

#[derive(Deserialize)]
struct Segment {
    offsets: Instants,
    text: Octets,
    #[serde(default)]
    tokens: Vec<Jeton>,
}

/// En millisecondes.
#[derive(Clone, Copy, Deserialize)]
struct Instants {
    from: i64,
    to: i64,
}

#[derive(Deserialize)]
struct Jeton {
    text: Octets,
    offsets: Option<Instants>,
}

/// `None` : ce n'est pas ce que whisper écrit.
pub(crate) fn lire(octets: &[u8], silences: &[Range<f64>], duree_s: f64) -> Option<Entendu> {
    let resultat: Resultat = serde_json::from_slice(octets).ok()?;
    let a_sa_place = |ms: i64| (ms as f64 / 1000.0).clamp(0.0, duree_s.clamp(0.0, INSTANT_MAX_S));
    let phrases: Vec<Phrase> = resultat.transcription.iter().flat_map(|s| s.phrases(silences, a_sa_place)).collect();
    let langue = std::str::from_utf8(&resultat.result.language.0).ok().and_then(Langue::du_code).filter(|_| !phrases.is_empty());
    Some(Entendu { phrases, langue })
}

impl Segment {
    /// Une seule, sauf s'il est trop long. Aucune si personne n'a parlé.
    fn phrases(&self, silences: &[Range<f64>], a_sa_place: impl Fn(i64) -> f64) -> Vec<Phrase> {
        let (debut_s, fin_s) = (a_sa_place(self.offsets.from), a_sa_place(self.offsets.to));
        if silences.iter().any(|s| s.start - DEBORD_S <= debut_s && fin_s <= s.end + DEBORD_S) {
            return Vec::new();
        }
        let mots = self.mots(a_sa_place);
        if !mots.iter().any(|m| m.texte.chars().any(char::is_alphanumeric)) {
            return Vec::new();
        }
        // whisper commence souvent une phrase dans le silence qui la précède, et la finit dans celui qui la suit.
        let debut_s = silences.iter().find(|s| s.contains(&debut_s)).map_or(debut_s, |s| s.end.min(fin_s));
        let fin_s = silences.iter().find(|s| s.contains(&fin_s)).map_or(fin_s, |s| s.start.max(debut_s));
        let mut entiere = Phrase { id: nouvel_id(), debut_s, fin_s, mots, corrigee: false };
        ranger(&mut entiere);
        etaler(&mut entiere.mots);
        decouper(entiere)
    }

    fn mots(&self, a_sa_place: impl Fn(i64) -> f64) -> Vec<MotDit> {
        // Où finit chaque jeton dans le texte du segment, qui est fait d'eux bout à bout, et ses instants.
        let (mut ou, mut jetons) = (0, Vec::with_capacity(self.tokens.len()));
        for jeton in self.tokens.iter().filter(|j| !j.text.0.starts_with(b"[_")) {
            ou += jeton.text.0.len();
            if let Some(instants) = jeton.offsets {
                jetons.push((ou, instants));
            }
        }
        let instants = |ou: usize| jetons.get(jetons.partition_point(|(fin, _)| *fin <= ou)).or(jetons.last()).map_or(self.offsets, |(_, i)| *i);
        let mut mots: Vec<(Range<usize>, String)> = Vec::new();
        let (mut ici, mut ouvert) = (0, false);
        for bout in self.text.0.utf8_chunks() {
            for (rang, c) in bout.valid().char_indices() {
                let place = ici + rang..ici + rang + c.len_utf8();
                if c.is_whitespace() || c.is_control() {
                    ouvert = false;
                } else if c != char::REPLACEMENT_CHARACTER {
                    match mots.last_mut().filter(|_| ouvert) {
                        Some((etendue, texte)) => {
                            etendue.end = place.end;
                            texte.push(c);
                        }
                        None => mots.push((place, c.into())),
                    }
                    ouvert = true;
                }
            }
            ici += bout.valid().len() + bout.invalid().len();
        }
        mots.into_iter().map(|(etendue, texte)| MotDit { debut_s: a_sa_place(instants(etendue.start).from), fin_s: a_sa_place(instants(etendue.end - 1).to), texte }).collect()
    }
}

fn decouper(entiere: Phrase) -> Vec<Phrase> {
    let mots = entiere.mots.into_iter().flat_map(|m| morceler(m, PHRASE_CARACTERES));
    let (mut phrases, mut pris): (Vec<Phrase>, usize) = (Vec::new(), 0);
    for mot in mots {
        let longueur = mot.texte.chars().count() + 1;
        match phrases.last_mut().filter(|_| pris + longueur <= PHRASE_CARACTERES + 1) {
            Some(phrase) => {
                phrase.fin_s = mot.fin_s;
                phrase.mots.push(mot);
                pris += longueur;
            }
            None => {
                phrases.push(Phrase { id: nouvel_id(), debut_s: mot.debut_s, fin_s: mot.fin_s, mots: vec![mot], corrigee: false });
                pris = longueur;
            }
        }
    }
    phrases
}
