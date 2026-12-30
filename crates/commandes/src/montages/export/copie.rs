//! La seconde copie, dans le dossier que l'utilisateur a choisi pour l'export. La vidéo, elle, reste rangée avec la sienne : la
//! fiche la suit là. Aucun fichier du dossier choisi n'est remplacé.
use crate::erreurs::{disque, refus};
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
        Err(_) => return Err(refus(CodeErreur::Introuvable, dit!("Le dossier choisi pour l'export est introuvable. Rebranche son disque, ou choisis-en un autre."))),
    }
    if meme_dossier(&dossier, sans_choix) {
        return Ok(None);
    }
    EnCours::nouveau(&dossier).and_then(|essai| File::create_new(essai.chemin()).map(drop))
        .map_err(|_| refus(CodeErreur::Disque, dit!("Régie ne peut pas écrire dans le dossier choisi. Choisis-en un autre.")))?;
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

/// Sur le même disque, le Mac copie sans prendre de place : rien à exiger de plus.
pub(super) fn verifier_la_place(dossier: &Path, video: &Path, octets: u64) -> Result<(), Erreur> {
    if cfg!(target_os = "macos") && place::meme_disque(dossier, video) {
        return Ok(());
    }
    match place::manque(&[(dossier, octets)]) {
        0 => Ok(()),
        manque => Err(refus(CodeErreur::Disque, &dit!("Il manque {} Go sur le disque du dossier choisi. Libère de la place, ou choisis un autre dossier.", place::en_go(manque)))),
    }
}

pub(super) struct Voulue<'v> {
    /// Le fichier exporté, à sa place chez sa vidéo.
    pub fait: &'v Path,
    /// Le nom demandé, avec l'extension de la vidéo de départ : il prend la même terminaison et les mêmes numéros qu'elle.
    pub nom: &'v str,
    pub terminaison: Terminaison,
    pub sous_titres: Option<&'v str>,
}

/// L'export est déjà réussi : une copie ratée se dit, sans le défaire.
pub(super) fn copier(dossier: &Path, voulue: &Voulue<'_>, arret: &AtomicBool) -> CopieExport {
    match poser(dossier, voulue, arret) {
        Ok((place, panne)) => CopieExport { lieu: place.into_os_string().into_string().ok(), panne },
        Err(panne) => {
            let message = if panne.code == CodeErreur::Arrete { dit!("La copie a été arrêtée.").into() } else { panne.message };
            CopieExport { lieu: None, panne: Some(message) }
        }
    }
}

/// Rend la place prise, et ce qui a manqué à côté d'elle.
fn poser(dossier: &Path, voulue: &Voulue<'_>, arret: &AtomicBool) -> Result<(PathBuf, Option<String>), Erreur> {
    let en_cours = EnCours::nouveau(dossier).map_err(disque)?;
    dupliquer(voulue.fait, en_cours.chemin(), arret)?;
    let srt = voulue.sous_titres.map(|texte| EnCours::nouveau(dossier).and_then(|srt| fs::write(srt.chemin(), texte).map(|()| srt))).transpose().map_err(disque)?;
    let nommage = Fabrication { racine: dossier, depart: voulue.nom, terminaison: voulue.terminaison, ancienne: None };
    for rang in 1..=NOMS_MAX {
        let place = dossier.join(nommage.nom(rang));
        let a_cote = place.with_extension("srt");
        // Un `.srt` déjà là serait lu avec la copie, qu'elle en ait un ou non.
        if a_cote.symlink_metadata().is_ok() || fabriques::poser(en_cours.chemin(), &place, None).map_err(disque)?.is_none() {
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
    #[cfg(target_os = "macos")]
    if File::open(depart).is_ok_and(|de| rustix::fs::fclonefileat(&de, rustix::fs::CWD, arrivee, rustix::fs::CloneFlags::empty()).is_ok()) {
        return Ok(());
    }
    par_morceaux(depart, arrivee, arret).map_err(|echec| echec.dire(""))
}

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
        let voulue = Voulue { fait: &fait, nom: "jardin.mp4", terminaison: fabriques::FINALE, sous_titres: Some("On sème") };
        let rendu = copier(choisi.path(), &voulue, &AtomicBool::new(true));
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
        let refus = verifier_la_place(choisi.path(), &ailleurs, 250_000_000).unwrap_err();
        place::essai::place_libre(None);
        assert_eq!(refus.message, "Il manque 0,4 Go sur le disque du dossier choisi. Libère de la place, ou choisis un autre dossier.");
    }
}
