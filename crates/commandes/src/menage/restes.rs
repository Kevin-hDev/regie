//! Ce que Régie garde pour elle, et de quoi le vider. Seuls partent des fichiers qu'elle a écrits.
use crate::chemins::{morceau, Sorte};
use crate::couvertures::empreinte_annoncee;
use crate::ecriture::effacer;
use crate::erreurs::disque;
use crate::historique::tout_oublier;
use crate::sources::relatif;
use crate::textes::versions::est_une_version;
use crate::Regie;
use crate::erreurs::refus;
use regie_formats::{CodeErreur, Erreur, Evenement, Fait, GenreTravail, MenageVu, Reste, Restes};
use regie_langues::dit;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Les fichiers d'un dossier et de ses sous-dossiers, sans suivre aucun lien. Absent : aucun.
fn fichiers(dossier: &Path) -> Result<Vec<PathBuf>, Erreur> {
    let mut fichiers = Vec::new();
    for entree in WalkDir::new(dossier).follow_links(false).follow_root_links(false) {
        match entree {
            Ok(entree) if entree.file_type().is_file() => fichiers.push(entree.into_path()),
            Ok(_) => {}
            Err(panne) => {
                let panne = std::io::Error::from(panne);
                if panne.kind() != ErrorKind::NotFound {
                    return Err(disque(panne));
                }
            }
        }
    }
    Ok(fichiers)
}

/// Un total à titre d'indication : ce qui ne se lit pas n'y compte pas, et ne cache pas le reste.
fn poids(dossier: &Path) -> u64 {
    let entrees = WalkDir::new(dossier).follow_links(false).follow_root_links(false).into_iter().filter_map(Result::ok);
    entrees.filter(|e| e.file_type().is_file()).filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum()
}

pub(crate) fn voir(regie: &Regie) -> Result<MenageVu, Erreur> {
    let racine = regie.etat()?.atelier(&regie.lieux.donnees)?.racine.clone();
    let mut versions = 0;
    for dossier in ["historique", "textes", "couvertures"] {
        versions += poids(&morceau(&racine, dossier, Sorte::Dossier)?);
    }
    let restes = Restes { cache: poids(&regie.medias.cache.dossier), copies: poids(&regie.medias.copies.dossier), versions };
    Ok(MenageVu { bilan: regie.menage.bilan_de(&racine).as_ref().map(|b| b.montrer()), restes })
}

pub(crate) fn vider(regie: &Regie, reste: Reste) -> Result<Fait, Erreur> {
    match reste {
        Reste::Cache => regie.medias.cache.vider().map_err(disque)?,
        // Une préparation en cours écrit et lit ces fichiers.
        Reste::Copies if [GenreTravail::PreparerMontage, GenreTravail::Export, GenreTravail::ImagesMontage].into_iter().any(|genre| regie.travaux.en_route(genre)) => {
            return Err(refus(CodeErreur::ChangeAilleurs, dit!("Un export ou une préparation est en cours. Attends la fin, puis recommence.")));
        }
        Reste::Copies => regie.medias.copies.vider().map_err(disque)?,
        Reste::Versions => {
            let mut etat = regie.etat()?;
            let racine = etat.atelier(&regie.lieux.donnees)?.racine.clone();
            // Annoncé même si le vidage s'arrête en route.
            etat.annonces.push(Evenement::Videos { videos: None });
            oublier_les_versions(&racine)?;
        }
    }
    Ok(Fait { action: None })
}

type Reconnaitre = fn(&str) -> bool;

/// L'historique d'abord : coupé ensuite, il reste des versions que plus rien ne demande, jamais une annulation impossible.
fn oublier_les_versions(atelier: &Path) -> Result<(), Erreur> {
    tout_oublier(atelier)?;
    let a_nous: [(&str, Reconnaitre); 2] = [("textes", est_une_version), ("couvertures", |r| empreinte_annoncee(r).is_some())];
    for (dossier, est_a_nous) in a_nous {
        for fichier in fichiers(&morceau(atelier, dossier, Sorte::Dossier)?)? {
            if relatif(atelier, &fichier).is_some_and(|r| est_a_nous(&r)) {
                effacer(&fichier).map_err(disque)?;
            }
        }
    }
    Ok(())
}
