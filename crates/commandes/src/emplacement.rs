//! La place de Régie sur le disque : la choisir, la retrouver, en changer.
use regie_langues::dit;
use crate::atelier::{self, choisi, est_un_atelier, vide, NOM};
use crate::chemins::dedans;
use crate::demarrage::vue;
use crate::ecriture::pas;
use crate::erreurs::{disque, refus};
use crate::etat::Etat;
use crate::reglages::ecrire_reglages;
use crate::Lieux;
use regie_formats::{AtelierVu, CodeErreur, Erreur, Evenement, Id, Modele, ReglagesOrdinateur, Source};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

fn invalide(message: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, message)
}

fn en_texte(lieu: PathBuf) -> Result<String, Erreur> {
    lieu.into_os_string().into_string().map_err(|_| disque(ErrorKind::InvalidData.into()))
}

fn a_elle() -> Erreur {
    invalide(dit!("Régie se sert déjà de ce dossier pour elle. Choisis un autre endroit."))
}

/// L'appli y range ses réglages, son cache et l'exemple, qu'elle efface sans demander.
fn hors_des_donnees(lieu: &Path, donnees: &Path) -> Result<(), Erreur> {
    // Réel, comme `lieu` : deux écritures d'un même endroit ne se ressemblent pas forcément.
    if lieu.starts_with(dunce::canonicalize(donnees).map_err(disque)?) { Err(a_elle()) } else { Ok(()) }
}

/// Dans un dossier qui sert déjà, Régie se fait une place à part : ses dossiers ne se mêlent pas à ceux d'un projet.
fn place(voulu: PathBuf) -> Result<PathBuf, Erreur> {
    Ok(if est_un_atelier(&voulu) || !voulu.is_dir() || vide(&voulu)? { voulu } else { voulu.join(NOM) })
}

/// Le chemin qu'aurait `lieu`, noté sous `ancien`, maintenant que ce dossier est `neuf`.
pub(crate) fn la_bas(lieu: &str, ancien: &Path, neuf: &Path) -> Option<String> {
    let reste = Path::new(lieu).strip_prefix(ancien).ok()?;
    dedans(neuf, reste).ok()?.into_os_string().into_string().ok()
}

/// Les dossiers de vidéos rangés chez Régie, et ceux choisis pour les nouvelles vidéos, l'ont suivie : on les cherche au même endroit,
/// dans son dossier d'aujourd'hui. Les `siennes` seulement : celles d'un autre dossier de Régie, débranché peut-être, l'attendent.
fn suivre(reglages: &mut ReglagesOrdinateur, neuf: &Path, siennes: &[Source]) {
    let Some(ancien) = reglages.atelier.as_ref().map(PathBuf::from) else { return };
    let sienne = |(id, _): &(&Id, &mut String)| siennes.iter().any(|s| s.id == **id);
    let notes = reglages.sources.iter_mut().filter(sienne).chain(reglages.dossiers_des_nouvelles.iter_mut().filter(sienne));
    for lieu in notes.map(|(_, lieu)| lieu).chain(reglages.nouvelles_sans_projet.as_mut()) {
        if let Some(la) = la_bas(lieu, &ancien, neuf).filter(|la| Path::new(la).is_dir() && !Path::new(lieu).is_dir()) {
            *lieu = la;
        }
    }
}

pub(crate) fn choisir_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str, modele: Modele) -> Result<AtelierVu, Erreur> {
    let lieu = place(choisi(etat.autorisations.exiger(lieu)?))?;
    hors_des_donnees(&lieu, &lieux.donnees)?;
    let deja_ouvert = etat.atelier.as_ref().is_some_and(|a| a.lieu() == lieu);
    // Le nouveau s'ouvre avant de lâcher l'ancien : un échec, même en notant le choix, laisse où on était.
    let nouveau = if deja_ouvert { None } else { Some(atelier::choisir(&lieu, &lieux.donnees, modele)?) };
    let mut reglages = etat.reglages.clone();
    if let Some(nouveau) = &nouveau {
        suivre(&mut reglages, &lieu, &nouveau.fiche.sources);
    }
    reglages.atelier = Some(en_texte(lieu)?);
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
        return Err(refus(CodeErreur::Introuvable, dit!("Ce dossier n'est pas celui de Régie. Choisis celui que tu avais créé au premier lancement.")));
    }
    // Il existe : le modèle ne sert qu'à en créer un.
    choisir_atelier(etat, lieux, lieu, Modele::Vide)
}

/// Le dossier de Régie part dans `lieu`, sous le même nom, avec tout ce qu'il contient. L'ancien endroit reste permis : y revenir annule.
pub(crate) fn deplacer_atelier(etat: &mut Etat, lieux: &Lieux, lieu: &str) -> Result<AtelierVu, Erreur> {
    if etat.reglages.exemple.is_some() {
        return Err(invalide(dit!("Tu es dans l'exemple. Quitte-le, puis choisis la place de Régie.")));
    }
    let voulu = etat.autorisations.exiger(lieu)?;
    let atelier = etat.atelier(&lieux.donnees)?;
    let (ancien, siennes) = (atelier.lieu().to_owned(), atelier.fiche.sources.clone());
    let (Some(nom), Some(dessus)) = (ancien.file_name(), ancien.parent()) else {
        return Err(invalide(dit!("Le dossier de Régie est un disque entier : il ne se déplace pas.")));
    };
    if voulu == dessus || voulu == ancien {
        return Err(invalide(dit!("Le dossier de Régie est déjà là. Choisis un autre endroit.")));
    }
    if voulu.starts_with(&ancien) {
        return Err(a_elle());
    }
    hors_des_donnees(&voulu, &lieux.donnees)?;
    let neuf = voulu.join(nom);
    if !voulu.is_dir() {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce dossier n'est plus là. Choisis un autre endroit.")));
    }
    if neuf.symlink_metadata().is_ok() {
        return Err(invalide(&dit!("Il y a déjà « {} » à cet endroit. Choisis un autre endroit.", nom.to_string_lossy())));
    }
    let texte = en_texte(neuf.clone())?;
    etat.autorisations.ajouter(&[dessus.to_owned()])?;
    // Sous Windows, un dossier où un fichier est ouvert ne se déplace pas : le verrou se rend d'abord.
    etat.atelier = None;
    pas().and_then(|()| fs::rename(&ancien, &neuf)).map_err(|panne| match panne.kind() {
        ErrorKind::CrossesDevices => invalide(dit!("Cet endroit est sur un autre disque. Ferme Régie, déplace son dossier toi-même, puis rouvre-la : elle te demandera où il est.")),
        ErrorKind::PermissionDenied | ErrorKind::ResourceBusy => refus(CodeErreur::Occupe, dit!("Le système refuse ce déplacement. Ferme les programmes qui se servent du dossier de Régie, ou choisis un autre endroit.")),
        _ => disque(panne),
    })?;
    // Coupé ici, l'écran du dossier perdu le retrouve, et ses vidéos avec.
    let mut reglages = etat.reglages.clone();
    suivre(&mut reglages, &neuf, &siennes);
    reglages.atelier = Some(texte);
    if let Err(panne) = ecrire_reglages(&lieux.donnees, &reglages) {
        // Rien n'est noté : il revient là où Régie le cherchera.
        fs::rename(&neuf, &ancien).map_err(disque)?;
        return Err(panne);
    }
    etat.reglages = reglages;
    etat.annonces.extend([Evenement::Atelier, Evenement::Videos { videos: None }]);
    vue(etat, &lieux.donnees)
}
