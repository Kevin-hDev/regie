//! Une vidéo qui n'a encore aucune image : son dossier, son script, puis sa fiche. Coupé avant la fiche, il ne reste qu'un dossier
//! dont Régie ne sait rien.
use regie_langues::dit;
use super::ajouter::trop_de_videos;
use super::dossier_video::DossierVideo;
use super::endroit;
use super::lieux::{dossier_de_l_atelier, source_de_l_atelier, suivre};
use super::nouvelles;
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::reperes::Reperes;
use crate::atelier::{self, D_UNE_VIDEO, MES_VIDEOS};
use crate::ecriture::{effacer, jusqu_au_disque, pas};
use crate::erreurs::{disque, ranger_plus_tard, refus};
use crate::etat::Etat;
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::idees;
use crate::montages;
use crate::noms::nettoyer;
use crate::reperes::repere;
use regie_formats::bornes::VIDEOS_MAX;
use regie_formats::{CodeErreur, Decoupe, Erreur, Etape, Fiche, GenreIdee, Id, Piece, Role, Source, VideoCreee};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(crate) const SCRIPT: &str = "script.txt";

pub(crate) struct Projet {
    pub titre: String,
    pub liste: Id,
    pub idee: Option<Id>,
    pub accroche: Option<Id>,
    pub source: Option<Id>,
    /// Un dossier au choix dans une source ; il l'emporte sur `source`.
    pub lieu: Option<String>,
    /// Les six places de Régie, aussi dans un dossier qui n'est pas le sien.
    pub places: bool,
    pub montage: bool,
}

pub(crate) fn creer(etat: &mut Etat, donnees: &Path, projet: Projet) -> Result<VideoCreee, Erreur> {
    let Projet { titre, liste, idee, accroche, source, lieu, places, montage } = projet;
    let atelier = etat.atelier(donnees)?;
    let premiere = atelier.fiche.listes.iter().find(|l| l.id == liste).and_then(|l| l.etapes.first());
    let etape = premiere.map(|e| Etape::EnCours { liste, etape: e.id.clone() }).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette liste d'étapes n'existe plus.")))?;
    idee.as_ref().map(|id| idees::exiger(atelier, id, GenreIdee::Idee)).transpose()?;
    let ouverture = accroche.as_ref().map(|id| idees::exiger(atelier, id, GenreIdee::Accroche)).transpose()?.map_or_else(String::new, |a| a.note.phrase.clone());
    if atelier.fiches.par_id.len() >= VIDEOS_MAX {
        return Err(trop_de_videos());
    }
    // Dans un dossier à lui, l'utilisateur a peut-être déjà ses habitudes : les places de Régie n'y vont que s'il les demande.
    let places = places || source.is_none() && lieu.is_none();
    let (dedans, place): (&[&str], _) = if places { (&D_UNE_VIDEO, format!("{}/{SCRIPT}", atelier::SCRIPT)) } else { (&[], SCRIPT.into()) };
    let lieu = match lieu {
        Some(lieu) => Some(lieu),
        None => nouvelles::choisi(etat, donnees, source.as_ref())?,
    };
    let (source, racine, dans) = match lieu {
        Some(lieu) => endroit::trouver(etat, donnees, &lieu)?,
        None => {
            let (source, racine) = ou(etat, donnees, source)?;
            let dans = nouvelles::rangeur(etat.atelier(donnees)?, &source, &racine)?;
            (source, racine, dans)
        }
    };

    let atelier = etat.atelier(donnees)?;
    let mut dossier = DossierVideo::creer(atelier, &source, &racine, &dans, &nettoyer(&titre), dedans).map_err(disque)?;
    let chemin = format!("{}/{place}", dossier.nom);
    let fichier = racine.join(&chemin);
    // Quelqu'un d'autre a pu y poser le sien entre-temps : celui-là ne s'efface pas.
    let script = pas().and_then(|()| File::create_new(&fichier)).map_err(disque)?;
    let inscrite = ecrire_le_script(script, &ouverture).and_then(|()| repere(&fichier)).map_err(disque).and_then(|repere| {
        if !etat.atelier(donnees)?.fiche.sources.iter().any(|s| s.id == source.id) {
            suivre(etat, donnees, &racine, &source)?;
        }
        let atelier = etat.atelier(donnees)?;
        let unite = Unite { dossier: &dossier.nom, titre, pieces: BTreeMap::new(), fichiers: Vec::new() };
        let pieces = BTreeMap::from([(Role::Script, Piece { chemin, repere, choisi: true })]);
        let fiche = Fiche { etape, idee, accroche, pieces, ..nouvelle(&source.id, &unite, &mut Reperes::new(racine)) };
        let video = fiche.id.clone();
        let mut changements = vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))];
        if montage {
            changements.push(Changement::Montage(video.clone(), Some(Box::new(montages::vide(video.clone())))));
        }
        let action = inscrire(atelier, Entree::nouvelle(dit!("Vidéo créée"), None, Vec::new()), changements)?;
        // Une fiche de plus est toujours une action.
        action.map(|action| VideoCreee { video, action }).ok_or_else(|| disque(ErrorKind::Other.into()))
    });
    // Notée, la fiche se finira, et son dossier doit être là. Sinon rien n'en reste.
    if inscrite.is_ok() || etat.atelier.as_ref().is_some_and(en_suspens) {
        dossier.garder();
    } else {
        ranger_plus_tard(effacer(&fichier).map_err(disque));
    }
    inscrite
}

/// La source, et son emplacement réel.
pub(super) fn ou(etat: &mut Etat, donnees: &Path, voulue: Option<Id>) -> Result<(Source, PathBuf), Erreur> {
    let trouvee = match voulue {
        Some(id) => {
            let source = etat.atelier(donnees)?.fiche.sources.iter().find(|s| s.id == id).cloned();
            let source = source.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce dossier de vidéos n'est plus dans la liste.")))?;
            let racine = etat.sources().racine(&id)?;
            (source, racine)
        }
        None => {
            let racine = dossier_de_l_atelier(etat.atelier(donnees)?.lieu(), MES_VIDEOS)?;
            (source_de_l_atelier(etat, donnees, &racine)?, racine)
        }
    };
    par_dossier(&trouvee.0)?;
    Ok(trouvee)
}

pub(super) fn par_dossier(source: &Source) -> Result<(), Erreur> {
    if source.decoupe != Decoupe::Dossier || source.de_sons() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Choisis un dossier où chaque sous-dossier est une vidéo.")));
    }
    Ok(())
}

fn ecrire_le_script(mut script: File, ouverture: &str) -> io::Result<()> {
    pas()?;
    script.write_all(ouverture.as_bytes())?;
    jusqu_au_disque(&script)
}
