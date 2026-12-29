//! Un montage tel que la page le reçoit.
use super::garder::{ouvrir, Lecture};
use super::reprendre::la_derniere_lisible;
use crate::bibliotheque::fichier;
use crate::chemins::resoudre_dans;
use crate::etat::Racines;
use crate::sources::dans_le_nuage;
use crate::Regie;
use regie_formats::{Element, Erreur, EtatFichier, Id, MediaMontage, MediaVu, MontageLu, MontageVu, OrigineMedia, VERSION_MONTAGE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) fn voir(regie: &Regie, video: &Id) -> Result<MontageLu, Erreur> {
    let (montage, racine, elements, sources) = {
        let etat = &mut *regie.etat()?;
        let (donnees, sources) = (&regie.lieux.donnees, etat.sources());
        let atelier = etat.atelier(donnees)?;
        atelier.video(video)?;
        let montage = match ouvrir(&atelier.racine, video)? {
            Lecture::Aucun => return Ok(MontageLu::Aucun {}),
            Lecture::TropRecent => return Ok(MontageLu::TropRecent {}),
            Lecture::Illisible => return Ok(MontageLu::Illisible { sauvegarde: la_derniere_lisible(etat, donnees, video)?.map(|(nom, _)| nom) }),
            Lecture::Lu(montage) => montage,
        };
        let elements: BTreeMap<Id, Element> = montage.medias.iter().filter_map(|m| Some((m.id.clone(), atelier.elements.par_id.get(&m.id)?.clone()))).collect();
        (*montage, atelier.racine.clone(), elements, sources)
    };
    // Une fois pour toutes : la bibliothèque se cherche depuis un chemin réel.
    let racine = dunce::canonicalize(&racine).unwrap_or(racine);
    let mut racines = Racines::new(sources);
    // Les copies, les vignettes, les sons et la voix : préparés au lot 2. Ce qui n'est pas prêt n'est pas là.
    let vu = |media: &MediaMontage, racines: &mut Racines| MediaVu { fichier: etat_de(media, &racine, elements.get(&media.id), racines), legere: None, original: None, bande: None, panne: None };
    let medias = montage.medias.iter().map(|m| (m.id.clone(), vu(m, &mut racines))).collect();
    let lecture_seule = montage.version > VERSION_MONTAGE;
    Ok(MontageLu::Ouvert { vu: Box::new(MontageVu { montage, medias, sons: Vec::new(), voix: Vec::new(), a_preparer: 0, lecture_seule }) })
}

fn etat_de(media: &MediaMontage, atelier: &Path, element: Option<&Element>, racines: &mut Racines) -> EtatFichier {
    let chemin: Option<PathBuf> = match &media.origine {
        OrigineMedia::Fichier { source, chemin, .. } => match racines.de(source) {
            None => return EtatFichier::SourceAbsente,
            Some(racine) => resoudre_dans(racine, chemin).ok(),
        },
        OrigineMedia::Bibliotheque {} => element.and_then(|e| fichier(atelier, e).ok()),
    };
    match chemin.and_then(|c| c.metadata().ok()).filter(|infos| infos.is_file()) {
        None => EtatFichier::Introuvable,
        Some(infos) if dans_le_nuage(&infos) => EtatFichier::DansLeNuage,
        Some(_) => EtatFichier::Present,
    }
}
