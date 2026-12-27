//! Ce qu'on peut dire d'un fichier avant de lui appliquer un outil.
use super::alleger::{annonce, FORT, LEGER, MOYEN};
use super::conduire::illisible;
use super::faire::Source;
use super::{genre_reel, pas_un_media, taille};
use crate::cibles::{self, Choisi};
use crate::medias::{mesurer, taille_vue};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{Cible, Erreur, FichierExamine, Genre, GenreTravail, PoidsPossibles};

pub(crate) fn examiner(regie: &Regie, cible: &Cible) -> Result<FichierExamine, Erreur> {
    let choisi = cibles::ouvrir(regie, cible)?;
    if !matches!(choisi.genre, Genre::Video | Genre::Son | Genre::Image) {
        return Err(pas_un_media(&choisi.nom));
    }
    // Quelqu'un regarde l'écran : un lot de mesures en route ne le fait pas attendre.
    regie.travaux.sans_attendre(GenreTravail::Mesurer, |suivi| regarder(regie, &choisi, suivi))
}

fn regarder(regie: &Regie, choisi: &Choisi, suivi: &Suivi<'_>) -> Result<FichierExamine, Erreur> {
    let medias = &regie.medias;
    let programmes = &medias.programmes;
    let mesures = if choisi.genre == Genre::Image { None } else { Some(mesurer(programmes, &choisi.chemin, suivi.arret).map_err(|e| e.dire(illisible()))?) };
    let a_une_image = mesures.as_ref().is_none_or(|m| m.codec_video.is_some());
    let vue = a_une_image.then(|| taille_vue(programmes, &choisi.chemin, suivi.arret)).transpose().map_err(|e| e.dire(illisible()))?;
    let duree_s = mesures.as_ref().map(|m| m.duree_s);
    let genre = mesures.as_ref().map_or(choisi.genre, |m| genre_reel(choisi.genre, m));
    let affiche = vue.and_then(|_| {
        let tiree = medias.affiche_de(&choisi.chemin, choisi.trace, choisi.genre, duree_s.unwrap_or(0.0), suivi.arret);
        tiree.inspect_err(|e| suivi.noter("affiche_ratee", format!("{e:?}"))).ok()
    });
    let son = mesures.as_ref().is_some_and(|m| m.codec_son.is_some());
    let poids = mesures.map(|mesures| {
        let source = Source { mesures, vue };
        let octets = choisi.trace.octets;
        PoidsPossibles { leger: annonce(&source, &LEGER, octets), moyen: annonce(&source, &MOYEN, octets), fort: annonce(&source, &FORT, octets), minimum: taille::minimum(&source) }
    });
    let (largeur, hauteur) = vue.map_or((None, None), |(l, h)| (Some(l), Some(h)));
    Ok(FichierExamine { nom: choisi.nom.clone(), genre, octets: choisi.trace.octets, duree_s, largeur, hauteur, son, affiche, poids })
}
