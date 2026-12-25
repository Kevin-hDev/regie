//! Le premier écran : l'atelier s'il est là, sinon quoi proposer. Et le choix d'un atelier.
use crate::atelier::{self, Atelier};
use crate::erreurs::{disque, refus};
use crate::etapes;
use crate::etat::Etat;
use crate::reglages::ecrire_reglages;
use crate::Lieux;
use regie_formats::{AtelierVu, CodeErreur, Demarrage, Erreur, Evenement, Modele, ModeleVu, SourceVue};

fn vue(atelier: &Atelier, etat_sources: &std::collections::BTreeMap<regie_formats::Id, String>) -> AtelierVu {
    let sources = atelier.fiche.sources.iter().map(|s| {
        let lieu = etat_sources.get(&s.id).cloned();
        let presente = lieu.as_ref().is_some_and(|l| std::path::Path::new(l).is_dir());
        let videos = atelier.fiches.par_id.values().filter(|f| f.source == s.id).count() as u32;
        SourceVue { id: s.id.clone(), nom: s.nom.clone(), decoupe: s.decoupe, lieu, presente, videos }
    });
    AtelierVu { fiche: atelier.fiche.clone(), exemple: false, lieu: atelier.racine.display().to_string(), sources: sources.collect() }
}

pub(crate) fn demarrage(etat: &mut Etat, lieux: &Lieux, version_appli: &str) -> Result<Demarrage, Erreur> {
    let note = etat.reglages.atelier.clone();
    let present = note.as_ref().is_some_and(|n| std::path::Path::new(n).join("atelier.json").is_file());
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
        let sources = etat.reglages.sources.clone();
        let atelier = etat.atelier(&lieux.donnees)?;
        atelier_vu = Some(vue(atelier, &sources));
        illisibles.clone_from(&atelier.fiches.illisibles);
        conflits.clone_from(&atelier.fiches.conflits);
    }
    let propose = etat.autorisations.ajouter(&[lieux.personnel.join("Regie")])?.remove(0);
    let modeles = Modele::TOUS.iter().flat_map(|&modele| etapes::listes(modele).into_iter().map(move |liste| ModeleVu { modele, liste })).collect();
    Ok(Demarrage { version_appli: version_appli.into(), atelier_perdu: note.filter(|_| !present), atelier: atelier_vu, propose, modeles, illisibles, conflits })
}

pub(crate) fn choisir_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str, modele: Modele) -> Result<AtelierVu, Erreur> {
    let racine = etat.autorisations.exiger(lieu)?;
    let deja_ouvert = etat.atelier.as_ref().is_some_and(|a| a.racine == racine);
    if !deja_ouvert {
        // Le nouveau s'ouvre avant de lâcher l'ancien : un échec ne laisse pas sans atelier.
        let nouveau = atelier::choisir(&racine, &lieux.donnees, modele)?;
        etat.atelier = Some(nouveau);
    }
    let mut reglages = etat.reglages.clone();
    reglages.atelier = Some(racine.into_os_string().into_string().map_err(|_| disque(std::io::ErrorKind::InvalidData.into()))?);
    ecrire_reglages(&lieux.donnees, &reglages)?;
    etat.reglages = reglages;
    etat.annonces.push(Evenement::Atelier);
    let sources = etat.reglages.sources.clone();
    Ok(vue(etat.atelier(&lieux.donnees)?, &sources))
}

pub(crate) fn retrouver_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str) -> Result<AtelierVu, Erreur> {
    if !etat.autorisations.exiger(lieu)?.join("atelier.json").is_file() {
        return Err(refus(CodeErreur::Introuvable, "Il n'y a pas d'atelier Régie dans ce dossier. Choisis le dossier où tu l'avais créé."));
    }
    // Il existe : le modèle ne sert qu'à en créer un.
    choisir_atelier(etat, lieux, lieu, Modele::Vide)
}
