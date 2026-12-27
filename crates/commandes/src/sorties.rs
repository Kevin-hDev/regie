//! Quand une vidéo sort, et ce qu'elle y fait. Tout vient de l'utilisateur, et tout est dans la fiche de la vidéo.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::erreurs::refus;
use crate::horloge::{date, millis, nouvel_id, relue};
use crate::videos::changer;
use regie_formats::bornes::RELEVES_MAX;
use regie_formats::{Chiffres, CodeErreur, Erreur, Fait, Fiche, Id, LigneChiffres, Releve, Reseau, Sortie};
use std::collections::{BTreeMap, BTreeSet};

/// L'horloge de cet ordinateur peut retarder un peu sur celle qui a donné la date.
const TOLERANCE_MS: u64 = 60_000;

/// Les deux s'écrivent de la même façon : l'ordre des textes est celui du temps.
fn futur(le: &str) -> bool {
    *le > *date(millis() + TOLERANCE_MS)
}

fn invalide(message: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, message)
}

fn releve_introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Ce relevé n'est plus là."))
}

/// Les relevés du plus ancien au plus récent, et aucune sortie vide.
pub(crate) fn ranger(fiche: &mut Fiche) {
    fiche.sorties.values_mut().for_each(|s| s.releves.sort_by(|a, b| a.le.cmp(&b.le)));
    fiche.sorties.retain(|_, sortie| *sortie != Sortie::default());
}

/// L'ordre des relevés tient à la façon d'écrire leur date, et une date impossible arrêterait les écrans.
pub(crate) fn reparer(fiche: &mut Fiche) {
    let id = &fiche.id;
    let dater = |le: &str| {
        let bonne = relue(le);
        if bonne.is_none() {
            eprintln!("Date impossible écartée d'une fiche : {id:?}");
        }
        bonne
    };
    for sortie in fiche.sorties.values_mut() {
        sortie.prevue_le = sortie.prevue_le.as_deref().and_then(dater);
        sortie.sortie_le = sortie.sortie_le.as_deref().and_then(dater);
        sortie.releves.retain_mut(|releve| dater(&releve.le).map(|le| releve.le = le).is_some());
    }
    ranger(fiche);
}

fn changer_les_sorties(atelier: &mut Atelier, video: &Id, quoi: &str, changement: impl FnOnce(&mut Fiche) -> Result<(), Erreur>) -> Result<Fait, Erreur> {
    changer(atelier, video, quoi, |fiche| changement(fiche).map(|()| ranger(fiche)))
}

pub(crate) fn planifier(atelier: &mut Atelier, video: &Id, reseaux: BTreeSet<Reseau>, le: Option<String>) -> Result<Fait, Erreur> {
    let quoi = if le.is_some() { dit!("Sortie prévue") } else { dit!("Sortie retirée du calendrier") };
    changer_les_sorties(atelier, video, quoi, |fiche| {
        if reseaux.iter().filter_map(|r| fiche.sorties.get(r)).any(|s| s.sortie_le.is_some()) {
            return Err(invalide(dit!("Cette vidéo est déjà en ligne sur l'un de ces réseaux. Corrige plutôt sa date de sortie.")));
        }
        for reseau in reseaux {
            fiche.sorties.entry(reseau).or_default().prevue_le.clone_from(&le);
        }
        Ok(())
    })
}

pub(crate) fn constater(atelier: &mut Atelier, video: &Id, le: Option<String>, liens: BTreeMap<Reseau, String>) -> Result<Fait, Erreur> {
    let quoi = if le.is_some() { dit!("Mise en ligne notée") } else { dit!("Mise en ligne retirée") };
    changer_les_sorties(atelier, video, quoi, |fiche| {
        if le.as_deref().is_some_and(futur) {
            return Err(invalide(dit!("Cette date n'est pas encore passée. Note-la comme une sortie prévue.")));
        }
        for (reseau, lien) in liens {
            let sortie = fiche.sorties.entry(reseau).or_default();
            if le.is_none() && !sortie.releves.is_empty() {
                return Err(invalide(dit!("Des chiffres sont notés pour cette sortie. Retire-les d'abord.")));
            }
            (sortie.sortie_le, sortie.lien) = (le.clone(), lien);
        }
        Ok(())
    })
}

pub(crate) fn noter_chiffres(atelier: &mut Atelier, video: &Id, reseau: Reseau, releve: Option<Id>, le: String, chiffres: Chiffres) -> Result<Fait, Erreur> {
    let quoi = if releve.is_some() { dit!("Chiffres corrigés") } else { dit!("Chiffres notés") };
    changer_les_sorties(atelier, video, quoi, |fiche| {
        let en_ligne = fiche.sorties.get_mut(&reseau).filter(|s| s.sortie_le.is_some());
        let releves = &mut en_ligne.ok_or_else(|| invalide(dit!("Dis d'abord que la vidéo est en ligne sur ce réseau.")))?.releves;
        if futur(&le) {
            return Err(invalide(dit!("Ce relevé est daté dans le futur. Vérifie sa date.")));
        }
        match releve {
            Some(id) => {
                let corrige = releves.iter_mut().find(|r| r.id == id).ok_or_else(releve_introuvable)?;
                (corrige.le, corrige.chiffres, corrige.par) = (le, chiffres, auteur());
            }
            None if releves.len() >= RELEVES_MAX => return Err(refus(CodeErreur::Plein, &dit!("Cette sortie a déjà {RELEVES_MAX} relevés. Retires-en, puis recommence."))),
            None => releves.push(Releve { id: nouvel_id(), le, chiffres, par: auteur() }),
        }
        Ok(())
    })
}

pub(crate) fn retirer_chiffres(atelier: &mut Atelier, video: &Id, reseau: Reseau, releve: &Id) -> Result<Fait, Erreur> {
    changer_les_sorties(atelier, video, dit!("Chiffres retirés"), |fiche| {
        let releves = &mut fiche.sorties.get_mut(&reseau).ok_or_else(releve_introuvable)?.releves;
        let rang = releves.iter().position(|r| r.id == *releve).ok_or_else(releve_introuvable)?;
        releves.remove(rang);
        Ok(())
    })
}

/// Toutes les sorties en ligne, la plus récente d'abord.
pub(crate) fn chiffres(atelier: &Atelier) -> Vec<LigneChiffres> {
    let ligne = |video: &Id, reseau: Reseau, sortie: &Sortie| {
        let chiffres = sortie.releves.iter().fold(Chiffres::default(), |anciens, releve| releve.chiffres.completes(anciens));
        Some(LigneChiffres { video: video.clone(), reseau, sortie_le: sortie.sortie_le.clone()?, chiffres, dernier: sortie.releves.last().cloned(), releves: sortie.releves.len() as u32 })
    };
    let mut lignes: Vec<_> = atelier.fiches.par_id.values().flat_map(|f| f.sorties.iter().filter_map(|(r, s)| ligne(&f.id, *r, s))).collect();
    lignes.sort_by(|a, b| b.sortie_le.cmp(&a.sortie_le));
    lignes
}
