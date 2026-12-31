//! Les sauvegardes : des copies de « Données de Régie », gardées hors du dossier de Régie, et le retour à l'une d'elles.
mod copier;
mod ranger;
mod revenir;

pub(crate) use revenir::{reprendre, revenir};

use crate::atelier::creer;
use crate::auteur::auteur;
use crate::chemins::{morceau, Sorte};
use crate::erreurs::{change_ailleurs, ranger_plus_tard, refus};
use crate::etat::Etat;
use crate::exemple::y_est;
use crate::horloge::{jour, maintenant};
use crate::Regie;
use copier::{fichiers, Copie};
use revenir::noter_reglages;
use ranger::{effacer_les_restes, lire_nom, liste, nom_libre, relatif, trier, DOSSIER};
use regie_formats::{Auteur, CodeErreur, Erreur, Evenement, Id, MotifSauvegarde, ReglagesOrdinateur, SauvegardeVue, SauvegardesVues};
use regie_langues::dit;
use std::path::{Path, PathBuf};
use std::sync::{MutexGuard, PoisonError};

/// Une copie ou un retour à la fois.
fn tour(regie: &Regie) -> MutexGuard<'_, ()> {
    regie.sauvegardes.lock().unwrap_or_else(PoisonError::into_inner)
}

/// L'atelier dont on parle. Copié d'abord sans tenir `etat`, il peut changer entre-temps.
#[derive(PartialEq)]
struct Ouvert {
    id: Id,
    racine: PathBuf,
}

/// Rien dans l'exemple : il se refait tout seul.
fn ouvert(etat: &mut Etat, donnees: &Path) -> Result<Option<Ouvert>, Erreur> {
    if y_est(etat, donnees) {
        return Ok(None);
    }
    let atelier = etat.atelier(donnees)?;
    Ok(Some(Ouvert { id: atelier.fiche.id.clone(), racine: atelier.racine.clone() }))
}

/// Le nom et le dossier de chacune, la plus récente d'abord. Aucune dans l'exemple.
pub(crate) fn dossiers(etat: &mut Etat, donnees: &Path) -> Result<Vec<(String, PathBuf)>, Erreur> {
    let Some(atelier) = ouvert(etat, donnees)? else { return Ok(Vec::new()) };
    let dossier = morceau(donnees, &relatif(&atelier.id), Sorte::Dossier)?;
    Ok(liste(&dossier)?.into_iter().map(|nom| (nom.clone(), dossier.join(nom))).collect())
}

fn dans_l_exemple() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Tu es dans l'exemple. Quitte-le, puis occupe-toi de tes sauvegardes."))
}

/// Copiée une fois sans tenir `etat`, puis `finir` ne reprend que ce qui a changé, en le tenant : l'utilisateur n'attend pas la copie,
/// et deux fichiers liés sont du même instant.
fn commencer(donnees: &Path, atelier: &Ouvert) -> Result<(Copie, PathBuf), Erreur> {
    let dossier = creer(donnees, &relatif(&atelier.id))?;
    ranger_plus_tard(effacer_les_restes(&dossier));
    let mut copie = Copie::commencer(&atelier.racine, &dossier)?;
    copie.passer()?;
    Ok((copie, dossier))
}

fn finir(etat: &mut Etat, donnees: &Path, atelier: &Ouvert, (mut copie, dossier): (Copie, PathBuf), motif: MotifSauvegarde) -> Result<String, Erreur> {
    if ouvert(etat, donnees)?.as_ref() != Some(atelier) {
        return Err(change_ailleurs());
    }
    copie.passer()?;
    // Celles d'une IA ont leurs places : aussi souvent qu'elle en demande, elle ne chasse que les siennes.
    let motif = match motif {
        MotifSauvegarde::Main if auteur() == Auteur::Ia => MotifSauvegarde::Ia,
        MotifSauvegarde::Retour if auteur() == Auteur::Ia => MotifSauvegarde::RetourIa,
        motif => motif,
    };
    let nom = nom_libre(&liste(&dossier)?, motif);
    copie.finir(&dossier.join(&nom))?;
    etat.sauvegarde_ratee = None;
    etat.annonces.push(Evenement::Sauvegardes);
    Ok(nom)
}

fn faire(regie: &Regie, atelier: &Ouvert, motif: MotifSauvegarde) -> Result<(), Erreur> {
    let donnees = &regie.lieux.donnees;
    let commencee = commencer(donnees, atelier)?;
    let dossier = commencee.1.clone();
    let (nom, gardees) = {
        let etat = &mut *regie.etat()?;
        (finir(etat, donnees, atelier, commencee, motif)?, etat.reglages.preferences.sauvegardes_gardees)
    };
    ranger_plus_tard(trier(&dossier, gardees, &nom));
    Ok(())
}

pub(crate) fn voir(regie: &Regie) -> Result<SauvegardesVues, Erreur> {
    let _tour = tour(regie);
    let donnees = &regie.lieux.donnees;
    let atelier = ouvert(&mut *regie.etat()?, donnees)?;
    let Some(atelier) = atelier else {
        return Ok(SauvegardesVues { sauvegardes: Vec::new(), a_lieu: donnees.join(DOSSIER).display().to_string() });
    };
    let dossier = morceau(donnees, &relatif(&atelier.id), Sorte::Dossier)?;
    let mut sauvegardes = Vec::new();
    for nom in liste(&dossier)? {
        let Some((faite_le, motif)) = lire_nom(&nom) else { continue };
        let octets = fichiers(&dossier.join(&nom))?.values().map(|trace| trace.octets).sum();
        sauvegardes.push(SauvegardeVue { nom, faite_le, motif, octets });
    }
    if auteur() != Auteur::Ia {
        retour_ia_vu(&mut *regie.etat()?, donnees, &atelier.id);
    }
    Ok(SauvegardesVues { sauvegardes, a_lieu: dossier.display().to_string() })
}

/// L'utilisateur a la liste sous les yeux, et l'état d'avant le retour en est : l'Accueil n'a plus à le lui dire.
fn retour_ia_vu(etat: &mut Etat, donnees: &Path, atelier: &Id) {
    if etat.reglages.retour_ia.as_ref().is_some_and(|retour| retour.atelier == *atelier) {
        let reglages = ReglagesOrdinateur { retour_ia: None, ..etat.reglages.clone() };
        ranger_plus_tard(noter_reglages(etat, donnees, reglages));
        etat.annonces.push(Evenement::Sauvegardes);
    }
}

pub(crate) fn sauvegarder(regie: &Regie) -> Result<SauvegardesVues, Erreur> {
    {
        let _tour = tour(regie);
        let atelier = ouvert(&mut *regie.etat()?, &regie.lieux.donnees)?.ok_or_else(dans_l_exemple)?;
        faire(regie, &atelier, MotifSauvegarde::Main)?;
    }
    voir(regie)
}

/// L'utilisateur croit ses notes gardées chaque jour : un échec se montre jusqu'à la prochaine réussite.
pub(crate) fn noter(regie: &Regie, echec: Option<&Erreur>) {
    // Refusé une fois Régie fermée : plus aucun écran ne le lirait.
    let Ok(mut etat) = regie.etat() else { return };
    let message = echec.map(|erreur| erreur.message.clone());
    if etat.sauvegarde_ratee != message {
        etat.sauvegarde_ratee = message;
        etat.annonces.push(Evenement::Sauvegardes);
    }
}

/// Une par jour d'ici. Sans atelier ouvert, ou dans l'exemple : rien.
pub(crate) fn du_jour(regie: &Regie) -> Result<bool, Erreur> {
    let _tour = tour(regie);
    let donnees = &regie.lieux.donnees;
    let atelier = {
        let etat = &mut *regie.etat()?;
        if etat.atelier.is_none() { None } else { ouvert(etat, donnees)? }
    };
    let Some(atelier) = atelier else { return Ok(false) };
    let decalage_s = regie.ordinateur.as_ref().map_or(0, |ordinateur| ordinateur.decalage_s());
    let aujourd_hui = jour(&maintenant(), decalage_s);
    // Celle d'aujourd'hui, et non la dernière : datée de l'an prochain par une horloge déréglée, elle les arrêterait toutes jusque-là.
    let faite = |nom: &String| lire_nom(nom).is_some_and(|(le, motif)| motif == MotifSauvegarde::Jour && jour(&le, decalage_s) == aujourd_hui);
    if liste(&morceau(donnees, &relatif(&atelier.id), Sorte::Dossier)?)?.iter().any(faite) {
        return Ok(false);
    }
    faire(regie, &atelier, MotifSauvegarde::Jour).map(|()| true)
}
