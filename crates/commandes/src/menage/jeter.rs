//! Jeter à la corbeille, fichier par fichier, chaque contrôle refait au moment du geste.
//! Aucun chemin de code n'efface ici un fichier de l'utilisateur.
use regie_langues::dit;
use super::proteges::{cites, identite, Proteges};
use super::{PanneCorbeille, Trouve};
use crate::atelier::Atelier;
use crate::chemins::pour_le_systeme;
use crate::erreurs::{fichier_introuvable, refus};
use crate::etat::Racines;
use crate::sources::{dans_le_nuage, Trace};
use crate::{cibles, fiches, montages, Regie};
use regie_formats::{Cible, CodeErreur, Erreur, Fiche, GenreTravail, Jetes, RefusJeter, VERSION_FICHE};
use std::path::{Path, PathBuf};

fn pas_dans_la_liste() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Ce fichier n'est plus dans la liste. Relance la recherche."))
}

fn a_change() -> Erreur {
    refus(CodeErreur::ChangeAilleurs, dit!("Ce fichier a changé depuis la recherche. Relance-la avant de le jeter."))
}

/// Ce que disent les fiches et les montages du disque, relus : un autre ordinateur a pu y passer. Un seul illisible, et on ne sait plus rien.
fn sur_le_disque(regie: &Regie, racines: &mut Racines) -> Result<Proteges, Erreur> {
    let (racine, memoire_entiere) = {
        let mut etat = regie.etat()?;
        let atelier: &Atelier = etat.atelier(&regie.lieux.donnees)?;
        (atelier.racine.clone(), atelier.fiches.illisibles.is_empty() && atelier.fiches.conflits.is_empty())
    };
    let lues = fiches::charger::<Fiche>(&racine)?;
    let entieres = lues.illisibles.is_empty() && lues.conflits.is_empty() && lues.par_id.values().all(|f| f.version <= VERSION_FICHE);
    if !memoire_entiere || !entieres {
        return Err(refus(CodeErreur::FichierIllisible, dit!("Une fiche de vidéo ne se lit pas : Régie ne sait plus quels fichiers elle utilise. Répare-la avant de jeter quoi que ce soit.")));
    }
    let montes = montages::charger(&racine)?;
    // Un montage d'une Régie plus récente refuse aussi : il peut désigner des fichiers d'une façon que celle-ci ne lit pas.
    // Celui d'une vidéo retirée ne protège rien : ce qu'il désigne se jette déjà quand il se lit.
    if let Some(fiche) = lues.par_id.values().find(|f| montes.contains_key(&f.id) && montages::modifiables(&racine, &f.id).is_err()) {
        return Err(refus(CodeErreur::FichierIllisible, &dit!("Régie ne peut pas lire en entier le montage de « {} », et ne sait pas s'il se sert de ce fichier. Ouvre ce montage pour voir quoi faire.", fiche.titre)));
    }
    Ok(Proteges::new(cites(&lues.par_id, &montes), racines))
}

/// Le chemin réel du fichier, s'il est encore celui que la recherche a lu. Un lien à sa place ne compte pas.
fn present(regie: &Regie, trouve: &Trouve) -> Result<PathBuf, Erreur> {
    let Cible::Source { source, chemin } = &trouve.vu.fichier else { return Err(pas_dans_la_liste()) };
    let sources = regie.etat()?.sources();
    if sources.racine(source)?.join(chemin).symlink_metadata().is_ok_and(|m| m.is_symlink()) {
        return Err(fichier_introuvable());
    }
    let reel = cibles::chemin(regie, &trouve.vu.fichier).map_err(|e| if e.code == CodeErreur::Introuvable { a_change() } else { e })?;
    let infos = reel.metadata().map_err(|_| a_change())?;
    if !infos.is_file() || Trace::new(&infos) != trouve.trace {
        return Err(a_change());
    }
    Ok(reel)
}

/// Un autre fichier que `jete`, avec le même contenu qu'à la recherche, et dont le contenu est bien sur cet ordinateur.
fn reste_un_exemplaire(regie: &Regie, autres: &[Trouve], jete: &Path) -> bool {
    let jete = identite(jete);
    autres.iter().any(|autre| present(regie, autre).is_ok_and(|reel| identite(&reel) != jete && reel.metadata().is_ok_and(|m| !dans_le_nuage(&m))))
}

/// Rend le poids parti.
fn un(regie: &Regie, racine: &Path, cible: &Cible, sur_disque: &Proteges, racines: &mut Racines) -> Result<u64, Erreur> {
    let corbeille = regie.corbeille.as_ref().ok_or_else(pas_de_corbeille)?;
    let (trouve, autres) = regie.menage.bilan_de(racine).as_ref().and_then(|b| b.trouver(cible)).ok_or_else(pas_dans_la_liste)?;
    let reel = present(regie, &trouve)?;
    let Cible::Source { source, chemin } = cible else { return Err(pas_dans_la_liste()) };
    let en_memoire = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        cites(&atelier.fiches.par_id, &atelier.montages)
    };
    let en_memoire = Proteges::new(en_memoire, racines);
    let fichier = identite(&reel).ok_or_else(a_change)?;
    if let Some(titre) = en_memoire.titre(source, chemin, &reel, &fichier).or_else(|| sur_disque.titre(source, chemin, &reel, &fichier)) {
        return Err(refus(CodeErreur::Occupe, &dit!("La vidéo « {titre} » s'en sert.")));
    }
    if autres.is_some_and(|autres| !reste_un_exemplaire(regie, &autres, &reel)) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("C'est le dernier exemplaire : Régie le garde.")));
    }
    corbeille(&pour_le_systeme(reel)).map_err(|panne| match panne {
        PanneCorbeille::Absente => refus(CodeErreur::Disque, dit!("Ce disque n'a pas de corbeille. Montre le fichier dans son dossier pour l'effacer toi-même.")),
        PanneCorbeille::Refusee => refus(CodeErreur::Disque, dit!("L'ordinateur a refusé de jeter ce fichier. Vérifie qu'il n'est pas ouvert ailleurs, puis recommence.")),
    })?;
    if let Some(bilan) = regie.menage.bilan_de(racine).as_mut() {
        bilan.retirer(cible);
    }
    Ok(trouve.trace.octets)
}

fn pas_de_corbeille() -> Erreur {
    refus(CodeErreur::ProgrammeAbsent, dit!("Régie ne sait pas encore jeter un fichier sur cet ordinateur. Montre-le dans son dossier, puis jette-le de là."))
}

/// Un refus n'arrête pas les suivants.
pub(crate) fn jeter(regie: &Regie, cibles: &[Cible]) -> Result<Jetes, Erreur> {
    if regie.corbeille.is_none() {
        return Err(pas_de_corbeille());
    }
    regie.travaux.sans_attendre(GenreTravail::Jeter, |suivi| {
        let _un_a_la_fois = regie.menage.geste.lock().unwrap_or_else(|e| e.into_inner());
        let mut racines = Racines::new(regie.etat()?.sources());
        let sur_disque = sur_le_disque(regie, &mut racines)?;
        let racine = regie.etat()?.atelier(&regie.lieux.donnees)?.racine.clone();
        let mut jetes = Jetes { nombre: 0, octets: 0, refus: Vec::new() };
        for (rang, cible) in cibles.iter().enumerate() {
            // Arrêté entre deux fichiers : ce qui est parti reste dit.
            if suivi.continuer().is_err() {
                break;
            }
            match un(regie, &racine, cible, &sur_disque, &mut racines) {
                Ok(octets) => (jetes.nombre, jetes.octets) = (jetes.nombre + 1, jetes.octets + octets),
                Err(e) => {
                    let nom = match cible {
                        Cible::Source { chemin, .. } => chemin.rsplit('/').next().unwrap_or(chemin),
                        _ => dit!("Ce fichier"),
                    };
                    jetes.refus.push(RefusJeter { nom: nom.into(), message: e.message });
                }
            }
            suivi.avancer((rang + 1) as f64 / cibles.len() as f64);
        }
        if let Some(bilan) = regie.menage.bilan_de(&racine).as_mut() {
            bilan.elaguer();
        }
        Ok(jetes)
    })
}
