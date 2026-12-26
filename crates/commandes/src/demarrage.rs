//! Le premier écran : l'atelier s'il est là, sinon quoi proposer. Et le choix d'un atelier.
use crate::atelier::{self, choisi, est_un_atelier};
use crate::erreurs::{disque, refus};
use crate::etapes;
use crate::etat::Etat;
use crate::exemple::{y_est, Place};
use crate::fiches::conflits_du_principal;
use crate::reglages::ecrire_reglages;
use crate::Lieux;
use regie_formats::{AtelierVu, CodeErreur, Demarrage, Erreur, Evenement, Modele, ModeleVu, SourceVue};
use std::path::Path;

pub(crate) fn vue(etat: &mut Etat, donnees: &Path) -> Result<AtelierVu, Erreur> {
    let (emplacements, exemple) = (etat.reglages.emplacements().clone(), etat.reglages.exemple.is_some());
    let atelier = etat.atelier(donnees)?;
    let sources = atelier.fiche.sources.iter().map(|s| {
        let lieu = emplacements.get(&s.id).cloned();
        let presente = lieu.as_ref().is_some_and(|l| Path::new(l).is_dir());
        let videos = atelier.fiches.par_id.values().filter(|f| f.source == s.id).count() as u32;
        SourceVue { id: s.id.clone(), nom: s.nom.clone(), decoupe: s.decoupe, lieu, presente, videos }
    });
    Ok(AtelierVu { fiche: atelier.fiche.clone(), exemple, lieu: atelier.lieu().display().to_string(), sources: sources.collect() })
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
        illisibles = [atelier.fiches.illisibles.as_slice(), &atelier.elements.illisibles, &atelier.idees.illisibles, &atelier.questions.illisibles].concat();
        conflits = [conflits_du_principal(&atelier.racine)?, atelier.fiches.conflits.clone(), atelier.elements.conflits.clone(), atelier.idees.conflits.clone(), atelier.questions.conflits.clone()].concat();
    }
    let propose = etat.autorisations.ajouter(&[lieux.personnel.join("Régie")])?.remove(0);
    let modeles = Modele::TOUS.iter().flat_map(|&modele| etapes::listes(modele).into_iter().map(move |liste| ModeleVu { modele, liste })).collect();
    Ok(Demarrage { version_appli: version_appli.into(), atelier_perdu: note.filter(|_| !present), atelier: atelier_vu, propose, modeles, illisibles, conflits, exemple_garde })
}

pub(crate) fn choisir_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str, modele: Modele) -> Result<AtelierVu, Erreur> {
    let lieu = choisi(etat.autorisations.exiger(lieu)?);
    if lieu.starts_with(Place::dans(&lieux.donnees).racine) {
        return Err(refus(CodeErreur::DemandeInvalide, "Ce dossier est celui de l'exemple, et il disparaît avec lui. Choisis-en un autre."));
    }
    let deja_ouvert = etat.atelier.as_ref().is_some_and(|a| a.lieu() == lieu);
    // Le nouveau s'ouvre avant de lâcher l'ancien : un échec, même en notant le choix, laisse où on était.
    let nouveau = if deja_ouvert { None } else { Some(atelier::choisir(&lieu, &lieux.donnees, modele)?) };
    let mut reglages = etat.reglages.clone();
    reglages.atelier = Some(lieu.into_os_string().into_string().map_err(|_| disque(std::io::ErrorKind::InvalidData.into()))?);
    // Le dossier de l'exemple, s'il en venait, part au démarrage suivant.
    reglages.exemple = None;
    ecrire_reglages(&lieux.donnees, &reglages)?;
    etat.reglages = reglages;
    if nouveau.is_some() {
        etat.atelier = nouveau;
    }
    etat.annonces.push(Evenement::Atelier);
    vue(etat, &lieux.donnees)
}

pub(crate) fn retrouver_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str) -> Result<AtelierVu, Erreur> {
    if !est_un_atelier(&etat.autorisations.exiger(lieu)?) {
        return Err(refus(CodeErreur::Introuvable, "Ce dossier n'est pas celui de Régie. Choisis celui que tu avais créé au premier lancement."));
    }
    // Il existe : le modèle ne sert qu'à en créer un.
    choisir_atelier(etat, lieux, lieu, Modele::Vide)
}
