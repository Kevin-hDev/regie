//! Les sous-titres du montage dans un fichier `.srt`, à côté de la vidéo exportée et sous son nom : les lecteurs les trouvent seuls.
use crate::ecriture;
use crate::erreurs::{disque, refus};
use crate::montages::sous_titres::phrases_vues;
use crate::paroles::en_sous_titres;
use regie_formats::{CodeErreur, Erreur, FormatSousTitres, Montage, Phrase};
use regie_langues::dit;
use std::path::Path;

/// Un silence plus court ne fait pas clignoter l'écran : le sous-titre reste jusqu'au suivant.
const SILENCE_S: f64 = 0.5;

/// Rien s'il n'y a aucun sous-titre. Celui de la version d'avant est remplacé, comme elle.
pub(super) fn ecrire(montage: &Montage, video: &Path, ligne: u8) -> Result<(), Erreur> {
    let phrases = sans_clignoter(montage);
    if phrases.is_empty() {
        return Ok(());
    }
    ecriture::ecrire(&video.with_extension("srt"), en_sous_titres(&phrases, FormatSousTitres::Srt, ligne).as_bytes())
        .map_err(|panne| refus(CodeErreur::Disque, &dit!("La vidéo est exportée, mais pas le fichier de ses sous-titres. {}", disque(panne).message)))
}

fn sans_clignoter(montage: &Montage) -> Vec<Phrase> {
    let mut phrases: Vec<Phrase> = phrases_vues(montage).into_iter().map(|v| Phrase { id: v.id, debut_s: v.debut_s, fin_s: v.fin_s, mots: v.mots, corrigee: false }).collect();
    let debuts: Vec<f64> = phrases.iter().skip(1).map(|p| p.debut_s).collect();
    for (phrase, suivante_s) in phrases.iter_mut().zip(debuts) {
        if suivante_s > phrase.fin_s && suivante_s - phrase.fin_s < SILENCE_S {
            phrase.fin_s = suivante_s;
            // L'écriture finit un sous-titre avec son dernier mot.
            if let Some(mot) = phrase.mots.last_mut() {
                mot.fin_s = suivante_s;
            }
        }
    }
    phrases
}
