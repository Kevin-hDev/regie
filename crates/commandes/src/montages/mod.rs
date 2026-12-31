//! Le montage d'une vidéo : le créer, le montrer, le changer, le reprendre. Son fichier et la règle de ce qui bouge sont à côté.
mod ajouter;
mod apporter;
mod cadence;
mod changer;
mod copies;
mod demeler;
mod dessus;
mod entendre;
pub(crate) mod export;
mod prets;
pub(crate) mod prise;
mod garder;
pub(crate) mod livre;
mod ia;
mod monter;
mod nommer;
mod paroles;
mod poser;
mod reprendre;
mod retrouver;
mod son_apporte;
mod sons;
mod sortir;
mod sous_titres;
mod temps;
mod volume;
mod voix;
mod vue;

pub(crate) use ajouter::ajouter;
pub(crate) use copies::preparer;
pub(crate) use entendre::ecrire_les_sous_titres;
pub(crate) use garder::{chemin, en_texte, modifiables, trace};
pub(crate) use monter::monter;
pub(crate) use paroles::{phrases_du_montage, voir_les_paroles};
pub(crate) use reprendre::reprendre;
pub(crate) use sortir::{est_sortie, sortir};
pub(crate) use retrouver::{a_remplacer, dans, noter, retrouver, Monte};
pub(crate) use vue::voir;
pub(crate) use ia::{pour_l_ia, PourIa, Lu};
pub(crate) use sous_titres::{phrases_vues, PhraseVue};
#[cfg(test)]
pub(crate) use {changer::appliquer, copies::{lisible, Lisible}, sons::sons_des_plans, voix::{parlantes, passages, Parle}, volume::recouper};

use crate::atelier::Atelier;
use crate::erreurs::{change_ailleurs, refus};
use crate::fiches::ids;
use crate::historique::{inscrire, Changement, Entree};
use garder::{lire, DOSSIER};
use regie_formats::{ChangementMontage, CodeErreur, Erreur, Fond, FormatMontage, Genre, GesteMontage, Id, MediaMontage, Montage, MontageChange, OrigineMedia, Proportions, Rayon, SousTitres, VERSION_MONTAGE};
use regie_langues::dit;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Ce que la liste des vidéos, le ménage et la bibliothèque ont besoin d'en savoir à chaque passage.
pub(crate) enum MontageResume {
    Lu {
        medias: Vec<MediaMontage>,
        trace: String,
        #[cfg_attr(not(test), expect(dead_code, reason = "aucun écran ne la lit encore"))]
        duree_s: f64,
    },
    Illisible,
}

impl MontageResume {
    /// Vide pour un montage illisible.
    pub(crate) fn trace(&self) -> &str {
        if let Self::Lu { trace, .. } = self { trace } else { "" }
    }
}

/// `None` : la vidéo n'a pas de montage.
pub(crate) fn resumer(racine: &Path, video: &Id) -> Option<MontageResume> {
    let lu = lire(racine, video).and_then(|montage| montage.map(|m| Ok(MontageResume::Lu { trace: trace(&m)?, duree_s: m.duree_s(), medias: m.medias })).transpose());
    lu.unwrap_or(Some(MontageResume::Illisible))
}

/// Un montage abîmé n'empêche pas d'ouvrir le dossier de Régie.
pub(crate) fn charger(racine: &Path) -> Result<BTreeMap<Id, MontageResume>, Erreur> {
    Ok(ids(racine, DOSSIER, ".json")?.into_iter().filter_map(|video| resumer(racine, &video).map(|resume| (video, resume))).collect())
}

/// Celui d'une vidéo neuve : rien n'y est encore posé.
pub(crate) fn vide(video: Id) -> Montage {
    let format = FormatMontage { proportions: Proportions::Vertical, images_par_s: 30, fond: Fond::Noir };
    Montage { version: VERSION_MONTAGE, video, revision: 0, format, plans_muets: false, medias: Vec::new(), plans: Vec::new(), pistes: Vec::new(), dessus: Vec::new(), sous_titres: SousTitres::default(), modifie_le: String::new() }
}

fn sans_montage() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette vidéo n'a pas de montage. Commence par « Monter »."))
}

pub(crate) fn changer(atelier: &mut Atelier, video: &Id, revision: u64, geste: GesteMontage, aimant: bool, changements: &[ChangementMontage]) -> Result<MontageChange, Erreur> {
    atelier.video(video)?;
    let mut avant = modifiables(&atelier.racine, video)?.ok_or_else(sans_montage)?;
    if avant.revision != revision {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Ce montage a changé entre-temps. Relis-le, puis recommence.")));
    }
    let trace_d_avant = trace(&avant)?;
    // Un son s'ajoute par son seul identifiant : le montage doit d'abord connaître son fichier. Ceux qui ne servent pas repartent.
    let connus: BTreeSet<Id> = avant.medias.iter().map(|m| m.id.clone()).collect();
    let poses: BTreeSet<&Id> = changements.iter().filter_map(|c| if let ChangementMontage::PoserSon { son, .. } = c { Some(&son.morceau) } else { None }).collect();
    for id in poses.into_iter().filter(|id| !connus.contains(id) && atelier.elements.par_id.contains_key(id)) {
        avant.medias.push(de_la_bibliotheque(atelier, id)?);
    }
    let apres = changer::appliquer(&avant, aimant, changements)?;
    if trace(&apres)? == trace_d_avant {
        return Ok(MontageChange { action: None, revision, modifie_le: avant.modifie_le });
    }
    let entree = Entree::nouvelle(nommer::nommer(&avant, geste, changements), Some(video.clone()), Vec::new());
    let action = inscrire(atelier, entree, vec![Changement::Montage(video.clone(), Some(Box::new(apres)))])?;
    let ecrit = lire(&atelier.racine, video)?.ok_or_else(change_ailleurs)?;
    Ok(MontageChange { action, revision: ecrit.revision, modifie_le: ecrit.modifie_le })
}

/// Le fichier d'un son de la bibliothèque, tel que le montage le garde.
fn de_la_bibliotheque(atelier: &Atelier, id: &Id) -> Result<MediaMontage, Erreur> {
    let element = atelier.elements.par_id.get(id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce morceau n'est plus dans la bibliothèque. Ajoute-le de nouveau, puis recommence.")))?;
    if element.rayon == Rayon::Image {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Une image ne s'écoute pas. Choisis une musique, un bruitage ou une voix.")));
    }
    let mesures = element.mesures.clone().ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Régie ne connaît pas la durée de ce son. Retire-le de la bibliothèque, ajoute-le de nouveau, puis recommence.")))?;
    Ok(MediaMontage { id: id.clone(), origine: OrigineMedia::Bibliotheque {}, nom: element.titre.clone(), genre: Genre::Son, mesures })
}
