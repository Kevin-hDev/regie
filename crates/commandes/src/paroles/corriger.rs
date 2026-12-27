//! Récrire une phrase à la main : les mots inchangés gardent leur instant, les nouveaux se partagent le temps qui reste entre eux.
use regie_langues::dit;
use super::garder::{modifiables, phrase_changee, Geste};
use super::instants::{repartir, separe};
use crate::atelier::Atelier;
use crate::historique::Changement;
use crate::videos::fait;
use regie_formats::{Erreur, Fait, Id, MotDit, Phrase};

pub(crate) fn corriger(atelier: &mut Atelier, video: Id, phrase: &Id, avant: &str, texte: &str) -> Result<Fait, Erreur> {
    atelier.video(&video)?;
    let paroles = modifiables(&atelier.racine, &video)?.ok_or_else(phrase_changee)?;
    let ecoutee_le = paroles.ecoutees_le;
    let (rang, actuelle) = paroles.phrases.into_iter().enumerate().find(|(_, p)| p.id == *phrase).filter(|(_, p)| p.texte() == avant).ok_or_else(phrase_changee)?;
    let voulus: Vec<String> = texte.split(separe).filter(|m| !m.is_empty()).map(Into::into).collect();
    if texte == avant || voulus.join(" ") == avant {
        return Ok(Fait { action: None });
    }
    let (quoi, apres) = match voulus[..] {
        [] => (dit!("Phrase retirée"), None),
        _ => (dit!("Phrase corrigée"), Some(Phrase { mots: aligner(&actuelle, &voulus), corrigee: true, ..actuelle.clone() })),
    };
    fait(atelier, quoi.into(), Some(video.clone()), vec![Changement::Paroles(video, Geste::Phrase { ecoutee_le, rang, avant: Some(actuelle), apres })])
}

/// Sur la plus longue suite de mots commune aux deux textes.
fn aligner(phrase: &Phrase, voulus: &[String]) -> Vec<MotDit> {
    let anciens = &phrase.mots;
    // `communs[i][j]` : la longueur de cette suite entre `anciens[i..]` et `voulus[j..]`. Une phrase tient en mille caractères.
    let mut communs = vec![vec![0_u16; voulus.len() + 1]; anciens.len() + 1];
    for i in (0..anciens.len()).rev() {
        for j in (0..voulus.len()).rev() {
            communs[i][j] = if anciens[i].texte == voulus[j] { communs[i + 1][j + 1] + 1 } else { communs[i + 1][j].max(communs[i][j + 1]) };
        }
    }
    let (mut mots, mut neufs, mut de) = (Vec::with_capacity(voulus.len()), Vec::new(), phrase.debut_s);
    let (mut i, mut j) = (0, 0);
    while j < voulus.len() {
        if i < anciens.len() && anciens[i].texte == voulus[j] {
            mots.extend(repartir(&neufs, de, anciens[i].debut_s));
            neufs.clear();
            mots.push(anciens[i].clone());
            de = anciens[i].fin_s;
            (i, j) = (i + 1, j + 1);
        } else if i < anciens.len() && communs[i + 1][j] >= communs[i][j + 1] {
            i += 1;
        } else {
            neufs.push(voulus[j].clone());
            j += 1;
        }
    }
    mots.extend(repartir(&neufs, de, phrase.fin_s));
    mots
}
