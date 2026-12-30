//! La seconde copie, dans le dossier que l'utilisateur a choisi pour l'export. La vidéo, elle, reste rangée avec la sienne : la
//! fiche la suit là. Aucun fichier du dossier choisi n'est remplacé.
use crate::erreurs::{disque, refus};
use super::restes::Provisoire;
use crate::fabriques::{self, EnCours, Fabrication, Terminaison, NOMS_MAX};
use crate::pose::place;
use crate::programmes::{arrete, Echec};
use crate::Regie;
use regie_formats::{CodeErreur, CopieExport, Erreur};
use regie_langues::dit;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const MORCEAU: usize = 1024 * 1024;

/// Refuse avant de commencer. Rien : ce dossier est celui où l'export se pose de toute façon (`sans_choix`).
pub(super) fn choisie(regie: &Regie, lieu: &str, sans_choix: &Path) -> Result<Option<PathBuf>, Erreur> {
    let dossier = regie.etat()?.autorisations.exiger(lieu)?;
    match dossier.metadata() {
        Ok(infos) if infos.is_dir() => {}
        Ok(_) => return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce que tu as choisi n'est pas un dossier. Choisis-en un."))),
        Err(panne) if panne.kind() != io::ErrorKind::NotFound => return Err(disque(panne)),
        Err(_) => return Err(refus(CodeErreur::Introuvable, dit!("Le dossier choisi pour l'export est introuvable. Rebranche son disque, ou choisis-en un autre."))),
    }
    if meme_dossier(&dossier, sans_choix) {
        return Ok(None);
    }
    EnCours::nouveau(&dossier).and_then(|essai| File::create_new(essai.chemin()).map(drop))
        .map_err(|panne| {
            // La sorte de la panne va au journal ; un accès refusé par le système dit où l'autoriser.
            let refuse = panne.kind() == io::ErrorKind::PermissionDenied;
            let explique = disque(panne);
            if refuse { explique } else { refus(CodeErreur::Disque, dit!("Régie ne peut pas écrire dans le dossier choisi. Choisis-en un autre.")) }
        })?;
    Ok(Some(dossier))
}

/// Par leur numéro sur le disque : deux écritures d'un même chemin (majuscules, raccourcis) sont un seul dossier.
#[cfg(unix)]
fn meme_dossier(un: &Path, autre: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    matches!((un.metadata(), autre.metadata()), (Ok(un), Ok(autre)) if (un.dev(), un.ino()) == (autre.dev(), autre.ino()))
}

#[cfg(not(unix))]
fn meme_dossier(un: &Path, autre: &Path) -> bool {
    matches!((dunce::canonicalize(un), dunce::canonicalize(autre)), (Ok(un), Ok(autre)) if un == autre)
}

/// Sur le même disque, un clonage ne prend pas de place : rien à exiger de plus. `deja` : ce que l'export écrit avant la copie,
/// qui partage peut-être son disque.
pub(super) fn verifier_la_place(dossier: &Path, video: &Path, octets: u64, deja: &[(&Path, u64)]) -> Result<(), Erreur> {
    if place::meme_disque(dossier, video) && sait_cloner(dossier) {
        return Ok(());
    }
    match place::manque(&[deja, &[(dossier, octets)]].concat()) {
        0 => Ok(()),
        manque => Err(refus(CodeErreur::Disque, &dit!("Il manque {} Go sur le disque du dossier choisi. Libère de la place, ou choisis un autre dossier.", place::en_go(manque)))),
    }
}

/// Le même disque ne suffit pas, exFAT ne clone pas : un essai sur un petit fichier le dit.
fn sait_cloner(dossier: &Path) -> bool {
    let (Ok(un), Ok(deux)) = (EnCours::nouveau(dossier), EnCours::nouveau(dossier)) else { return false };
    fs::write(un.chemin(), "x").is_ok() && cloner(un.chemin(), deux.chemin())
}

pub(super) type Noter<'n> = dyn Fn(&[(&Path, u64)]) -> Result<(), Erreur> + 'n;

pub(super) struct Voulue<'v> {
    /// Les données de Régie, où les provisoires de la copie se notent.
    pub donnees: &'v Path,
    /// Le fichier exporté, à sa place chez sa vidéo.
    pub fait: &'v Path,
    /// Le nom demandé, avec l'extension de la vidéo de départ : il prend la même terminaison et les mêmes numéros qu'elle.
    pub nom: &'v str,
    pub terminaison: Terminaison,
    pub sous_titres: Option<&'v str>,
}

/// L'export est déjà réussi : une copie ratée se dit, sans le défaire.
/// `noter` : reçoit les places qui vont être prises, avec leur taille, avant qu'elles le soient.
pub(super) fn copier(dossier: &Path, voulue: &Voulue<'_>, arret: &AtomicBool, noter: &Noter<'_>) -> CopieExport {
    match poser(dossier, voulue, arret, noter) {
        Ok((place, panne)) => CopieExport { lieu: place.into_os_string().into_string().ok(), panne },
        Err(panne) => {
            let message = if panne.code == CodeErreur::Arrete { dit!("La copie a été arrêtée.").into() } else { panne.message };
            CopieExport { lieu: None, panne: Some(message) }
        }
    }
}

/// Rend la place prise, et ce qui a manqué à côté d'elle.
fn poser(dossier: &Path, voulue: &Voulue<'_>, arret: &AtomicBool, noter: &Noter<'_>) -> Result<(PathBuf, Option<String>), Erreur> {
    let en_cours = Provisoire::nouveau(voulue.donnees, dossier).map_err(disque)?;
    dupliquer(voulue.fait, en_cours.chemin(), arret)?;
    let srt = voulue.sous_titres.map(|texte| Provisoire::nouveau(voulue.donnees, dossier).and_then(|srt| fs::write(srt.chemin(), texte).map(|()| srt))).transpose().map_err(disque)?;
    let octets = en_cours.chemin().metadata().map_err(disque)?.len();
    let octets_srt = voulue.sous_titres.map(|texte| texte.len() as u64);
    let nommage = Fabrication { racine: dossier, depart: voulue.nom, terminaison: voulue.terminaison, ancienne: None };
    for rang in 1..=NOMS_MAX {
        let place = dossier.join(nommage.nom(rang));
        let a_cote = place.with_extension("srt");
        // Un `.srt` déjà là serait lu avec la copie, qu'elle en ait un ou non.
        if a_cote.symlink_metadata().is_ok() || place.symlink_metadata().is_ok() {
            continue;
        }
        let places = [(place.as_path(), octets), (a_cote.as_path(), octets_srt.unwrap_or_default())];
        noter(&places[..1 + usize::from(srt.is_some())])?;
        if fabriques::poser(en_cours.chemin(), &place, None).map_err(disque)?.is_none() {
            continue;
        }
        let pose = srt.as_ref().map_or(Ok(true), |srt| fabriques::poser(srt.chemin(), &a_cote, None).map(|p| p.is_some()));
        let panne = (!matches!(pose, Ok(true))).then(|| dit!("Le fichier de ses sous-titres n'a pas pu être copié. Recommence.").into());
        return Ok((place, panne));
    }
    Err(refus(CodeErreur::DemandeInvalide, dit!("Cent fichiers portent déjà ce nom dans le dossier choisi. Ranges-en quelques-uns ailleurs, puis recommence.")))
}

/// Sur un disque qui le permet, le Mac ne double pas la place. Ailleurs, par morceaux, pour qu'un arrêt soit entendu.
fn dupliquer(depart: &Path, arrivee: &Path, arret: &AtomicBool) -> Result<(), Erreur> {
    if arret.load(Ordering::Relaxed) {
        return Err(arrete());
    }
    if cloner(depart, arrivee) {
        return Ok(());
    }
    par_morceaux(depart, arrivee, arret).map_err(|echec| echec.dire(""))
}

/// Le clonage du Mac, quand le disque le sait.
fn cloner(depart: &Path, arrivee: &Path) -> bool {
    #[cfg(test)]
    if SANS_CLONE.get() {
        return false;
    }
    #[cfg(target_os = "macos")]
    return File::open(depart).is_ok_and(|de| rustix::fs::fclonefileat(&de, rustix::fs::CWD, arrivee, rustix::fs::CloneFlags::empty()).is_ok());
    #[cfg(not(target_os = "macos"))]
    return Some((depart, arrivee)).is_none();
}

#[cfg(test)]
thread_local! { static SANS_CLONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

fn par_morceaux(depart: &Path, arrivee: &Path, arret: &AtomicBool) -> Result<(), Echec> {
    let (mut de, mut vers, mut morceau) = (File::open(depart)?, File::create_new(arrivee)?, vec![0; MORCEAU]);
    loop {
        if arret.load(Ordering::Relaxed) {
            return Err(Echec::Arrete);
        }
        match de.read(&mut morceau) {
            Ok(0) => return Ok(()),
            Ok(lus) => vers.write_all(&morceau[..lus])?,
            Err(panne) if panne.kind() == io::ErrorKind::Interrupted => {}
            Err(panne) => return Err(panne.into()),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le Mac clone : l'autre chemin, celui des autres disques, ne serait sinon jamais passé.
    #[test]
    fn par_morceaux_la_copie_est_identique_et_s_arrete_quand_on_le_demande() {
        let dossier = tempfile::tempdir().unwrap();
        let (de, vers, autre) = (dossier.path().join("semis"), dossier.path().join("copie"), dossier.path().join("autre"));
        let octets: Vec<u8> = (0..3 * MORCEAU + 17).map(|i| i as u8).collect();
        fs::write(&de, &octets).unwrap();
        assert!(par_morceaux(&de, &vers, &AtomicBool::new(false)).is_ok());
        assert_eq!(fs::read(&vers).unwrap(), octets);
        assert!(matches!(par_morceaux(&de, &autre, &AtomicBool::new(true)), Err(Echec::Arrete)));
    }

    #[test]
    fn un_arret_pendant_la_copie_ne_laisse_rien() {
        let (chez_elle, choisi) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let fait = chez_elle.path().join("jardin-finale.mp4");
        fs::write(&fait, "film").unwrap();
        let voulue = Voulue { donnees: chez_elle.path(), fait: &fait, nom: "jardin.mp4", terminaison: fabriques::FINALE, sous_titres: Some("On sème") };
        let rendu = copier(choisi.path(), &voulue, &AtomicBool::new(true), &|_| Ok(()));
        assert_eq!((rendu.lieu, rendu.panne.as_deref()), (None, Some("La copie a été arrêtée.")));
        assert_eq!(fs::read_dir(choisi.path()).unwrap().count(), 0);
    }

    /// Un autre disque : sur le Mac, le même dispense de la demander.
    #[cfg(unix)]
    #[test]
    fn le_disque_du_dossier_choisi_doit_avoir_la_place() {
        let choisi = tempfile::tempdir().unwrap();
        let ailleurs = choisi.path().join("absent");
        place::essai::place_libre(Some(0));
        let refus = verifier_la_place(choisi.path(), &ailleurs, 250_000_000, &[]).unwrap_err();
        place::essai::place_libre(None);
        assert_eq!(refus.message, "Il manque 0,4 Go sur le disque du dossier choisi. Libère de la place, ou choisis un autre dossier.");
    }

    /// exFAT : le même disque, mais la copie prend toute sa place.
    #[cfg(unix)]
    #[test]
    fn le_meme_disque_ne_dispense_de_la_place_que_s_il_clone() {
        let choisi = tempfile::tempdir().unwrap();
        SANS_CLONE.set(true);
        place::essai::place_libre(Some(0));
        let rendu = verifier_la_place(choisi.path(), choisi.path(), 250_000_000, &[]);
        place::essai::place_libre(None);
        SANS_CLONE.set(false);
        assert!(rendu.is_err());
        assert_eq!(fs::read_dir(choisi.path()).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn sur_le_meme_disque_la_copie_compte_avec_le_reste() {
        let choisi = tempfile::tempdir().unwrap();
        SANS_CLONE.set(true);
        place::essai::place_libre(Some(place::MARGE + 300));
        let rendu = verifier_la_place(choisi.path(), choisi.path(), 200, &[(choisi.path(), 200)]);
        place::essai::place_libre(None);
        SANS_CLONE.set(false);
        assert!(rendu.is_err());
    }
}
