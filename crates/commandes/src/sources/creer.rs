//! Une vidéo qui n'a encore aucune image : son dossier, son script, puis sa fiche. Coupé avant la fiche, il ne reste qu'un dossier
//! dont Régie ne sait rien.
use super::ajouter::trop_de_videos;
use super::lieux::{dossier_de_l_atelier, noter, source_de_l_atelier};
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::releve::jamais_releve;
use super::reperes::Reperes;
use crate::atelier::{Atelier, PROJETS};
use crate::ecriture::{effacer, effacer_dossier, jusqu_au_disque, pas};
use crate::erreurs::{disque, ranger_plus_tard, refus};
use crate::etat::Etat;
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::idees;
use crate::noms::nettoyer;
use crate::reconnaitre::compose;
use crate::reperes::repere;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{CodeErreur, Decoupe, Erreur, Etape, Fiche, GenreIdee, Id, Piece, Role, Source, VideoCreee};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(crate) const SCRIPT: &str = "script.txt";

pub(crate) struct Projet {
    pub titre: String,
    pub liste: Id,
    pub idee: Option<Id>,
    pub accroche: Option<Id>,
    pub source: Option<Id>,
}

pub(crate) fn creer(etat: &mut Etat, donnees: &Path, projet: Projet) -> Result<VideoCreee, Erreur> {
    let Projet { titre, liste, idee, accroche, source } = projet;
    let atelier = etat.atelier(donnees)?;
    let premiere = atelier.fiche.listes.iter().find(|l| l.id == liste).and_then(|l| l.etapes.first());
    let etape = premiere.map(|e| Etape::EnCours { liste, etape: e.id.clone() }).ok_or_else(|| refus(CodeErreur::Introuvable, "Cette liste d'étapes n'existe plus."))?;
    idee.as_ref().map(|id| idees::exiger(atelier, id, GenreIdee::Idee)).transpose()?;
    let ouverture = accroche.as_ref().map(|id| idees::exiger(atelier, id, GenreIdee::Accroche)).transpose()?.map_or_else(String::new, |a| a.note.phrase.clone());
    if atelier.fiches.par_id.len() >= VIDEOS_MAX {
        return Err(trop_de_videos());
    }
    let (source, racine, connue) = ou(etat, donnees, source)?;

    let atelier = etat.atelier(donnees)?;
    let nom = dossier_libre(atelier, &source, &racine, &nettoyer(&titre)).map_err(disque)?;
    let dossier = racine.join(&nom);
    let (fichier, chemin) = (dossier.join(SCRIPT), format!("{nom}/{SCRIPT}"));
    // Quelqu'un d'autre a pu y poser le sien entre-temps : celui-là ne s'efface pas.
    let script = pas().and_then(|()| File::create_new(&fichier)).map_err(|panne| {
        ranger_plus_tard(effacer_dossier(&dossier).map_err(disque));
        disque(panne)
    })?;
    let inscrite = ecrire_le_script(script, &ouverture).and_then(|()| repere(&fichier)).map_err(disque).and_then(|repere| {
        let unite = Unite { dossier: &nom, titre, pieces: BTreeMap::new(), fichiers: Vec::new() };
        let pieces = BTreeMap::from([(Role::Script, Piece { chemin, repere, choisi: true })]);
        let fiche = Fiche { etape, idee, accroche, pieces, ..nouvelle(&source.id, &unite, &mut Reperes::new(racine)) };
        let video = fiche.id.clone();
        let mut changements = vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))];
        if !connue {
            let mut voulu = atelier.fiche.clone();
            voulu.sources.push(source);
            changements.push(Changement::Atelier(Box::new(voulu)));
        }
        let action = inscrire(atelier, Entree::nouvelle("Vidéo créée", None, Vec::new()), changements)?;
        // Une fiche de plus est toujours une action.
        action.map(|action| VideoCreee { video, action }).ok_or_else(|| disque(ErrorKind::Other.into()))
    });
    // Notée, la fiche se finira, et son dossier doit être là. Sinon rien n'en reste, et recommencer ne crée pas « Titre 2 ».
    if inscrite.is_err() && !en_suspens(atelier) {
        ranger_plus_tard(effacer(&fichier).and_then(|()| effacer_dossier(&dossier)).map_err(disque));
    }
    inscrite
}

/// La source, son emplacement réel, et si l'atelier la connaît déjà.
fn ou(etat: &mut Etat, donnees: &Path, voulue: Option<Id>) -> Result<(Source, PathBuf, bool), Erreur> {
    let trouvee = match voulue {
        Some(id) => {
            let source = etat.atelier(donnees)?.fiche.sources.iter().find(|s| s.id == id).cloned();
            let source = source.ok_or_else(|| refus(CodeErreur::Introuvable, "Ce dossier de vidéos n'est plus dans la liste."))?;
            let racine = etat.sources().racine(&id)?;
            (source, racine, true)
        }
        None => {
            let racine = dossier_de_l_atelier(&etat.atelier(donnees)?.racine, PROJETS)?;
            let (source, connue) = source_de_l_atelier(etat, donnees, &racine, PROJETS, Decoupe::Dossier)?;
            noter(etat, donnees, &source.id, &racine)?;
            (source, racine, connue)
        }
    };
    if trouvee.0.decoupe != Decoupe::Dossier {
        return Err(refus(CodeErreur::DemandeInvalide, "Choisis un dossier où chaque sous-dossier est une vidéo."));
    }
    Ok(trouvee)
}

/// Crée le dossier sous le premier nom libre : « Titre », « Titre 2 »… Jamais celui d'une autre vidéo, même disparu du disque :
/// suivie ou retirée puis rendue, elle retrouverait là les fichiers de celle-ci.
fn dossier_libre(atelier: &Atelier, source: &Source, racine: &Path, nom: &str) -> io::Result<String> {
    let plat = |nom: &str| compose(nom).to_lowercase();
    let suivies = atelier.fiches.par_id.values().filter(|f| f.source == source.id).map(|f| &f.dossier);
    let pris: HashSet<String> = suivies.chain(&source.ignores).map(|d| plat(d)).collect();
    let premier = std::iter::once(nom.to_owned());
    for essai in premier.chain((2..).map(|n| format!("{nom} {n}"))).take(VIDEOS_MAX) {
        if jamais_releve(&essai) || pris.contains(&plat(&essai)) {
            continue;
        }
        pas()?;
        match fs::create_dir(racine.join(&essai)) {
            Ok(()) => return Ok(essai),
            Err(panne) if panne.kind() == ErrorKind::AlreadyExists => {}
            Err(panne) => return Err(panne),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

fn ecrire_le_script(mut script: File, ouverture: &str) -> io::Result<()> {
    pas()?;
    script.write_all(ouverture.as_bytes())?;
    jusqu_au_disque(&script)
}
