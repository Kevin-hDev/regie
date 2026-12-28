//! Le travail d'un fichier : le mesurer, choisir la recette, écrire, dire ce qui a été fait.
use regie_langues::dit;
use super::conduire::{conduire, illisible, verifier_les_points};
use super::fabriquer::fabriquer;
use super::{alleger, convertir, noms, registre::Outils, taille, vertical};
use crate::cibles::Choisi;
use crate::erreurs::{disque, refus};
use crate::etat::Etat;
use crate::medias::{couleurs_ordinaires, mesurer, pcm_par_s, taille_vue, Medias};
use crate::pose::regler_le_volume;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{Allegement, CodeErreur, Erreur, FormatFichier, Genre, Mesures, Outil, Ouvrage, Rangement};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Ce qu'un travail emporte de Régie, dans son propre fil.
pub(super) struct Contexte {
    pub etat: Arc<Mutex<Etat>>,
    pub donnees: PathBuf,
    pub medias: Arc<Medias>,
    pub outils: Arc<Outils>,
}

impl Contexte {
    pub(super) fn de(regie: &Regie) -> Self {
        Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), medias: Arc::clone(&regie.medias), outils: Arc::clone(&regie.outils) }
    }
}

/// Ce qu'on sait du fichier de départ.
pub(super) struct Source {
    pub mesures: Mesures,
    /// Telle qu'elle se voit ; rien pour un son.
    pub vue: Option<(u32, u32)>,
}

/// Une recette : les arguments, de quoi vérifier la place qu'il faut, et où arrêter FFmpeg.
pub(super) struct Recette {
    pub arguments: Vec<String>,
    pub besoin: u64,
    pub octets_max: u64,
}

pub(super) fn faire(contexte: &Contexte, mut choisi: Choisi, outil: Outil, suivi: &Suivi<'_>) -> Result<(Ouvrage, PathBuf), Erreur> {
    let programmes = &contexte.medias.programmes;
    let souche = choisi.chemin.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let (chemin, rangement) = if choisi.genre == Genre::Image {
        convertir::image(contexte, &choisi, outil, &noms::nom(&souche, outil, choisi.genre), suivi)?
    } else {
        let mesures = mesurer(programmes, &choisi.chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
        let vue = mesures.codec_video.as_ref().map(|_| taille_vue(programmes, &choisi.chemin, suivi.arret)).transpose().map_err(|e| e.dire(illisible()))?;
        vue.map_or(Ok(()), verifier_les_points)?;
        let genre = super::genre_reel(choisi.genre, &mesures);
        if genre != choisi.genre {
            choisi.genre = genre;
            super::verifier_le_genre(&choisi, outil)?;
        }
        let choisi = &choisi;
        let nom = noms::nom(&souche, outil, choisi.genre);
        let source = Source { mesures, vue };
        match outil {
            Outil::Alleger { comment: Allegement::Taille { octets } } => taille::alleger(contexte, choisi, &source, &nom, octets, suivi)?,
            Outil::Alleger { comment } => ecrire(contexte, choisi, &source, &nom, alleger::recette(choisi, &source, comment)?, Some(choisi.trace.octets), suivi)?,
            Outil::Convertir { vers } => {
                let ordinaires = couleurs_ordinaires(programmes, &choisi.chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
                let pcm = if vers == FormatFichier::Wav && source.mesures.codec_son.is_some() { pcm_par_s(programmes, &choisi.chemin, suivi.arret).map_err(|e| e.dire(illisible()))? } else { 0.0 };
                ecrire(contexte, choisi, &source, &nom, convertir::recette(choisi, &source, vers, ordinaires, pcm)?, None, suivi)?
            }
            Outil::Vertical { cadrage } => ecrire(contexte, choisi, &source, &nom, vertical::recette(choisi, &source, cadrage)?, None, suivi)?,
            Outil::Volume { lufs } => {
                let besoin = choisi.trace.octets;
                fabriquer(contexte, choisi, &nom, besoin, |sortie| regler_le_volume(programmes, &choisi.chemin, lufs, &contexte.medias.cache.dossier, sortie, suivi).map(drop))?
            }
        }
    };
    let ouvrage = decrire(&chemin, rangement)?;
    Ok((ouvrage, chemin))
}

/// `sous` : le fichier n'est gardé que s'il pèse moins que ça.
fn ecrire(contexte: &Contexte, choisi: &Choisi, source: &Source, nom: &str, recette: Recette, sous: Option<u64>, suivi: &Suivi<'_>) -> Result<(PathBuf, Rangement), Erreur> {
    fabriquer(contexte, choisi, nom, recette.besoin, |sortie| {
        let ouvrage = super::conduire::Ouvrage { entree: &choisi.chemin, arguments: &recette.arguments, sortie, duree_s: Some(source.mesures.duree_s), octets_max: recette.octets_max };
        conduire(&contexte.medias.programmes, &ouvrage, suivi)?;
        let pese = sortie.metadata().map_err(disque)?.len();
        if sous.is_some_and(|sous| pese >= sous) {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier est déjà aussi léger que possible à cette qualité. Rien n'a été fabriqué.")));
        }
        Ok(())
    })
}

fn decrire(chemin: &Path, rangement: Rangement) -> Result<Ouvrage, Erreur> {
    let octets = chemin.metadata().map_err(disque)?.len();
    let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
    Ok(Ouvrage { genre: crate::reconnaitre::genre(chemin), nom, octets, rangement })
}
