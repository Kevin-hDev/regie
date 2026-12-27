//! La boîte à outils : un fichier choisi, un fichier neuf à côté. L'original ne bouge jamais.
mod alleger;
mod conduire;
mod convertir;
mod examiner;
mod fabriquer;
mod faire;
mod noms;
mod registre;
mod taille;
mod vertical;

pub(crate) use examiner::examiner;
pub(crate) use noms::origine;
pub(crate) use registre::Outils;

use regie_langues::dit;
use crate::cibles::{self, Choisi};
use crate::erreurs::refus;
use crate::programmes::arrete;
use crate::{cache, Regie};
use regie_formats::{Cible, CodeErreur, Erreur, EtatTravail, FormatFichier, Genre, GenreTravail, Mesures, Outil, Transformation, Travail};
use registre::{Entree, Fin};
use std::sync::mpsc;
use std::sync::Arc;

fn pas_un_media(nom: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, &dit!("« {nom} » : la boîte à outils prend des vidéos, des sons et des images."))
}

/// Un .mp4 sans image n'est qu'un son.
fn genre_reel(genre: Genre, mesures: &Mesures) -> Genre {
    if genre == Genre::Video && mesures.codec_video.is_none() { Genre::Son } else { genre }
}

fn verifier_le_genre(choisi: &Choisi, outil: Outil) -> Result<(), Erreur> {
    use FormatFichier::{Jpg, M4a, Mp3, Png, Wav};
    let (pris, sorte) = match choisi.genre {
        Genre::Video => (!matches!(outil, Outil::Convertir { vers: Jpg | Png }), dit!("les vidéos")),
        Genre::Son => (matches!(outil, Outil::Alleger { .. } | Outil::Volume { .. } | Outil::Convertir { vers: Mp3 | Wav | M4a }), dit!("les sons")),
        Genre::Image => (matches!(outil, Outil::Convertir { vers: Jpg | Png }), dit!("les images")),
        _ => return Err(pas_un_media(&choisi.nom)),
    };
    pris.then_some(()).ok_or_else(|| refus(CodeErreur::DemandeInvalide, &dit!("« {} » : cet outil ne prend pas {sorte}.", choisi.nom)))
}

/// Tout est vérifié avant le premier travail : un fichier refusé n'en laisse partir aucun.
pub(crate) fn transformer(regie: &Regie, fichiers: &[Cible], outil: Outil) -> Result<Vec<Travail>, Erreur> {
    let choisis = fichiers.iter().map(|c| cibles::ouvrir(regie, c)).collect::<Result<Vec<_>, _>>()?;
    choisis.iter().try_for_each(|c| verifier_le_genre(c, outil))?;
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    regie.travaux.place_pour(choisis.len())?;
    choisis.into_iter().zip(fichiers).map(|(choisi, cible)| lancer(regie, choisi, cible.clone(), outil)).collect()
}

fn lancer(regie: &Regie, choisi: Choisi, fichier: Cible, outil: Outil) -> Result<Travail, Erreur> {
    let cle = cache::cle(&format!("transformation {outil:?}"), &choisi.chemin, choisi.trace.octets, choisi.trace.modifie);
    let contexte = faire::Contexte::de(regie);
    let outils = Arc::clone(&regie.outils);
    let (nom, octets) = (choisi.nom.clone(), choisi.trace.octets);
    // Le travail attend que son entrée soit notée : très court, il finirait avant elle. Aucun verrou n'est tenu autour de
    // `lancer`, qui annonce aux écrans, et une oreille peut rappeler Régie.
    let (noter, note) = mpsc::channel();
    let travail = regie.travaux.lancer(GenreTravail::Transformation, None, Some(cle), move |suivi| {
        let id = note.recv().map_err(|_| arrete())?;
        let rendu = faire::faire(&contexte, choisi, outil, suivi);
        let (etat, ouvrage, rendu) = match rendu {
            Ok(ouvrage) => (EtatTravail::Fini { adresse: None }, Some(ouvrage), Ok(None)),
            Err(e) if e.code == CodeErreur::Arrete => (EtatTravail::Arrete, None, Err(e)),
            Err(e) => (EtatTravail::Echec { message: e.message.clone() }, None, Err(e)),
        };
        contexte.outils.finir(&id, Fin { etat, ouvrage });
        rendu
    })?;
    let entree = Entree { travail: travail.id.clone(), fichier, nom, octets, outil, fin: None };
    outils.noter(entree, &regie.travaux.liste());
    // La même demande déjà en route : ce travail-ci n'existe pas, et personne n'écoute.
    drop(noter.send(travail.id.clone()));
    Ok(travail)
}

pub(crate) fn lister(regie: &Regie) -> Vec<Transformation> {
    regie.outils.lister(&regie.travaux.liste())
}
