//! Le dossier des sauvegardes d'un atelier : lesquelles y sont, le nom de la suivante, celles qui partent.
use crate::ecriture::{est_temporaire, nom_a_cote, pas};
use crate::erreurs::disque;
use crate::fiches::noms;
use crate::horloge::{date, millis, relue};
use regie_formats::bornes::SAUVEGARDES;
use regie_formats::{lire_nom_sauvegarde, Erreur, Id, MotifSauvegarde};
use std::fs;
use std::path::Path;

pub(super) const DOSSIER: &str = "sauvegardes";

pub(super) fn relatif(atelier: &Id) -> String {
    format!("{DOSSIER}/{atelier}")
}

/// Quand, et pourquoi. L'heure universelle : celle d'ici recule d'une heure en octobre, et l'ordre des noms serait faux.
pub(super) fn lire_nom(nom: &str) -> Option<(String, MotifSauvegarde)> {
    let (instant, motif) = lire_nom_sauvegarde(nom)?;
    let (jour, heure) = instant.split_once('T')?;
    Some((relue(&format!("{jour}T{}Z", heure.replace('-', ":")))?, motif))
}

/// La plus récente d'abord. Celles qu'on voit sont entières : le nom ne vient qu'à la fin.
pub(super) fn liste(dossier: &Path) -> Result<Vec<String>, Erreur> {
    let vraie = |nom: &String| lire_nom(nom).is_some() && dossier.join(nom).symlink_metadata().is_ok_and(|infos| infos.is_dir());
    Ok(noms(dossier)?.into_iter().rev().filter(vraie).collect())
}

/// Deux dans la même seconde : la suivante prend celle d'après.
pub(super) fn nom_libre(faites: &[String], motif: MotifSauvegarde) -> String {
    let mut instant = millis();
    loop {
        let debut = date(instant).trim_end_matches('Z').replace(':', "-");
        if !faites.iter().any(|nom| nom.starts_with(&debut)) {
            return format!("{debut}-{}", motif.nom());
        }
        instant += 1000;
    }
}

/// `gardees` de chaque motif : toutes ensemble, quelques « Sauvegarder maintenant » chasseraient les jours passés, ou l'état d'avant un retour.
/// Une sauvegarde d'une IA ne trie que celles de son motif : la limite a pu baisser, et c'est à l'utilisateur d'y perdre les autres.
/// Une IA peut revenir dix fois dans la journée. La première copie d'avant porte ce que l'utilisateur avait fait, les suivantes ce que l'IA vient de faire :
/// on garde donc aussi la première de chaque jour, sur les derniers jours où elle est revenue.
pub(super) fn trier(dossier: &Path, gardees: u8, neuve: &str) -> Result<(), Erreur> {
    // Datée d'après la neuve, elle vient d'une horloge déréglée : elle part d'abord, et jamais la neuve.
    let (passees, futures): (Vec<_>, Vec<_>) = liste(dossier)?.into_iter().partition(|nom| nom.as_str() <= neuve);
    let seul = lire_nom(neuve).map(|(_, motif)| motif).filter(|motif| matches!(motif, MotifSauvegarde::Ia | MotifSauvegarde::RetourIa));
    for motif in MotifSauvegarde::TOUS.into_iter().filter(|motif| seul.is_none_or(|seul| seul == *motif)) {
        let du_motif = |noms: &&String| lire_nom(noms).is_some_and(|(_, m)| m == motif);
        let justes: Vec<_> = passees.iter().filter(du_motif).collect();
        let (gardees, jours) = if motif == MotifSauvegarde::RetourIa { (gardees.max(SAUVEGARDES), SAUVEGARDES) } else { (gardees, 0) };
        let premiere_du_jour = |(i, nom): &(usize, &&String)| justes.get(i + 1).is_none_or(|avant| avant.get(..10) != nom.get(..10));
        let premieres: Vec<_> = justes.iter().enumerate().filter(premiere_du_jour).map(|(_, nom)| *nom).take(jours.into()).collect();
        let de_trop = justes.iter().copied().chain(futures.iter().filter(du_motif)).skip(gardees.into());
        for vieille in de_trop.filter(|nom| !premieres.contains(nom)) {
            // Son nom d'abord : coupé pendant qu'elle s'efface, il en resterait une moitié qui passerait pour entière.
            let a_cote = nom_a_cote(dossier);
            pas().and_then(|()| fs::rename(dossier.join(vieille), &a_cote)).map_err(disque)?;
            pas().and_then(|()| fs::remove_dir_all(&a_cote)).map_err(disque)?;
        }
    }
    Ok(())
}

/// Ce qu'une copie ou un tri coupés ont laissé. Personne d'autre n'écrit ici : le verrou de l'atelier est à nous.
pub(super) fn effacer_les_restes(dossier: &Path) -> Result<(), Erreur> {
    for entree in fs::read_dir(dossier).map_err(disque)? {
        let entree = entree.map_err(disque)?;
        if est_temporaire(&entree.file_name().to_string_lossy()) {
            fs::remove_dir_all(entree.path()).map_err(disque)?;
        }
    }
    Ok(())
}
