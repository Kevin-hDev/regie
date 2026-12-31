//! Revenir à une sauvegarde. L'état d'avant est sauvegardé, puis le retour est noté ; après, coupé n'importe où, il se refait en entier.
use super::copier::{fichiers, pareils, remplacer};
use super::ranger::{lire_nom, liste, relatif, trier};
use super::{commencer, dans_l_exemple, finir, ouvert, tour};
use crate::atelier::{lire_fiche_atelier, PRINCIPAL};
use crate::auteur::auteur;
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::demarrage::demarrage;
use crate::ecriture::{effacer, jusqu_au_disque};
use crate::erreurs::{disque, ranger_plus_tard, refus, remettre, trop_recent};
use crate::etat::Etat;
use crate::fiches::{ids, Rangee};
use crate::reconnaitre::compose;
use crate::reglages::ecrire_reglages;
use crate::Regie;
use regie_formats::bornes::{ATELIER_OCTETS, MONTAGE_OCTETS};
use regie_formats::{Auteur, Automation, CodeErreur, Demarrage, Element, Erreur, Evenement, Fiche, Id, Idee, MotifSauvegarde, Question, ReglagesOrdinateur, RetourEnCours, RetourParIa, VERSION_ATELIER, VERSION_MONTAGE};
use regie_langues::dit;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn revenir(regie: &Regie, vers: &str) -> Result<Demarrage, Erreur> {
    let _tour = tour(regie);
    let donnees = &regie.lieux.donnees;
    let atelier = ouvert(&mut *regie.etat()?, donnees)?.ok_or_else(dans_l_exemple)?;
    sans_travail(regie)?;
    let dossier = morceau(donnees, &relatif(&atelier.id), Sorte::Dossier)?;
    let voulus = entiere(&dossier, vers, &atelier.id)?;
    // L'atelier aussi : remplacé, ce qu'une version plus récente y a écrit ne pourrait plus revenir avec celle-ci.
    versions_connues(&dossier.join(vers))?;
    versions_connues(&atelier.racine)?;
    voulus.iter().try_for_each(|chemin| morceau(&atelier.racine, chemin, Sorte::Fichier).map(drop))?;
    let commencee = commencer(donnees, &atelier)?;
    // Tenu jusqu'au bout : ce qui s'écrirait entre la sauvegarde et le retour ne serait ni dans l'une ni dans l'autre.
    let etat = &mut *regie.etat()?;
    sans_travail(regie)?;
    let avant = finir(etat, donnees, &atelier, commencee, MotifSauvegarde::Retour)?;
    let retour = Some(RetourEnCours { atelier: atelier.id, vers: vers.into(), avant: avant.clone() });
    noter_reglages(etat, donnees, ReglagesOrdinateur { retour, ..etat.reglages.clone() })?;
    let empeche = reprendre(etat, donnees)?;
    // Une IA qui revient sans cesse remplirait le disque. Celles de l'utilisateur se trient à la sauvegarde suivante.
    if auteur() == Auteur::Ia {
        ranger_plus_tard(trier(&dossier, etat.reglages.preferences.sauvegardes_gardees, &avant));
    }
    if let Some(panne) = empeche {
        return Err(panne);
    }
    demarrage(etat, &regie.lieux, &regie.version_appli)
}

/// Finit un retour noté, depuis le début. Rien s'il n'y en a pas, ou s'il est celui d'un autre atelier.
/// Rend ce qui a empêché d'aller au bout, quand c'est l'état d'avant qui a repris sa place.
pub(crate) fn reprendre(etat: &mut Etat, donnees: &Path) -> Result<Option<Erreur>, Erreur> {
    let Some(note) = etat.reglages.retour.clone() else { return Ok(None) };
    let Some(atelier) = etat.atelier.as_mut().filter(|atelier| atelier.fiche.id == note.atelier) else { return Ok(None) };
    let dossier = morceau(donnees, &relatif(&note.atelier), Sorte::Dossier)?;
    // Ce que l'état d'avant a gardé peut s'effacer. Le reste, ajouté depuis la coupure par un autre ordinateur, ne reviendrait jamais.
    let gardes: BTreeSet<_> = if liste(&dossier)?.contains(&note.avant) {
        fichiers(&dossier.join(&note.avant))?.keys().map(|chemin| compose(chemin).into_owned()).collect()
    } else {
        BTreeSet::new()
    };
    let mut faite = None;
    let mut empeche = None;
    for nom in [&note.vers, &note.avant] {
        let voulus = match entiere(&dossier, nom, &note.atelier) {
            Ok(voulus) => voulus,
            Err(panne) if panne.code == CodeErreur::Disque || panne == trop_recent() => return Err(panne),
            // Disparue ou abîmée depuis la coupure : l'état d'avant, plutôt qu'un mélange des deux.
            Err(_) => continue,
        };
        if let Err(panne) = remettre_en_place(&dossier.join(nom), &voulus, &atelier.racine, |de_trop| *nom == note.avant || gardes.contains(de_trop)) {
            // Un fichier verrouillé le restera : sans ce demi-tour, plus aucune action ne passerait. Le disque absent, lui, refuse les deux.
            if *nom == note.avant || empeche.is_some() {
                return Err(panne);
            }
            empeche = Some(panne);
            continue;
        }
        // La mémoire d'abord : la note partie, plus rien ne dirait qu'elle est en retard.
        atelier.relire()?;
        faite = Some(nom);
        break;
    }
    if faite.is_none() {
        // Plus rien à remettre : garder la note empêcherait d'ouvrir Régie pour toujours.
        remettre(ErrorKind::NotFound);
    }
    let mut reglages = ReglagesOrdinateur { retour: None, ..etat.reglages.clone() };
    if let Some((le, MotifSauvegarde::RetourIa)) = lire_nom(&note.avant).filter(|_| faite == Some(&note.vers)) {
        reglages.retour_ia = Some(RetourParIa { atelier: note.atelier, le });
    }
    noter_reglages(etat, donnees, reglages)?;
    etat.annonces.extend([Evenement::Atelier, Evenement::Videos { videos: None }]);
    Ok(empeche)
}

pub(super) fn noter_reglages(etat: &mut Etat, donnees: &Path, reglages: ReglagesOrdinateur) -> Result<(), Erreur> {
    ecrire_reglages(donnees, &reglages)?;
    etat.reglages = reglages;
    Ok(())
}

fn sans_travail(regie: &Regie) -> Result<(), Erreur> {
    if regie.travaux.en_cours() {
        return Err(refus(CodeErreur::Occupe, dit!("Un travail est en cours dans le dossier de Régie. Attends qu'il finisse, ou arrête-le, puis recommence.")));
    }
    Ok(())
}

/// Ce que contient une sauvegarde de cet atelier, si elle est dans la liste et si son fichier principal se lit.
fn entiere(dossier: &Path, nom: &str, atelier: &Id) -> Result<BTreeSet<String>, Erreur> {
    if !liste(dossier)?.iter().any(|faite| faite == nom) {
        return Err(refus(CodeErreur::Introuvable, dit!("Cette sauvegarde n'existe pas. Choisis-en une dans la liste.")));
    }
    let abimee = || refus(CodeErreur::FichierIllisible, dit!("Cette sauvegarde est abîmée : Régie ne peut pas y revenir. Choisis-en une autre dans la liste."));
    let sauvegarde = dossier.join(nom);
    let dedans = fichiers(&sauvegarde)?;
    if !dedans.contains_key(PRINCIPAL) {
        return Err(abimee());
    }
    match lire_fiche_atelier(&sauvegarde) {
        Ok(fiche) if fiche.id == *atelier => Ok(dedans.into_keys().collect()),
        Err(panne) if panne.code == CodeErreur::Disque || panne == trop_recent() => Err(panne),
        _ => Err(abimee()),
    }
}

/// Une fiche plus récente que cette version se lit parfois, à moitié, et ne s'écrit plus.
fn versions_connues(racine: &Path) -> Result<(), Erreur> {
    fn de<T: Rangee>() -> (&'static str, u32, u64) {
        (T::DOSSIER, T::VERSION, T::OCTETS)
    }
    let mut a_lire = vec![(PRINCIPAL.to_owned(), VERSION_ATELIER, ATELIER_OCTETS)];
    for (dossier, version, octets) in [de::<Fiche>(), de::<Element>(), de::<Idee>(), de::<Question>(), de::<Automation>(), ("montages", VERSION_MONTAGE, MONTAGE_OCTETS)] {
        a_lire.extend(ids(racine, dossier, ".json")?.into_iter().map(|id| (format!("{dossier}/{id}.json"), version, octets)));
    }
    for (chemin, version, octets) in a_lire {
        let lu = match lire_morceau(racine, &chemin, octets) {
            // Trop gros : illisible, comme ce qui n'est pas du JSON. Régie le montre déjà ainsi.
            Err(panne) if panne.code == CodeErreur::FichierIllisible => None,
            lu => lu?,
        };
        let ecrite = lu.and_then(|octets| serde_json::from_slice::<serde_json::Value>(&octets).ok()?.get("version")?.as_u64());
        if ecrite.is_some_and(|ecrite| ecrite > version.into()) {
            return Err(trop_recent());
        }
    }
    Ok(())
}

/// Remplace chaque fichier, puis retire ce que la sauvegarde n'a pas, s'il est `effacable`.
fn remettre_en_place(sauvegarde: &Path, voulus: &BTreeSet<String>, racine: &Path, effacable: impl Fn(&str) -> bool) -> Result<(), Erreur> {
    let mut dernier = None;
    for chemin in voulus {
        let (neuf, place) = (sauvegarde.join(chemin), morceau(racine, chemin, Sorte::Fichier)?);
        match remplacer(&neuf, &place) {
            // Verrouillé, mais déjà comme il doit être.
            Err(panne) if panne.kind() == ErrorKind::PermissionDenied && pareils(&neuf, &place).is_ok_and(|pareils| pareils) => {}
            pose => dernier = Some(pose.map_err(disque)?),
        }
    }
    // Un disque exFAT rend les accents décomposés : comparés tels quels, un fichier remis à l'instant passerait pour de trop.
    let remis: BTreeSet<_> = voulus.iter().map(|chemin| compose(chemin)).collect();
    let en_trop = |chemin: &&String| {
        let compose = compose(chemin);
        !remis.contains(&compose) && effacable(&compose)
    };
    for de_trop in fichiers(racine)?.keys().filter(en_trop) {
        effacer(&morceau(racine, de_trop, Sorte::Fichier)?).map_err(disque)?;
    }
    // La note ne partira qu'une fois tout sur le disque.
    dernier.map_or(Ok(()), |fichier| jusqu_au_disque(&fichier).map_err(disque))
}
