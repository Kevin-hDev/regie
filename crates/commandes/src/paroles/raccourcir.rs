//! Des phrases entendues aux sous-titres d'un montage : une ligne courte à la fois, ses mots avec elle.
use super::instants::{morceler, repartir};
use super::sous_titres::{finit, longueur, signe, FIN_DE_PHRASE, PONCTUATION};
use crate::horloge::nouvel_id;
use regie_formats::{MotDit, Phrase};

/// Le plus long d'un sous-titre, en caractères : une ligne dans une vidéo verticale.
const CARACTERES: usize = 32;
/// Celui qui parle s'arrête : la suite attend qu'il reprenne.
const SILENCE_S: f64 = 0.4;

pub(crate) fn raccourcir(phrases: Vec<Phrase>) -> Vec<Phrase> {
    phrases.into_iter().flat_map(en_lignes).collect()
}

fn en_lignes(phrase: Phrase) -> Vec<Phrase> {
    let Phrase { debut_s, fin_s, mut mots, .. } = phrase;
    if mots.iter().all(|m| m.fin_s <= m.debut_s) {
        // Sans un seul instant pour ses mots, il reste celui de la phrase.
        mots = repartir(&mots.into_iter().map(|m| m.texte).collect::<Vec<_>>(), debut_s, fin_s);
    }
    let mots: Vec<MotDit> = mots.into_iter().flat_map(|m| morceler(m, CARACTERES)).collect();
    let d_un_trait = |avant: &MotDit, apres: &MotDit| signe(apres) || apres.debut_s - avant.fin_s < SILENCE_S && !finit(avant, &FIN_DE_PHRASE);
    let lignes = mots.chunk_by(d_un_trait).flat_map(couper);
    let phrases = lignes.filter_map(|ligne| Some(Phrase { id: nouvel_id(), debut_s: ligne.first()?.debut_s, fin_s: ligne.last()?.fin_s, mots: ligne.to_vec(), corrigee: false }));
    // Un sous-titre sans durée ne se voit pas, et le montage le refuse.
    phrases.filter(|p| p.debut_s < p.fin_s).collect()
}

/// À la dernière ponctuation qui remplit au moins la moitié de la ligne, sinon au dernier espace qui tient. Un « ! » écrit à part
/// reste avec son mot, tant que la ligne le permet.
fn couper(mut mots: &[MotDit]) -> Vec<&[MotDit]> {
    let large = |mots: &[MotDit]| mots.iter().map(|m| longueur(m) + 1).sum::<usize>() - 1;
    let mut lignes = Vec::new();
    while large(mots) > CARACTERES {
        let tiennent = || (1..mots.len()).take_while(|&n| large(&mots[..n]) <= CARACTERES);
        let entre_deux_mots = || tiennent().filter(|&n| !signe(&mots[n]));
        let au_signe = entre_deux_mots().filter(|&n| finit(&mots[n - 1], &PONCTUATION) && large(&mots[..n]) >= CARACTERES / 2).last();
        let (ligne, suite) = mots.split_at(au_signe.or_else(|| entre_deux_mots().last()).or_else(|| tiennent().last()).unwrap_or(1));
        lignes.push(ligne);
        mots = suite;
    }
    lignes.push(mots);
    lignes
}
