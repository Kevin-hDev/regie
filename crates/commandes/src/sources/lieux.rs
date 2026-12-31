//! Où une source peut être, et où chacune est sur cet ordinateur.
use regie_langues::dit;
use crate::emplacement::la_bas;
use crate::atelier::{creer, est, est_un_atelier, Atelier, MES_VIDEOS};
use crate::chemins::resoudre_dans;
use crate::erreurs::{disque, refus};
use crate::etat::Etat;
use crate::exemple::{y_est, Place};
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::nouvel_id;
use crate::reglages::ecrire_reglages;
use regie_formats::bornes::SOURCES_MAX;
use regie_formats::{CodeErreur, Decoupe, Erreur, Fiche, Id, Source};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Les emplacements de sources retirées restent notés pour l'annulation, jusqu'à ce nombre en tout.
const EMPLACEMENTS_MAX: usize = 10 * SOURCES_MAX;

fn invalide(message: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, message)
}

/// Un relevé ne descend pas dans un atelier : la source du dehors et celle du dedans ne se mêlent pas.
fn separes(dehors: &Path, dedans: &Path) -> bool {
    dedans.ancestors().take_while(|d| *d != dehors).any(est_un_atelier)
}

/// L'emplacement réel d'un dossier que l'utilisateur vient de choisir, s'il peut devenir une source.
/// `sauf` : la source qu'on déplace, qui ne se gêne pas elle-même.
pub(super) fn verifier(etat: &mut Etat, donnees: &Path, lieu: &str, sauf: Option<&Id>) -> Result<PathBuf, Erreur> {
    let racine = dunce::canonicalize(etat.autorisations.exiger(lieu)?).map_err(|panne| match panne.kind() {
        ErrorKind::NotFound => refus(CodeErreur::SourceAbsente, dit!("Ce dossier n'est plus là. Branche le disque, ou choisis un autre dossier.")),
        _ => disque(panne),
    })?;
    if !racine.is_dir() {
        return Err(invalide(dit!("Ce n'est pas un dossier. Choisis le dossier qui contient tes vidéos.")));
    }
    if est_un_atelier(&racine) {
        return Err(invalide(dit!("C'est un dossier de Régie : tes vidéos n'y sont pas. Choisis le dossier qui les contient.")));
    }
    // Quitter l'exemple efface ce que Régie y a gardé : les versions d'avant de vrais textes partiraient avec.
    if y_est(etat, donnees) && !racine.starts_with(Place::dans(donnees).racine) {
        return Err(invalide(dit!("Tu es dans l'exemple, où tout disparaît quand tu le quittes. Quitte-le, puis ajoute ton dossier.")));
    }
    let emplacements = etat.reglages.emplacements().clone();
    let atelier = match etat.atelier(donnees) {
        Ok(atelier) => atelier,
        // Au premier lancement, on regarde un dossier avant d'avoir un atelier.
        Err(e) if e.code == CodeErreur::PasDAtelier => return Ok(racine),
        Err(e) => return Err(e),
    };
    let dedans = racine.strip_prefix(atelier.lieu()).ok().and_then(|reste| reste.components().next()).map(|c| c.as_os_str().to_string_lossy());
    // Les deux derniers sont ceux d'un atelier d'avant « Mes vidéos ».
    if dedans.is_some_and(|nom| ![MES_VIDEOS, "Videos", "Projets"].iter().any(|sien| est(&nom, sien))) {
        return Err(invalide(dit!("Ce dossier est à l'intérieur de celui de Régie. Choisis le dossier qui contient tes vidéos.")));
    }
    for source in atelier.fiche.sources.iter().filter(|s| Some(&s.id) != sauf) {
        let Some(la) = emplacements.get(&source.id).map(PathBuf::from) else { continue };
        // Débranchée, elle garde sa place : on compare alors ce qui est noté.
        let la = dunce::canonicalize(&la).unwrap_or(la);
        if racine == la {
            return Err(invalide(&dit!("Ce dossier est déjà suivi, sous le nom « {} ».", source.nom)));
        }
        if racine.starts_with(&la) && !separes(&la, &racine) {
            return Err(invalide(&dit!("Ce dossier est à l'intérieur de « {} », déjà suivi : ses vidéos y sont déjà.", source.nom)));
        }
        if la.starts_with(&racine) && !separes(&racine, &la) {
            return Err(invalide(&dit!("Ce dossier contient « {} », déjà suivi. Retire d'abord celui-ci, ou choisis un autre dossier.", source.nom)));
        }
    }
    Ok(racine)
}

/// Noté avant que l'atelier connaisse la source : coupé entre les deux, il ne reste qu'un emplacement sans effet.
pub(super) fn noter(etat: &mut Etat, donnees: &Path, source: &Id, racine: &Path) -> Result<(), Erreur> {
    let lieu = racine.to_str().ok_or_else(|| disque(ErrorKind::InvalidData.into()))?;
    let connues: Vec<Id> = etat.atelier(donnees)?.fiche.sources.iter().map(|s| s.id.clone()).collect();
    let mut reglages = etat.reglages.clone();
    let emplacements = reglages.emplacements_mut();
    if emplacements.len() >= EMPLACEMENTS_MAX {
        emplacements.retain(|id, _| connues.contains(id));
    }
    let avant = emplacements.insert(source.clone(), lieu.to_owned());
    if let Some(avant) = avant.filter(|avant| avant != lieu) {
        // Le dossier a changé de place : ce qui y était choisi pour les nouvelles vidéos aussi, même si l'ancien existe encore.
        for choix in reglages.dossiers_des_nouvelles.values_mut().chain(reglages.nouvelles_sans_projet.as_mut()) {
            if let Some(la) = la_bas(choix, Path::new(&avant), racine) {
                *choix = la;
            }
        }
    }
    ecrire_reglages(donnees, &reglages)?;
    etat.reglages = reglages;
    Ok(())
}

pub(super) fn place_pour_une_source(atelier: &Atelier) -> Result<(), Erreur> {
    if atelier.fiche.sources.len() >= SOURCES_MAX {
        return Err(refus(CodeErreur::Plein, &dit!("Régie suit {SOURCES_MAX} dossiers au plus. Retires-en un, puis recommence.")));
    }
    Ok(())
}

/// Un dossier que l'utilisateur ouvre, créé au besoin : son emplacement réel.
pub(crate) fn dossier_de_l_atelier(lieu: &Path, nom: &str) -> Result<PathBuf, Erreur> {
    dunce::canonicalize(creer(lieu, nom)?).map_err(disque)
}

/// Dans « Mes vidéos », chaque vidéo a son dossier : c'est ainsi que Régie les y range, quoi qu'il contienne aujourd'hui.
pub(super) fn decoupe_imposee(etat: &mut Etat, donnees: &Path, racine: &Path) -> Option<Decoupe> {
    let la = etat.atelier(donnees).ok()?.lieu();
    let nom = racine.file_name()?.to_string_lossy();
    (racine.parent() == Some(la) && est(&nom, MES_VIDEOS)).then_some(Decoupe::Dossier)
}

/// La source de « Mes vidéos », à son emplacement. Neuve, elle s'inscrit à part de ce qu'on va y mettre : dans la même action,
/// la vidéo suivante empêcherait d'annuler la première.
pub(super) fn source_de_l_atelier(etat: &mut Etat, donnees: &Path, dossier: &Path) -> Result<Source, Erreur> {
    let emplacements = etat.reglages.emplacements().clone();
    let atelier = etat.atelier(donnees)?;
    let ici = |s: &&Source| emplacements.get(&s.id).and_then(|l| dunce::canonicalize(Path::new(l)).ok()).is_some_and(|l| l == dossier);
    // Créée par un autre ordinateur, elle n'a pas encore d'emplacement sur celui-ci : ses fichiers la font reconnaître.
    let fiches = &atelier.fiches.par_id;
    let venue_d_ailleurs = |s: &&Source| {
        let est_la = |f: &Fiche| f.source == s.id && f.pieces.values().any(|p| resoudre_dans(dossier, &p.chemin).is_ok_and(|reel| reel.is_file()));
        !emplacements.contains_key(&s.id) && s.nom == MES_VIDEOS && fiches.values().any(est_la)
    };
    let connue = atelier.fiche.sources.iter().find(ici).or_else(|| atelier.fiche.sources.iter().find(venue_d_ailleurs)).cloned();
    if let Some(source) = connue {
        noter(etat, donnees, &source.id, dossier)?;
        return Ok(source);
    }
    let source = neuve(MES_VIDEOS.into());
    suivre(etat, donnees, dossier, &source)?;
    Ok(source)
}

/// Chaque sous-dossier y est une vidéo. Pas encore suivie.
pub(super) fn neuve(nom: String) -> Source {
    Source { id: nouvel_id(), nom, decoupe: Decoupe::Dossier, usage: Default::default(), ignores: Vec::new(), sons_retires: Vec::new() }
}

/// Une source de plus. Ce qu'elle contient déjà se découvre à la relecture suivante.
pub(super) fn suivre(etat: &mut Etat, donnees: &Path, dossier: &Path, source: &Source) -> Result<(), Erreur> {
    place_pour_une_source(etat.atelier(donnees)?)?;
    noter(etat, donnees, &source.id, dossier)?;
    let atelier = etat.atelier(donnees)?;
    let mut voulu = atelier.fiche.clone();
    voulu.sources.push(source.clone());
    inscrire(atelier, Entree::nouvelle(dit!("Dossier « {} » ajouté", source.nom), None, Vec::new()), vec![Changement::Atelier(Box::new(voulu))]).map(drop)
}
