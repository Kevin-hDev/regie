//! Tout ce qu'une pose va lire, et de quoi la refuser avant d'avoir rien lancé.
use regie_langues::dit;
use super::fiche::depart;
use super::{regarder_le_depart, Morceau};
use crate::bibliotheque::fichier;
use crate::cache::Cache;
use crate::chemins::resoudre_dans;
use crate::erreurs::{disque, refus};
use crate::etat::{ouvrir, Etat};
use crate::fabriques::fraicheur::{etat_pose, reglages, Lecture};
use crate::fabriques::origine::Origine;
use crate::reconnaitre::compose;
use crate::reperes::repere;
use crate::sources::Trace;
use regie_formats::{ChoixMusique, CodeErreur, Erreur, EtatPose, Id, Musique, Piste, Repere, Role};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(super) struct Prete {
    pub origine: Origine,
    /// Relatif à la source, puis réel.
    pub depart: String,
    pub chemin: PathBuf,
    /// Le fichier que `repere` et `reglages` décrivent.
    pub trace: Trace,
    pub repere: Repere,
    pub pistes: Vec<Piste>,
    pub morceaux: BTreeMap<Id, Morceau>,
    pub reglages: String,
}

/// Les morceaux à entendre.
fn entendus(musique: &Musique) -> Result<BTreeSet<&Id>, Erreur> {
    let phrase = match musique.choix {
        ChoixMusique::Ici if musique.pistes.is_empty() => dit!("Aucun morceau n'est encore choisi pour cette vidéo. Ajoutes-en un, puis recommence."),
        ChoixMusique::Ici => dit!("Toutes les pistes sont coupées : il n'y a rien à poser. Rallumes-en une, puis recommence."),
        ChoixMusique::AChoisir => dit!("La musique de cette vidéo est encore à choisir. Ajoute un morceau, puis recommence."),
        ChoixMusique::DansLeReseau => dit!("Tu as choisi d'ajouter la musique dans l'application. Ajoute un morceau ici, puis recommence."),
        ChoixMusique::Sans => dit!("Tu as choisi de laisser cette vidéo sans musique. Ajoute un morceau, puis recommence."),
        ChoixMusique::DejaDedans => dit!("Cette vidéo a déjà sa musique : une seconde se mélangerait à elle. Dis d'abord qu'elle n'en a pas."),
    };
    let morceaux: BTreeSet<&Id> = musique.pistes.iter().filter(|p| !p.coupee).flat_map(|p| &p.parties).map(|p| &p.morceau).collect();
    if musique.choix == ChoixMusique::Ici && !morceaux.is_empty() { Ok(morceaux) } else { Err(refus(CodeErreur::DemandeInvalide, phrase)) }
}

/// Le verrou ne couvre que la mémoire : la première fois, savoir si la pose est à jour lit toute la version finale.
pub(super) fn preparer(etat: &Mutex<Etat>, donnees: &Path, cache: &Cache, video: &Id) -> Result<Prete, Erreur> {
    let (atelier, fiche, sources, elements) = {
        let mut etat = ouvrir(etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(donnees)?;
        let fiche = atelier.video(video)?.clone();
        crate::musique::hors_montage(atelier, video)?;
        // Sa fiche partie, son titre l'est aussi : on ne peut pas dire lequel.
        let element = |id: &&Id| atelier.elements.par_id.get(*id).cloned().ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Un morceau de cette musique n'est plus dans la bibliothèque. Remplace-le, puis recommence.")));
        let elements = entendus(&fiche.musique)?.iter().map(element).collect::<Result<Vec<_>, _>>()?;
        (atelier.racine.clone(), fiche, sources, elements)
    };
    let racine = sources.racine(&fiche.source)?;
    let depart = depart(&fiche).ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Régie ne sait pas quelle vidéo prendre. Désigne d'abord la vidéo à regarder.")))?;
    let chemin = resoudre_dans(&racine, depart)?;
    // Avant le repère : un fichier qui change pendant sa lecture se voit à la fin de la pose.
    let trace = Trace::new(&regarder_le_depart(&chemin)?);
    let reel = dunce::canonicalize(&atelier).map_err(disque)?;
    let mut morceaux = BTreeMap::new();
    for element in elements {
        let son = Morceau { chemin: fichier(&reel, &element)?, titre: element.titre };
        son.verifier()?;
        morceaux.insert(element.id, son);
    }
    let repere = repere(&chemin).map_err(disque)?;
    let reglages = reglages(&repere, &fiche.musique.pistes);
    // Celle de l'utilisateur a pu reprendre sa place depuis : reposer la remet, même sans rien changer au son.
    let en_place = |chemin: &str| fiche.pieces.get(&Role::Finale).is_some_and(|p| compose(&p.chemin) == compose(chemin));
    if let Some(finale) = fiche.fabriques.get(&Role::Finale).filter(|f| f.reglages == reglages && en_place(&f.chemin)) {
        if etat_pose(finale, Some(&racine), Some(&reglages), cache, Lecture::Entiere) == EtatPose::AJour {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette musique est déjà posée, avec ces réglages. Change quelque chose avant de la reposer.")));
        }
    }
    let depart = depart.to_owned();
    Ok(Prete { origine: Origine { atelier, racine, video: video.clone() }, depart, chemin, trace, repere, pistes: fiche.musique.pistes, morceaux, reglages })
}
