//! Montrer ce qu'un dossier contient, puis l'ajouter. Le relevé se fait hors du verrou de l'état.
use regie_langues::dit;
use super::proposition::proposer;
use super::rapprocher::rapprocher;
use super::releve::relever_source;
use super::reperes::Reperes;
use super::terrain::Terrain;
use super::lieux;
use crate::erreurs::refus;
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::nouvel_id;
use crate::Regie;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{Bilan, CodeErreur, Decoupe, Erreur, Evenement, Proposition, Source};

pub(super) const RIEN: Bilan = Bilan { ajoutees: 0, retrouvees: 0, introuvables: 0, sources_absentes: 0 };

pub(super) fn trop_de_videos() -> Erreur {
    refus(CodeErreur::Plein, &dit!("Régie suit {VIDEOS_MAX} vidéos au plus, et il y en aurait davantage. Choisis un dossier plus petit."))
}

pub(crate) fn examiner(regie: &Regie, lieu: String, decoupe: Option<Decoupe>) -> Result<Proposition, Erreur> {
    let (racine, decoupe) = {
        let mut etat = regie.etat()?;
        let racine = lieux::verifier(&mut etat, &regie.lieux.donnees, &lieu, None)?;
        let imposee = lieux::decoupe_imposee(&mut etat, &regie.lieux.donnees, &racine);
        (racine, imposee.or(decoupe))
    };
    let releve = relever_source(&racine)?;
    let nom = racine.file_name().map_or_else(|| lieu.clone(), |n| n.to_string_lossy().into_owned());
    Ok(proposer(nom, lieu, &releve, decoupe))
}

pub(crate) fn ajouter(regie: &Regie, lieu: &str, nom: String, decoupe: Decoupe, ignores: Vec<String>) -> Result<Bilan, Erreur> {
    let donnees = &regie.lieux.donnees;
    let (racine, vise, decoupe) = {
        let mut etat = regie.etat()?;
        let racine = lieux::verifier(&mut etat, donnees, lieu, None)?;
        let decoupe = lieux::decoupe_imposee(&mut etat, donnees, &racine).unwrap_or(decoupe);
        (racine, etat.atelier(donnees)?.racine.clone(), decoupe)
    };
    let releve = relever_source(&racine)?;
    let source = Source { id: nouvel_id(), nom, decoupe, ignores };
    let trouve = rapprocher(&source, &[], &Terrain::new(&racine, &releve), &mut Reperes::new(racine.clone()), VIDEOS_MAX);
    let ajoutees = trouve.nouvelles.len();

    let mut etat = regie.etat()?;
    // Pendant le relevé, une autre action a pu ajouter le même dossier.
    lieux::verifier(&mut etat, donnees, lieu, None)?;
    let atelier = etat.atelier(donnees)?;
    if atelier.racine != vise {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Tu as changé de dossier de Régie pendant la lecture de celui-ci. Ajoute-le à nouveau.")));
    }
    lieux::place_pour_une_source(atelier)?;
    if trouve.en_trop > 0 || atelier.fiches.par_id.len() + ajoutees > VIDEOS_MAX {
        return Err(trop_de_videos());
    }
    lieux::noter(&mut etat, donnees, &source.id, &racine)?;
    let atelier = etat.atelier(donnees)?;
    let mut voulu = atelier.fiche.clone();
    voulu.sources.push(source);
    let mut changements = vec![Changement::Atelier(Box::new(voulu))];
    changements.extend(trouve.nouvelles.into_iter().map(|f| Changement::Fiche(f.id.clone(), Some(Box::new(f)))));
    inscrire(atelier, Entree::nouvelle(dit!("Dossier de vidéos ajouté"), None, Vec::new()), changements)?;
    etat.annonces.push(Evenement::Atelier);
    regie.medias.reprendre();
    Ok(Bilan { ajoutees: ajoutees as u32, ..RIEN })
}
