//! Un montage qui ne se lit plus : celui de la dernière sauvegarde reprend sa place, ou il repart de la vidéo. Le fichier abîmé
//! reste à côté : quelqu'un saura peut-être en tirer quelque chose.
use super::garder::{chemin, en_texte, ouvrir, Lecture, DOSSIER};
use super::monter::monter;
use super::{resumer, sans_montage};
use crate::chemins::{morceau, Sorte};
use crate::ecriture::{ecrire, effacer, pas};
use crate::erreurs::{disque, trop_recent};
use crate::etat::Etat;
use crate::horloge::{id_date, maintenant, millis};
use crate::{sauvegardes, Regie};
use regie_formats::{Erreur, Evenement, Fait, Id, Montage, VERSION_ATELIER, VERSION_MONTAGE};
use std::fs;
use std::path::Path;

/// La plus récente des sauvegardes où ce montage se lit, et lui. Les dernières ont pu copier le fichier déjà abîmé.
pub(super) fn la_derniere_lisible(etat: &mut Etat, donnees: &Path, video: &Id) -> Result<Option<(String, Montage)>, Erreur> {
    for (nom, dossier) in sauvegardes::dossiers(etat, donnees)? {
        if let Lecture::Lu(montage) = ouvrir(&dossier, video)? {
            if montage.version <= VERSION_MONTAGE {
                return Ok(Some((nom, *montage)));
            }
        }
    }
    Ok(None)
}

pub(crate) fn reprendre(regie: &Regie, video: Id) -> Result<Fait, Erreur> {
    // Rester bloqué sur un fichier que rien ne lit ne sauverait rien.
    if place_libre(regie, &video)? {
        return monter(regie, video);
    }
    Ok(Fait { action: None })
}

/// Vrai quand aucune sauvegarde ne l'a : le fichier abîmé est à côté, et sa place est libre.
fn place_libre(regie: &Regie, video: &Id) -> Result<bool, Erreur> {
    let donnees = &regie.lieux.donnees;
    let etat = &mut *regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    atelier.video(video)?;
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    match ouvrir(&atelier.racine, video)? {
        Lecture::Illisible => {}
        Lecture::Aucun => return Err(sans_montage()),
        // Il se lit : il n'y a rien à reprendre.
        Lecture::Lu(_) => return Ok(false),
        Lecture::TropRecent => return Err(trop_recent()),
    }
    let sauve = la_derniere_lisible(etat, donnees, video)?;
    let atelier = etat.atelier(donnees)?;
    let place = morceau(&atelier.racine, &chemin(video), Sorte::Fichier)?;
    mettre_de_cote(&atelier.racine, video, &place)?;
    let libre = sauve.is_none();
    match sauve {
        // Une page ou une IA a pu lire celui d'avant : ce numéro, plus grand que tous les siens, l'oblige à relire.
        Some((_, sauve)) => ecrire(&place, en_texte(&Montage { version: VERSION_MONTAGE, revision: millis(), modifie_le: maintenant(), ..sauve })?.as_bytes()).map_err(disque)?,
        None => effacer(&place).map_err(disque)?,
    }
    atelier.montages.remove(video);
    atelier.montages.extend(resumer(&atelier.racine, video).map(|resume| (video.clone(), resume)));
    etat.annonces.push(Evenement::Videos { videos: Some(vec![video.clone()]) });
    Ok(libre)
}

/// Sans le lire : il peut être trop gros pour la mémoire. Il garde aussi sa place, qu'une coupure ne laisse pas vide.
fn mettre_de_cote(racine: &Path, video: &Id, abime: &Path) -> Result<(), Erreur> {
    let nomme = |nom: String| morceau(racine, &format!("{DOSSIER}/{nom}.illisible"), Sorte::Fichier);
    let mut a_cote = nomme(video.to_string())?;
    // Celui d'une fois d'avant reste aussi.
    if a_cote.symlink_metadata().is_ok() {
        a_cote = nomme(format!("{video}-{}", id_date()))?;
    }
    // Un disque exFAT ne connaît pas le second nom d'un même fichier.
    pas().and_then(|()| fs::hard_link(abime, &a_cote).or_else(|_| fs::copy(abime, &a_cote).map(drop))).map_err(disque)
}
