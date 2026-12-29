//! Les sous-titres du montage dans un fichier `.srt`, à côté de la vidéo exportée et sous son nom : les lecteurs les trouvent seuls.
use crate::erreurs::{disque, refus};
use crate::fabriques::{self, encore_la, EnCours};
use crate::montages::sous_titres::phrases_vues;
use crate::paroles::en_sous_titres;
use regie_formats::{CodeErreur, Erreur, FormatSousTitres, Montage, Phrase};
use regie_langues::dit;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Un silence plus court ne fait pas clignoter l'écran : le sous-titre reste jusqu'au suivant.
const SILENCE_S: f64 = 0.5;

/// Rien s'il n'y a aucun sous-titre.
pub(super) fn texte(montage: &Montage, ligne: u8) -> Option<String> {
    let phrases = sans_clignoter(montage);
    (!phrases.is_empty()).then(|| en_sous_titres(&phrases, FormatSousTitres::Srt, ligne))
}

/// Ne remplace que l'une des versions `connues`, écrites par Régie. Une place prise ne donne pas de numéro : sous un autre nom
/// que la vidéo, aucun lecteur ne le trouverait.
pub(super) fn poser(video: &Path, texte: &str, connues: &[String]) -> Result<(), Erreur> {
    a_cote(&video.with_extension("srt"), texte, connues)
        .map_err(|raison| refus(raison.code, &dit!("La vidéo est exportée, mais pas le fichier de ses sous-titres. {}", raison.message)))
}

fn a_cote(place: &Path, texte: &str, connues: &[String]) -> Result<(), Erreur> {
    let (Some(dossier), Some(nom)) = (place.parent(), place.file_name()) else { return Err(disque(ErrorKind::InvalidInput.into())) };
    let en_cours = EnCours::nouveau(dossier).map_err(disque)?;
    std::fs::write(en_cours.chemin(), texte).map_err(disque)?;
    // Un arrêt demandé maintenant vient trop tard : la vidéo est déjà exportée.
    let ancienne = encore_la(place, connues, &AtomicBool::new(false))?;
    match fabriques::poser(en_cours.chemin(), place, ancienne).map_err(disque)? {
        Some(_) => Ok(()),
        None => Err(refus(CodeErreur::DemandeInvalide, &dit!("Il y a déjà un fichier « {} » à toi à côté de cette vidéo. Renomme-le, puis recommence.", nom.to_string_lossy()))),
    }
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
