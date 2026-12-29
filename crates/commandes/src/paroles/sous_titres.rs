//! Des phrases aux sous-titres : assez courts pour se lire, assez longs pour en avoir le temps, jamais deux à la fois.
use super::instants::morceler;
use regie_formats::bornes::{SOUS_TITRE_LIGNES, SOUS_TITRE_MAX_S, SOUS_TITRE_MIN_S};
use regie_formats::{FormatSousTitres, MotDit, Phrase};

/// Celui qui parle s'arrête : un sous-titre qui passerait par-dessus dirait la suite avant lui.
const PAUSE_S: f64 = 0.5;
/// Plus court, un sous-titre passe sans être vu.
const LISIBLE_S: f64 = 0.3;
pub(super) const FIN_DE_PHRASE: [char; 4] = ['.', '!', '?', '…'];
pub(super) const PONCTUATION: [char; 9] = ['.', '!', '?', '…', ',', ';', ':', '»', ')'];

struct SousTitre {
    debut_s: f64,
    fin_s: f64,
    lignes: Vec<String>,
}

/// `ligne` : le plus long d'une ligne, en caractères.
pub(crate) fn ecrire(phrases: &[Phrase], format: FormatSousTitres, ligne: u8) -> String {
    let titres = minuter(phrases, ligne.into());
    let un = |(rang, titre): (usize, &SousTitre)| {
        let (de, a, lignes) = (instant(titre.debut_s, format), instant(titre.fin_s, format), titre.lignes.join("\n"));
        let lignes = if format == FormatSousTitres::Vtt { lignes.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") } else { lignes };
        format!("{}\n{de} --> {a}\n{lignes}\n\n", rang + 1)
    };
    let tete = if format == FormatSousTitres::Vtt { "WEBVTT\n\n" } else { "" };
    std::iter::once(tete.to_owned()).chain(titres.iter().enumerate().map(un)).collect()
}

fn instant(instant_s: f64, format: FormatSousTitres) -> String {
    let ms = (instant_s.max(0.0) * 1000.0).round() as u64;
    let virgule = if format == FormatSousTitres::Srt { ',' } else { '.' };
    format!("{:02}:{:02}:{:02}{virgule}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Tenus au moins `SOUS_TITRE_MIN_S` si le suivant en laisse le temps, et l'un après l'autre même si deux phrases se recouvrent.
fn minuter(phrases: &[Phrase], ligne: usize) -> Vec<SousTitre> {
    let mut titres: Vec<SousTitre> = phrases.iter().flat_map(|phrase| decouper(phrase, ligne)).collect();
    let mut libre_s: f64 = 0.0;
    for rang in 0..titres.len() {
        let suivant_s = titres.get(rang + 1).map_or(f64::INFINITY, |t| t.debut_s);
        let titre = &mut titres[rang];
        titre.debut_s = titre.debut_s.max(libre_s);
        titre.fin_s = titre.fin_s.clamp(titre.debut_s + SOUS_TITRE_MIN_S, titre.debut_s + SOUS_TITRE_MAX_S);
        // Dits presque au même instant, le suivant attend son tour : aucun des deux ne se perd.
        if suivant_s - titre.debut_s >= LISIBLE_S {
            titre.fin_s = titre.fin_s.min(suivant_s);
        }
        libre_s = titre.fin_s;
    }
    titres
}

fn decouper(phrase: &Phrase, ligne: usize) -> Vec<SousTitre> {
    let mut mots: Vec<MotDit> = Vec::new();
    for mot in phrase.mots.iter().cloned().flat_map(|m| morceler(m, ligne)) {
        // « Bonjour » et « ! » arrivent séparés : le signe n'ouvre pas une ligne.
        match mots.last_mut().filter(|m| signe(&mot) && longueur(m) + 1 + longueur(&mot) <= ligne) {
            Some(avant) => {
                avant.texte = format!("{}\u{a0}{}", avant.texte, mot.texte);
                avant.fin_s = mot.fin_s;
            }
            None => mots.push(mot),
        }
    }
    let mut titres = Vec::new();
    mots.chunk_by(|avant, apres| apres.debut_s - avant.fin_s < PAUSE_S).for_each(|d_un_trait| couper(d_un_trait, ligne, &mut titres));
    titres
}

pub(super) fn longueur(mot: &MotDit) -> usize {
    mot.texte.chars().count()
}

pub(super) fn signe(mot: &MotDit) -> bool {
    mot.texte.chars().all(|c| PONCTUATION.contains(&c))
}

/// Un guillemet fermé juste après n'y change rien.
pub(super) fn finit(mot: &MotDit, signes: &[char]) -> bool {
    mot.texte.trim_end_matches(['"', '»', '\u{a0}']).ends_with(signes)
}

/// En deux, tant que ça ne tient pas : à la fin d'une phrase, sinon à une ponctuation, sinon entre deux mots, au plus près du milieu.
fn couper(mots: &[MotDit], ligne: usize, titres: &mut Vec<SousTitre>) {
    let ([premier, ..], [.., dernier]) = (mots, mots) else { return };
    let lignes = en_lignes(mots, ligne);
    if mots.len() == 1 || lignes.len() <= SOUS_TITRE_LIGNES && dernier.fin_s - premier.debut_s <= SOUS_TITRE_MAX_S {
        titres.push(SousTitre { debut_s: premier.debut_s, fin_s: dernier.fin_s, lignes });
        return;
    }
    let poids = |mots: &[MotDit]| mots.iter().map(longueur).sum::<usize>();
    let finit = |rang: usize, signes: &[char]| finit(&mots[rang - 1], signes);
    let ecart = |rang: &usize| poids(&mots[..*rang]).abs_diff(poids(&mots[*rang..]));
    let au_signe = [&FIN_DE_PHRASE[..], &PONCTUATION[..]].into_iter().find_map(|signes| (1..mots.len()).filter(|rang| finit(*rang, signes)).min_by_key(ecart));
    let ou = au_signe.or_else(|| (1..mots.len()).min_by_key(ecart)).unwrap_or(1);
    couper(&mots[..ou], ligne, titres);
    couper(&mots[ou..], ligne, titres);
}

fn en_lignes(mots: &[MotDit], max: usize) -> Vec<String> {
    let mut lignes: Vec<String> = Vec::new();
    for mot in mots {
        match lignes.last_mut().filter(|l| l.chars().count() + 1 + longueur(mot) <= max) {
            Some(ligne) => {
                ligne.push(' ');
                ligne.push_str(&mot.texte);
            }
            None => lignes.push(mot.texte.clone()),
        }
    }
    lignes
}
