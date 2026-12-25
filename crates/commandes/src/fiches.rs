//! `fiches/<id>.json` : lire, ranger ce qui n'en est pas une, préparer une écriture.
use crate::atelier::PRINCIPAL;
use crate::chemins::{lire_morceau, morceau, Sorte};
use crate::erreurs::{change_ailleurs, disque, trop_recent};
use crate::fusion::fusionner;
use crate::horloge::maintenant;
use crate::reperes::{empreinte, inconnu};
use regie_formats::bornes::{FICHES_OCTETS, FICHE_OCTETS, VIDEOS_MAX};
use regie_formats::{CodeErreur, Erreur, Fiche, Id, VERSION_FICHE};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const SIGNALES_MAX: usize = 100;

#[derive(Default)]
pub(crate) struct Fiches {
    pub par_id: BTreeMap<Id, Fiche>,
    /// Ce qu'elles pèsent sur le disque.
    pub octets: u64,
    pub illisibles: Vec<String>,
    pub conflits: Vec<String>,
}

pub(crate) fn chemin(id: &Id) -> String {
    format!("fiches/{id}.json")
}

/// Absente : `None`. Présente mais illisible : erreur, on ne l'écrasera pas.
pub(crate) fn lire(atelier: &Path, id: &Id) -> Result<Option<Fiche>, Erreur> {
    lire_encore(atelier, id, &mut { FICHE_OCTETS })
}

/// Pour en lire beaucoup. `reste` : ce qu'on peut encore lire en tout ; ce qui n'y tient plus n'est pas ouvert, et passe pour illisible.
pub(crate) fn lire_encore(atelier: &Path, id: &Id, reste: &mut u64) -> Result<Option<Fiche>, Erreur> {
    let Some(octets) = lire_morceau(atelier, &chemin(id), FICHE_OCTETS.min(*reste))? else { return Ok(None) };
    *reste -= octets.len() as u64;
    let lue = serde_json::from_slice(&octets).ok().filter(|fiche: &Fiche| fiche.verifier().is_ok());
    lue.map(Some).ok_or_else(|| Erreur::new(CodeErreur::FichierIllisible, "La fiche de cette vidéo est illisible. Récupère une copie de sauvegarde du dossier de Régie."))
}

pub(crate) fn charger(atelier: &Path) -> Result<Fiches, Erreur> {
    charger_au_plus(atelier, FICHES_OCTETS)
}

fn signaler(liste: &mut Vec<String>, nom: String) {
    if liste.len() < SIGNALES_MAX {
        liste.push(nom);
    }
}

fn charger_au_plus(atelier: &Path, max: u64) -> Result<Fiches, Erreur> {
    let (mut rendu, mut reste) = (Fiches::default(), max);
    // Les copies « en conflit » d'`atelier.json` se posent à la racine.
    for nom in noms(atelier)? {
        if nom.starts_with("atelier") && nom.ends_with(".json") && nom != PRINCIPAL {
            signaler(&mut rendu.conflits, nom);
        }
    }
    for nom in noms(&morceau(atelier, "fiches", Sorte::Dossier)?)? {
        let Some(souche) = nom.strip_suffix(".json") else { continue };
        // Une vraie fiche porte le nom de son identifiant : tout autre nom est la copie d'un service de synchronisation.
        let Ok(id) = Id::try_from(souche.to_owned()) else {
            signaler(&mut rendu.conflits, nom);
            continue;
        };
        if rendu.par_id.len() == VIDEOS_MAX {
            signaler(&mut rendu.illisibles, nom);
            continue;
        }
        match lire_encore(atelier, &id, &mut reste) {
            Ok(Some(fiche)) if fiche.id != id => signaler(&mut rendu.conflits, nom),
            Ok(Some(fiche)) => {
                rendu.par_id.insert(id, fiche);
            }
            Ok(None) => {}
            Err(_) => signaler(&mut rendu.illisibles, nom),
        }
    }
    rendu.octets = max - reste;
    Ok(rendu)
}

/// Les fichiers que Régie a nommés elle-même dans un dossier de l'atelier, triés. Tout le reste n'est pas à elle.
pub(crate) fn ids(atelier: &Path, dossier: &str, extension: &str) -> Result<Vec<Id>, Erreur> {
    let dossier = morceau(atelier, dossier, Sorte::Dossier)?;
    let ordinaire = |nom: &String| dossier.join(nom).symlink_metadata().is_ok_and(|infos| infos.is_file());
    Ok(noms(&dossier)?.iter().filter(|nom| ordinaire(nom)).filter_map(|nom| Id::try_from(nom.strip_suffix(extension)?.to_owned()).ok()).collect())
}

/// Les fichiers visibles d'un dossier, triés ; vide s'il n'existe pas.
fn noms(dossier: &Path) -> Result<Vec<String>, Erreur> {
    let entrees = match fs::read_dir(dossier) {
        Ok(e) => e,
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(panne) => return Err(disque(panne)),
    };
    let mut noms = Vec::new();
    for entree in entrees {
        let nom = entree.map_err(disque)?.file_name().to_string_lossy().into_owned();
        if !nom.starts_with('.') {
            noms.push(nom);
        }
    }
    noms.sort();
    Ok(noms)
}

/// L'empreinte du contenu, sans le numéro ni la date d'écriture : annuler rend le même état sous un autre numéro.
/// Sans les repères non plus : une relecture les reprend, et cela n'empêche pas d'annuler ce qui précède.
pub(crate) fn trace(fiche: &Fiche) -> Result<String, Erreur> {
    let mut nue = Fiche { revision: 0, modifiee_le: String::new(), ..fiche.clone() };
    nue.pieces.values_mut().for_each(|p| p.repere = inconnu(0));
    serde_json::to_vec(&nue).map(|o| empreinte(&o)).map_err(|e| disque(e.into()))
}

/// La fiche à écrire. `base` : celle qu'on avait lue ; `sur_disque` : celle qui vient d'être relue.
pub(crate) fn reposer(base: Option<&Fiche>, voulue: &Fiche, sur_disque: Option<&Fiche>) -> Result<Fiche, Erreur> {
    if sur_disque.is_some_and(|d| d.version > VERSION_FICHE) {
        return Err(trop_recent());
    }
    let mut rendue = match (base, sur_disque) {
        (Some(base), Some(sur_disque)) if base != sur_disque => {
            let en_valeur = |f: &Fiche| serde_json::to_value(Fiche { revision: 0, modifiee_le: String::new(), ..f.clone() }).map_err(|e| disque(e.into()));
            let fusion = fusionner(&en_valeur(base)?, &en_valeur(voulue)?, &en_valeur(sur_disque)?).ok_or_else(change_ailleurs)?;
            serde_json::from_value(fusion).map_err(|_| change_ailleurs())?
        }
        // Effacée ou réapparue ailleurs.
        (Some(_), None) | (None, Some(_)) => return Err(change_ailleurs()),
        _ => voulue.clone(),
    };
    rendue.revision = sur_disque.map_or(voulue.revision, |d| d.revision).saturating_add(1);
    rendue.modifiee_le = maintenant();
    // Réunir deux ordinateurs peut dépasser ce qu'aucun n'aurait écrit seul : ce qui ne se relirait pas ne s'écrit pas.
    rendue.verifier()?;
    Ok(rendue)
}

#[cfg(test)]
mod essais {
    use super::*;
    use regie_formats::bornes::RETOURS_MAX;
    use regie_formats::{Auteur, Etape, EtatRetour, Piece, Retour, Role};

    fn id(nom: &str) -> Id {
        Id::try_from(nom.to_owned()).unwrap()
    }

    fn fiche(nom: &str, retours: usize) -> Fiche {
        let retour = |i: usize| Retour {
            id: crate::horloge::nouvel_id(), instant_s: 12.345 + i as f64, texte: "Le texte arrive trop tard sur la voix, avance-le d'une demi-seconde et agrandis-le un peu. ".repeat(2), point: Some(regie_formats::Point { x: 0.512_345, y: 0.312_345 }),
            etat: EtatRetour::Fait, reponse: Some("Avancé d'une demi-seconde, et agrandi.".into()), par: Auteur::Ia, cree_le: maintenant(),
        };
        let piece = |nom: &str| Piece { chemin: format!("2026/12/2026-12-25-une-video-au-nom-assez-long/publication/{nom}"), repere: inconnu(123_456_789), choisi: false };
        Fiche {
            version: VERSION_FICHE, id: id(nom), revision: 1, titre: "Une vidéo au nom assez long pour tenir sur deux lignes".into(), source: id("s"), dossier: "2026/12/2026-12-25-une-video-au-nom-assez-long".into(),
            pieces: [(Role::Regarder, piece("video.mp4")), (Role::Couverture, piece("couverture.jpg")), (Role::Script, piece("script.txt")), (Role::Legende, piece("legende.txt"))].into(),
            ecartes: Default::default(), etape: Etape::Publiee, retours: (0..retours).map(retour).collect(), musique: Default::default(), legendes: Default::default(), fabriques: Default::default(), creee_le: maintenant(), modifiee_le: maintenant(),
        }
    }

    #[test]
    fn toutes_les_videos_a_cinquante_retours_chacune_se_chargent() {
        let texte = serde_json::to_string_pretty(&fiche("a", 50)).unwrap();
        println!("5 000 fiches à cinquante retours : {} Mo", (texte.len() * VIDEOS_MAX) >> 20);
        assert!((texte.len() * VIDEOS_MAX) as u64 <= FICHES_OCTETS);
        // Et une seule, pleine, tient dans la sienne, même tout en caractères de quatre octets.
        let plein = |r: Retour| Retour { texte: "🎬".repeat(2_000), reponse: Some("🎬".repeat(2_000)), ..r };
        let pleine = Fiche { retours: fiche("a", RETOURS_MAX).retours.into_iter().map(plein).collect(), ..fiche("a", 0) };
        pleine.verifier().unwrap();
        assert!(serde_json::to_string_pretty(&pleine).unwrap().len() as u64 <= FICHE_OCTETS);
    }

    #[test]
    fn au_dela_du_total_une_fiche_est_signalee_sans_etre_ouverte() {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir(dossier.path().join("fiches")).unwrap();
        let mut total = 0;
        for nom in ["a", "b", "c"] {
            let texte = serde_json::to_string_pretty(&fiche(nom, 1)).unwrap();
            total += texte.len() as u64;
            fs::write(dossier.path().join(chemin(&id(nom))), texte).unwrap();
        }
        let toutes = charger_au_plus(dossier.path(), total).unwrap();
        assert_eq!((toutes.par_id.len(), toutes.octets, toutes.illisibles.len()), (3, total, 0));
        let moins = charger_au_plus(dossier.path(), total - 1).unwrap();
        assert_eq!((moins.par_id.len(), moins.illisibles), (2, vec!["c.json".to_owned()]));
    }
}
