//! Le premier écran : l'atelier s'il est là, sinon quoi proposer.
use crate::atelier::{est_un_atelier, NOM};
use crate::etapes;
use crate::etat::Etat;
use crate::exemple::{y_est, Place};
use crate::fiches::conflits_du_principal;
use crate::sources::{dossier_montre, dossier_sans_projet};
use crate::Lieux;
use regie_formats::{AtelierVu, Demarrage, Erreur, Modele, ModeleVu, SourceVue};
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn vue(etat: &mut Etat, donnees: &Path) -> Result<AtelierVu, Erreur> {
    let (emplacements, exemple) = (etat.reglages.emplacements().clone(), etat.reglages.exemple.is_some());
    let choix = etat.reglages.dossiers_des_nouvelles.clone();
    // Dans l'exemple, rien n'en sort : son choix à lui ne s'y montre pas.
    let sans_projet = dossier_sans_projet(etat.reglages.nouvelles_sans_projet.clone().filter(|_| !exemple));
    let atelier = etat.atelier(donnees)?;
    let mut sources: Vec<SourceVue> = atelier.fiche.sources.iter().map(|s| {
        let lieu = emplacements.get(&s.id).cloned();
        let presente = lieu.as_ref().is_some_and(|l| Path::new(l).is_dir());
        let videos = atelier.fiches.par_id.values().filter(|f| f.source == s.id).count() as u32;
        let nouvelles = dossier_montre(choix.get(&s.id), lieu.as_deref().unwrap_or_default());
        SourceVue { id: s.id.clone(), nom: s.nom.clone(), decoupe: s.decoupe, usage: s.usage, lieu, presente, videos, sons: None, nouvelles }
    }).collect();
    let (fiche, lieu) = (atelier.fiche.clone(), atelier.lieu().display().to_string());
    for source in &mut sources {
        let retires: HashSet<&str> = fiche.sources.iter().find(|s| s.id == source.id).map_or_else(HashSet::new, |s| s.sons_retires.iter().map(String::as_str).collect());
        source.sons = etat.sons.de(&source.id).map(|lus| lus.fichiers.iter().filter(|f| !retires.contains(f.chemin.as_str())).count() as u32);
    }
    Ok(AtelierVu { fiche, exemple, lieu, sources, sans_projet })
}

pub(crate) fn demarrage(etat: &mut Etat, lieux: &Lieux, version_appli: &str) -> Result<Demarrage, Erreur> {
    let exemple_garde = Some(Place::dans(&lieux.donnees).garde).filter(|g| g.is_dir()).map(|g| g.display().to_string());
    let note = etat.reglages.atelier.clone();
    let present = y_est(etat, &lieux.donnees) || note.as_ref().is_some_and(|n| est_un_atelier(Path::new(n)));
    if !present {
        etat.atelier = None;
    }
    let mut atelier_vu = None;
    let (mut illisibles, mut conflits) = (Vec::new(), Vec::new());
    if present {
        // Déjà ouvert : on relit, pour montrer ce qu'un autre ordinateur a changé.
        if let Some(ouvert) = etat.atelier.as_mut() {
            ouvert.relire()?;
        }
        atelier_vu = Some(vue(etat, &lieux.donnees)?);
        let atelier = etat.atelier(&lieux.donnees)?;
        illisibles = [atelier.fiches.illisibles.as_slice(), &atelier.elements.illisibles, &atelier.idees.illisibles, &atelier.questions.illisibles, &atelier.automations.illisibles].concat();
        conflits = [conflits_du_principal(&atelier.racine)?, atelier.fiches.conflits.clone(), atelier.elements.conflits.clone(), atelier.idees.conflits.clone(), atelier.questions.conflits.clone(), atelier.automations.conflits.clone()].concat();
    }
    let ouvert = etat.atelier.as_ref().map(|atelier| &atelier.fiche.id);
    let retour_ia = etat.reglages.retour_ia.as_ref().filter(|retour| Some(&retour.atelier) == ouvert).map(|retour| retour.le.clone());
    let propose = etat.autorisations.ajouter(&[lieux.personnel.join(NOM)])?.remove(0);
    let modeles = Modele::TOUS.iter().flat_map(|&modele| etapes::listes(modele).into_iter().map(move |liste| ModeleVu { modele, liste })).collect();
    Ok(Demarrage { version_appli: version_appli.into(), atelier_perdu: note.filter(|_| !present), atelier: atelier_vu, propose, modeles, illisibles, conflits, exemple_garde, sauvegarde_ratee: etat.sauvegarde_ratee.clone().filter(|_| etat.reglages.exemple.is_none()), retour_ia })
}
