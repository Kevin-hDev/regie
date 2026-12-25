//! Où tombe ce qu'on dépose sur la fenêtre : dans une source, ou ailleurs. Rien n'est écrit.
use super::releve::relatif;
use crate::erreurs::fichier_introuvable;
use crate::fiches;
use crate::reconnaitre::{compose, genre};
use crate::Regie;
use regie_formats::{CodeErreur, Decoupe, Depot, Erreur, Id};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Une source, et à quelle vidéo mène chacun de ses fichiers et sous-dossiers.
struct Connue {
    racine: PathBuf,
    videos: HashMap<String, Id>,
}

impl Connue {
    /// Le fichier, puis chacun des dossiers qui le contiennent.
    fn video(&self, chemin: &str) -> Option<Id> {
        let chemin = compose(chemin);
        let dossiers = chemin.match_indices('/').map(|(ou, _)| &chemin[..ou]);
        std::iter::once(chemin.as_ref()).chain(dossiers).find_map(|c| self.videos.get(c)).cloned()
    }
}

pub(crate) fn examiner(regie: &Regie, lieux: &[String]) -> Result<Vec<Depot>, Erreur> {
    let (chemins, connues) = {
        let mut etat = regie.etat()?;
        let chemins = lieux.iter().map(|l| etat.autorisations.exiger(l)).collect::<Result<Vec<_>, _>>()?;
        let sources = etat.sources();
        let connues = match etat.atelier(&regie.lieux.donnees) {
            Ok(atelier) => {
                let vues = atelier.fiche.sources.iter().filter_map(|source| {
                    let mut videos = HashMap::new();
                    for fiche in atelier.fiches.par_id.values().filter(|f| f.source == source.id) {
                        videos.extend(fiches::fichiers(fiche).map(|c| (compose(c).into_owned(), fiche.id.clone())));
                        if source.decoupe == Decoupe::Dossier {
                            videos.insert(compose(&fiche.dossier).into_owned(), fiche.id.clone());
                        }
                    }
                    Some(Connue { racine: sources.racine(&source.id).ok()?, videos })
                });
                vues.collect()
            }
            Err(e) if e.code == CodeErreur::PasDAtelier => Vec::new(),
            Err(e) => return Err(e),
        };
        (chemins, connues)
    };
    let trouves = lieux.iter().zip(&chemins).map(|(lieu, chemin)| situer(lieu, chemin, &connues)).collect::<Result<Vec<_>, _>>()?;
    // Déposer un fichier, c'est aussi désigner le dossier où il est : l'écran propose de l'ajouter.
    let dossiers = trouves.iter().filter_map(|t| if let Depot::Ailleurs { dossier, .. } = t { Some(PathBuf::from(dossier)) } else { None });
    let dossiers = dossiers.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    regie.etat()?.autorisations.ajouter(&dossiers)?;
    Ok(trouves)
}

fn situer(lieu: &str, chemin: &Path, connues: &[Connue]) -> Result<Depot, Erreur> {
    let infos = chemin.metadata().map_err(|_| fichier_introuvable())?;
    let nom = chemin.file_name().map_or_else(|| lieu.to_owned(), |n| n.to_string_lossy().into_owned());
    // La plus proche : une source peut être dans l'atelier, lui-même posé dans une autre source.
    let source = connues.iter().filter(|c| chemin.starts_with(&c.racine) && chemin != c.racine).max_by_key(|c| c.racine.as_os_str().len());
    if let Some((source, relatif)) = source.and_then(|s| Some((s, relatif(&s.racine, chemin)?))) {
        return Ok(Depot::Connu { nom, video: source.video(&relatif) });
    }
    let lieu = lieu.to_owned();
    if infos.is_dir() {
        return Ok(Depot::Dossier { nom, lieu });
    }
    let dossier = chemin.parent().and_then(Path::to_str).ok_or_else(fichier_introuvable)?.to_owned();
    Ok(Depot::Ailleurs { nom, lieu, dossier, genre: genre(chemin) })
}
