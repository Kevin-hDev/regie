//! Annuler et rétablir : le même geste, qui rend l'état d'avant et garde à sa place celui qu'il vient de défaire.
use super::appliquer::{appliquer, Inscription};
use super::dehors::Dehors;
use super::dossiers::{annulee, lieux, Lieu};
use super::liste::{entree, entrees, passee};
use super::verifier::{annulable, encore_vide, intact, place_libre, Relu};
use super::{Changement, Defaire, Entree};
use crate::atelier::{lire_fiche_atelier, Atelier};
use crate::chemins::lire_morceau;
use crate::couvertures::{self, Version};
use crate::erreurs::{change_ailleurs, ranger_plus_tard, refus, trop_recent};
use crate::etat::Sources;
use crate::fiches::{self, Rangee};
use crate::horloge::id_date;
use crate::paroles::Geste;
use crate::reperes::{empreinte, repere};
use crate::sources::dans_le_nuage;
use crate::textes::versions;
use regie_formats::bornes::{HISTORIQUE_OCTETS, TEXTE_OCTETS};
use regie_formats::{ActionPassee, CodeErreur, Erreur, Fiche, Id, Piece, VERSION_ATELIER};

const CHOISIE: &str = "Tu as choisi cette couverture depuis. Annule d'abord ce choix, puis recommence.";

fn introuvable(phrase: &str) -> Erreur {
    refus(CodeErreur::Introuvable, phrase)
}

fn designee(atelier: &Atelier, action: &Id) -> Result<(Lieu, Entree), Erreur> {
    let lieu = lieux(&atelier.racine, None)?.into_iter().find(|lieu| lieu.id == *action);
    lieu.and_then(|lieu| entree(&atelier.racine, &lieu).map(|e| (lieu, e))).ok_or_else(|| introuvable("Cette action n'est plus dans l'historique."))
}

/// `None` : la plus récente qui ne soit pas déjà annulée.
pub(crate) fn annuler(atelier: &mut Atelier, sources: &Sources, action: Option<Id>) -> Result<ActionPassee, Erreur> {
    let (lieu, entree) = match action {
        Some(action) => designee(atelier, &action)?,
        None => {
            let faites = lieux(&atelier.racine, None)?.into_iter().filter(|lieu| annulee(&atelier.racine, lieu).is_none());
            let derniere = entrees(&atelier.racine, faites, HISTORIQUE_OCTETS).find(|(_, e)| e.annulee.is_none());
            derniere.ok_or_else(|| introuvable("Il n'y a plus rien à annuler."))?
        }
    };
    if entree.annulee.is_some() {
        return Err(introuvable("Cette action est déjà annulée."));
    }
    basculer(atelier, sources, lieu, entree)
}

/// `None` : la dernière annulée.
pub(crate) fn retablir(atelier: &mut Atelier, sources: &Sources, action: Option<Id>) -> Result<ActionPassee, Erreur> {
    let rien = || introuvable("Il n'y a plus rien à rétablir.");
    let (lieu, entree) = match action {
        Some(action) => designee(atelier, &action)?,
        None => {
            let annulees = lieux(&atelier.racine, None)?.into_iter().filter_map(|lieu| Some((annulee(&atelier.racine, &lieu)?, lieu)));
            let (_, lieu) = annulees.max_by(|a, b| a.0.cmp(&b.0)).ok_or_else(rien)?;
            entree(&atelier.racine, &lieu).map(|e| (lieu, e)).ok_or_else(rien)?
        }
    };
    if entree.annulee.is_none() {
        return Err(introuvable("Cette action n'est pas annulée : il n'y a rien à rétablir."));
    }
    basculer(atelier, sources, lieu, entree)
}

/// Ce qu'il faut ranger une fois l'action basculée : la version rendue est redevenue le fichier lui-même.
enum Rendue {
    Texte { video: Id, chemin: String, version: Id },
    Couverture(Id),
}

pub(super) fn basculer(atelier: &mut Atelier, sources: &Sources, lieu: Lieu, mut entree: Entree) -> Result<ActionPassee, Erreur> {
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    if !annulable(atelier, sources, &entree, &mut Relu::rien()) {
        return Err(if entree.defaire.iter().any(|d| choisie_depuis(atelier, d)) { refus(CodeErreur::DemandeInvalide, CHOISIE) } else { change_ailleurs() });
    }
    let relu = &mut Relu::rien();
    let (mut changements, mut couverture, mut dehors, mut inverse, mut rendue) = (Vec::new(), None, Vec::new(), Vec::new(), None);
    // Tout est lu et vérifié avant de noter quoi que ce soit : les fiches et l'atelier reviennent par la même porte que les autres écritures.
    for morceau in std::mem::take(&mut entree.defaire) {
        match morceau {
            Defaire::Fiche { id, avant, .. } => changements.push(Changement::Fiche(id.clone(), rendre(atelier, &id, avant)?)),
            Defaire::Element { id, avant, .. } => changements.push(Changement::Element(id.clone(), rendre(atelier, &id, avant)?)),
            Defaire::Idee { id, avant, .. } => changements.push(Changement::Idee(id.clone(), rendre(atelier, &id, avant)?)),
            Defaire::Atelier { avant, .. } => {
                atelier.fiche = lire_fiche_atelier(&atelier.racine)?;
                changements.push(Changement::Atelier(avant));
            }
            Defaire::Texte { video, chemin, version, apres, mut avant } => {
                avant.push(apres);
                let (cible, actuel) = intact(atelier, sources, &video, &chemin, &avant, relu).ok_or_else(change_ailleurs)?;
                let garde = versions::fichier(&video, &chemin, &version);
                let voulu = empreinte(&lire_morceau(&atelier.racine, &garde, TEXTE_OCTETS as u64)?.ok_or_else(change_ailleurs)?);
                let gardee = versions::garder(atelier, &video, &chemin, &actuel)?;
                let quitte = empreinte(&actuel);
                dehors.push(Dehors { cible, avant: Some(quitte.clone()), apres: Some(voulu.clone()), garde: Some(garde) });
                inverse.push(Defaire::Texte { video: video.clone(), chemin: chemin.clone(), version: gardee, apres: voulu, avant: vec![quitte] });
                rendue = Some(Rendue::Texte { video, chemin, version });
            }
            Defaire::Cree { video, chemin, .. } => {
                let cible = encore_vide(atelier, sources, &video, &chemin, relu).ok_or_else(change_ailleurs)?;
                dehors.push(Dehors { cible, avant: Some(empreinte(b"")), apres: None, garde: None });
                inverse.push(Defaire::Efface { video, chemin });
            }
            Defaire::Efface { video, chemin } => {
                let cible = place_libre(atelier, sources, &video, &chemin).ok_or_else(change_ailleurs)?;
                dehors.push(Dehors { cible, avant: None, apres: Some(empreinte(b"")), garde: None });
                inverse.push(Defaire::Cree { video, chemin, apres: empreinte(b"") });
            }
            Defaire::Paroles { video, avant, .. } => changements.push(Changement::Paroles(video, Geste::Tout(avant))),
            // Ce qui était après devient ce qu'on remplace.
            Defaire::Phrase { video, ecoutee_le, rang, avant, apres } => changements.push(Changement::Paroles(video, Geste::Phrase { ecoutee_le, rang, avant: apres, apres: avant })),
            Defaire::Couverture { video, chemin, avant, apres, devinee } => couverture = Some((video, chemin, avant, apres, devinee)),
        }
    }
    // Après les fiches : la sienne change peut-être aussi dans cette action, et ne s'écrit qu'une fois.
    if let Some((video, chemin, avant, apres, devinee)) = couverture {
        dehors.push(rendre_la_couverture(atelier, sources, &mut changements, (&video, &chemin), [avant.as_ref(), apres.as_ref()], devinee.as_ref())?);
        rendue = Some(Rendue::Couverture(video.clone()));
        inverse.push(Defaire::Couverture { video, chemin, avant: apres, apres: avant, devinee });
    }
    entree.defaire = inverse;
    entree.annulee = entree.annulee.is_none().then(id_date);
    let passee = passee(&entree, true);
    appliquer(atelier, changements, Inscription::Bascule { lieu, entree, dehors })?;
    ranger_plus_tard(match &rendue {
        Some(Rendue::Texte { video, chemin, version }) => versions::borner(atelier, video, chemin, Some(version)),
        Some(Rendue::Couverture(video)) => couvertures::borner(atelier, video, None),
        None => Ok(()),
    });
    Ok(passee)
}

fn choisie_depuis(atelier: &Atelier, morceau: &Defaire) -> bool {
    matches!(morceau, Defaire::Couverture { video, chemin, .. } if atelier.video(video).is_ok_and(|f| couvertures::choisie(f, chemin)))
}

/// La fiche d'avant, avec ce que Régie a trouvé ou fabriqué depuis. La mémoire peut être en retard sur le disque, qui vient d'être vérifié.
fn rendre<T: Rangee>(atelier: &mut Atelier, id: &Id, avant: Option<Box<T>>) -> Result<Option<Box<T>>, Erreur> {
    let actuelle = fiches::lire::<T>(&atelier.racine, id)?;
    T::rangees(atelier).rafraichir(id, actuelle.clone());
    Ok(match (avant, &actuelle) {
        (Some(avant), Some(actuelle)) => Some(Box::new(avant.rendue(actuelle))),
        (avant, _) => avant,
    })
}

fn rendre_la_couverture(atelier: &mut Atelier, sources: &Sources, changements: &mut Vec<Changement>, (video, chemin): (&Id, &str), [voulue, actuelle]: [Option<&Version>; 2], devinee: Option<&Piece>) -> Result<Dehors, Erreur> {
    let sur_disque = fiches::lire::<Fiche>(&atelier.racine, video)?.ok_or_else(change_ailleurs)?;
    atelier.fiches.rafraichir(video, Some(sur_disque.clone()));
    let (cible, octets) = couvertures::remplacable(atelier, sources, video, chemin, [voulue, actuelle], &mut { u64::MAX }).ok_or_else(change_ailleurs)?;
    if let Some(octets) = octets {
        couvertures::garder(&atelier.racine, video, &octets)?;
    }
    // L'entrée peut venir de quelqu'un d'autre, et le fichier avoir changé : il se relit dans la source, ou ne revient pas.
    let devinee = devinee.and_then(|piece| {
        let fichier = sources.fichier(&sur_disque, &piece.chemin).ok()?;
        let infos = fichier.metadata().ok().filter(|m| m.is_file())?;
        let repere = if dans_le_nuage(&infos) { piece.repere.clone() } else { repere(&fichier).ok()? };
        Some(Piece { chemin: piece.chemin.clone(), repere, choisi: false })
    });
    let sa_fiche = |c: &&mut Changement| matches!(c, Changement::Fiche(id, _) if id == video);
    match changements.iter_mut().find(sa_fiche) {
        Some(Changement::Fiche(_, Some(fiche))) => couvertures::noter(&atelier.racine, fiche, voulue, devinee)?,
        Some(_) => return Err(change_ailleurs()),
        None => {
            let mut fiche = Box::new(sur_disque);
            couvertures::noter(&atelier.racine, &mut fiche, voulue, devinee)?;
            changements.push(Changement::Fiche(video.clone(), Some(fiche)));
        }
    }
    let empreinte_de = |v: Option<&Version>| v.map(|v| v.empreinte.clone());
    Ok(Dehors { cible, avant: empreinte_de(actuelle), apres: empreinte_de(voulue), garde: voulue.map(|v| couvertures::chemin(video, &v.empreinte)) })
}
