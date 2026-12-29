//! Un montage qui ne se lit plus : celui de la dernière sauvegarde reprend sa place. Le fichier abîmé reste à côté : quelqu'un saura
//! peut-être en tirer quelque chose.
use super::garder::{chemin, en_texte, ouvrir, Lecture, DOSSIER};
use super::{resumer, sans_montage};
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::ecriture::ecrire;
use crate::erreurs::{change_ailleurs, disque, refus, trop_recent};
use crate::etat::Etat;
use crate::horloge::{id_date, maintenant, millis};
use crate::{sauvegardes, Regie};
use regie_formats::bornes::MONTAGE_OCTETS;
use regie_formats::{CodeErreur, Erreur, Evenement, Fait, Id, Montage, VERSION_ATELIER, VERSION_MONTAGE};
use regie_langues::dit;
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
    let donnees = &regie.lieux.donnees;
    let etat = &mut *regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    atelier.video(&video)?;
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    match ouvrir(&atelier.racine, &video)? {
        Lecture::Illisible => {}
        Lecture::Aucun => return Err(sans_montage()),
        // Il se lit : il n'y a rien à reprendre.
        Lecture::Lu(_) => return Ok(Fait { action: None }),
        Lecture::TropRecent => return Err(trop_recent()),
    }
    let sauve = la_derniere_lisible(etat, donnees, &video)?;
    let (_, sauve) = sauve.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Aucune sauvegarde n'a ce montage en bon état. Le fichier abîmé n'a pas bougé.")))?;
    let atelier = etat.atelier(donnees)?;
    mettre_de_cote(&atelier.racine, &video)?;
    // Une page ou une IA a pu lire celui d'avant : ce numéro, plus grand que tous les siens, l'oblige à relire.
    let montage = Montage { revision: millis(), modifie_le: maintenant(), ..sauve };
    ecrire(&morceau(&atelier.racine, &chemin(&video), Sorte::Fichier)?, en_texte(&montage)?.as_bytes()).map_err(disque)?;
    atelier.montages.extend(resumer(&atelier.racine, &video).map(|resume| (video.clone(), resume)));
    etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
    Ok(Fait { action: None })
}

fn mettre_de_cote(racine: &Path, video: &Id) -> Result<(), Erreur> {
    let abime = lire_morceau(racine, &chemin(video), MONTAGE_OCTETS)?.ok_or_else(change_ailleurs)?;
    let a_cote = format!("{DOSSIER}/{video}.illisible");
    // Celui d'une fois d'avant reste aussi.
    let libre = lire_morceau(racine, &a_cote, MONTAGE_OCTETS)?.is_none_or(|deja| deja == abime);
    let a_cote = if libre { a_cote } else { format!("{DOSSIER}/{video}-{}.illisible", id_date()) };
    ecrire(&morceau(racine, &a_cote, Sorte::Fichier)?, &abime).map_err(disque)
}
