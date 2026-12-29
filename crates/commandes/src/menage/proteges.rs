//! Ce qu'une vidéo utilise, et qui ne se jette donc pas. Comparé par son chemin, puis par le fichier lui-même,
//! puis par son contenu quand la fiche le cite à une place où il n'est plus.
use crate::chemins::resoudre_dans;
use crate::etat::Racines;
use crate::montages::MontageResume;
use crate::reconnaitre::compose;
use crate::reperes::repere;
use regie_formats::{Fiche, Id, OrigineMedia, Repere};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// Le fichier derrière un chemin : deux écritures, deux sources ou deux noms y mènent peut-être.
pub(super) type Identite = (u64, u64);

#[cfg(unix)]
pub(super) fn identite(chemin: &Path) -> Option<Identite> {
    use std::os::unix::fs::MetadataExt;
    chemin.metadata().ok().map(|m| (m.dev(), m.ino()))
}

#[cfg(windows)]
pub(super) fn identite(chemin: &Path) -> Option<Identite> {
    use std::os::windows::fs::OpenOptionsExt;
    // Aucun droit demandé : ni un fichier ouvert ailleurs, ni un fichier rangé en ligne ne s'y opposent.
    let ouvert = std::fs::File::options().access_mode(0).open(chemin).ok()?;
    let infos = winapi_util::file::information(winapi_util::Handle::from_file(ouvert)).ok()?;
    Some((infos.volume_serial_number(), infos.file_index()))
}

/// Un fichier qu'une fiche désigne, présent ou non.
pub(super) struct Cite {
    source: Id,
    chemin: String,
    repere: Option<Repere>,
    titre: String,
}

/// Toutes les pièces, toutes les fabriques et leur départ, et les fichiers des montages. Ne touche pas au disque.
pub(super) fn cites(fiches: &BTreeMap<Id, Fiche>, montages: &BTreeMap<Id, MontageResume>) -> Vec<Cite> {
    let mut cites = Vec::new();
    for (video, resume) in montages {
        let (MontageResume::Lu { medias, .. }, Some(fiche)) = (resume, fiches.get(video)) else { continue };
        for media in medias {
            if let OrigineMedia::Fichier { source, chemin, repere } = &media.origine {
                cites.push(Cite { source: source.clone(), chemin: chemin.clone(), repere: Some(repere.clone()), titre: fiche.titre.clone() });
            }
        }
    }
    for fiche in fiches.values() {
        let pieces = fiche.pieces.values().map(|p| (&p.chemin, Some(&p.repere)));
        let fabriques = fiche.fabriques.values().flat_map(|f| std::iter::once(&f.chemin).chain(&f.depart)).map(|chemin| (chemin, None));
        cites.extend(pieces.chain(fabriques).map(|(chemin, repere)| Cite { source: fiche.source.clone(), chemin: chemin.clone(), repere: repere.cloned(), titre: fiche.titre.clone() }));
    }
    cites
}

pub(super) struct Proteges {
    par_chemin: HashMap<(Id, String), String>,
    par_fichier: HashMap<Identite, String>,
    /// Renommés ou déplacés hors de Régie, depuis la dernière relecture du dossier.
    deplaces: Vec<(Repere, String)>,
}

impl Proteges {
    /// Lit le disque : à appeler sans le verrou de l'état.
    pub(super) fn new(cites: Vec<Cite>, racines: &mut Racines) -> Self {
        let (mut par_chemin, mut par_fichier, mut deplaces) = (HashMap::new(), HashMap::new(), Vec::new());
        for Cite { source, chemin, repere, titre } in cites {
            if let Some(racine) = racines.de(&source) {
                match (resoudre_dans(racine, &chemin).ok().and_then(|reel| identite(&reel)), repere) {
                    (Some(fichier), _) => drop(par_fichier.insert(fichier, titre.clone())),
                    (None, Some(repere)) => deplaces.push((repere, titre.clone())),
                    (None, None) => {}
                }
            }
            par_chemin.insert((source, compose(&chemin).into_owned()), titre);
        }
        Self { par_chemin, par_fichier, deplaces }
    }

    /// Le titre de la vidéo qui s'en sert. `reel` et `fichier` : où il est, et lequel c'est.
    pub(super) fn titre(&self, source: &Id, chemin: &str, reel: &Path, fichier: &Identite) -> Option<&str> {
        self.par_chemin.get(&(source.clone(), compose(chemin).into_owned())).or_else(|| self.par_fichier.get(fichier)).or_else(|| self.deplace(reel)).map(String::as_str)
    }

    /// N'ouvre le fichier que si un de ceux qu'on cherche a sa taille.
    fn deplace(&self, reel: &Path) -> Option<&String> {
        let octets = reel.metadata().ok()?.len();
        self.deplaces.iter().find(|(cherche, _)| cherche.octets == octets)?;
        let lu = repere(reel).ok()?;
        self.deplaces.iter().find(|(cherche, _)| *cherche == lu).map(|(_, titre)| titre)
    }
}
