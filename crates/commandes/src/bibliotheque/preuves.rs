//! Les preuves d'un élément : copiées telles quelles, jamais ouvertes par Régie, rangées sous le nom de leur empreinte.
use regie_langues::dit;
use super::chantier::Chantier;
use super::examiner::{lisible, Refus};
use super::fichiers::{dans, dossier_des_preuves, identifiant, present, preuve};
use super::{changer, connu};
use crate::atelier::Atelier;
use crate::ecriture::retirer_temporaire;
use crate::erreurs::refus;
use crate::historique::en_suspens;
use crate::horloge::{maintenant, nouvel_id};
use crate::cache::Cache;
use crate::medias::empreinte_lue;
use crate::programmes::Echec;
use crate::sources::{dupliquer, Depart};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::{NOM_CARACTERES, PREUVES_MAX, PREUVE_OCTETS};
use regie_formats::{CodeErreur, Element, Erreur, Evenement, Fait, GenreTravail, Id, Preuve};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

const EXTENSION: usize = 10;

struct Copie {
    nom: String,
    /// Celui de son empreinte.
    fichier: String,
    empreinte: String,
    octets: u64,
    /// `None` : un fichier intact porte déjà ce nom.
    a_cote: Option<PathBuf>,
    /// Les noms sous lesquels l'élément en a déjà une copie intacte.
    intactes: Vec<String>,
}

pub(crate) fn ajouter(regie: &Regie, id: &Id, lieux: &[String]) -> Result<Fait, Erreur> {
    let (chemins, racine, element) = {
        let mut etat = regie.etat()?;
        let chemins = lieux.iter().map(|l| etat.autorisations.exiger(l)).collect::<Result<Vec<_>, _>>()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (chemins, atelier.racine.clone(), connu(atelier, id)?.clone())
    };
    let seul = chemins.len() == 1;
    let departs = chemins.into_iter().map(|c| lisible(c, PREUVE_OCTETS)).collect::<Result<Vec<_>, _>>().map_err(|ecart| dire(ecart, seul))?;
    let total = departs.iter().map(|d| d.trace.octets).sum::<u64>().max(1);
    regie.travaux.sur_place(GenreTravail::Copie, |suivi| {
        let mut chantier = Chantier::ouvrir(&racine)?;
        let (mut copies, mut faits) = (Vec::<Copie>::with_capacity(departs.len()), 0);
        for depart in departs {
            faits += depart.trace.octets;
            let copie = copier(regie, suivi, &mut chantier, (&racine, &element), depart).map_err(|ecart| dire(ecart, seul))?;
            if copies.iter().all(|c| c.empreinte != copie.empreinte) {
                copies.push(copie);
            }
            suivi.avancer(faits as f64 / total as f64);
        }
        ranger(regie, &racine, id, chantier, copies)
    })
}

/// La réponse ne sait pas dire « celles-ci oui, celle-là non » : une seule de refusée, et aucune n'entre.
fn dire(ecart: Refus, seul: bool) -> Erreur {
    match ecart {
        Refus::Lui(phrase) if seul => refus(CodeErreur::FichierIllisible, &phrase),
        Refus::Lui(phrase) => refus(CodeErreur::FichierIllisible, &dit!("Aucune preuve n'a été ajoutée, à cause d'un de ces fichiers. {phrase}")),
        Refus::Tous(erreur) => erreur,
    }
}

fn copier(regie: &Regie, suivi: &Suivi<'_>, chantier: &mut Chantier, (racine, element): (&Path, &Element), depart: Depart) -> Result<Copie, Refus> {
    let a_cote = chantier.a_cote();
    let mut calcul = Sha256::new();
    dupliquer(&depart, &a_cote, |morceau| {
        calcul.update(morceau);
        suivi.continuer()
    })?;
    let empreinte = calcul.finalize().iter().map(|o| format!("{o:02x}")).collect::<String>();
    let extension: String = depart.nom.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).filter(|e| e.len() <= EXTENSION && e.bytes().all(|o| o.is_ascii_alphanumeric())).unwrap_or_default();
    let fichier = if extension.is_empty() { identifiant(&empreinte)?.to_string() } else { format!("{}.{extension}", identifiant(&empreinte)?) };
    let intacte = |place| est_intacte(&regie.medias.cache, place, &empreinte, depart.trace.octets, suivi.arret);
    let pose = intacte(dans(racine, &dossier_des_preuves(&element.id), &fichier))?;
    let mut intactes = Vec::new();
    for connue in element.preuves.iter().filter(|p| p.empreinte == empreinte) {
        if intacte(preuve(racine, &element.id, connue))? {
            intactes.push(connue.fichier.clone());
        }
    }
    if pose {
        retirer_temporaire(&a_cote);
    }
    let nom: String = depart.chemin.file_name().unwrap_or_default().to_string_lossy().chars().map(|c| if c.is_control() { '_' } else { c }).take(NOM_CARACTERES).collect();
    Ok(Copie { nom, fichier, empreinte, octets: depart.trace.octets, a_cote: (!pose).then_some(a_cote), intactes })
}

/// Là, sur cet ordinateur, et son contenu est bien celui attendu.
pub(super) fn est_intacte(cache: &Cache, place: Result<PathBuf, Erreur>, attendue: &str, octets: u64, arret: &AtomicBool) -> Result<bool, Erreur> {
    let Some(la) = present(place, octets).filter(|p| !p.en_ligne) else { return Ok(false) };
    match empreinte_lue(cache, &la.chemin, la.trace, arret) {
        Ok(lue) => Ok(lue == attendue),
        Err(Echec::Arrete) => Err(crate::programmes::arrete()),
        // Illisible : elle sera remplacée.
        Err(_) => Ok(false),
    }
}

fn ranger(regie: &Regie, racine: &Path, id: &Id, mut chantier: Chantier, copies: Vec<Copie>) -> Result<Fait, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    if atelier.racine != *racine {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Tu as changé de dossier de Régie pendant la copie. Ajoute à nouveau tes preuves.")));
    }
    let connues = connu(atelier, id)?.preuves.clone();
    let nouvelles = copies.iter().filter(|c| connues.iter().all(|p| p.empreinte != c.empreinte)).count();
    if connues.len() + nouvelles > PREUVES_MAX {
        return Err(refus(CodeErreur::Plein, &dit!("Un élément garde {PREUVES_MAX} preuves au plus, et il en a déjà {}. Retires-en, puis recommence.", connues.len())));
    }
    let mut reparees = false;
    for copie in &copies {
        let deja = connues.iter().find(|p| p.empreinte == copie.empreinte);
        if deja.is_some_and(|p| copie.intactes.contains(&p.fichier)) {
            continue;
        }
        if let Some(a_cote) = &copie.a_cote {
            chantier.poser_preuve(id, &copie.fichier, a_cote)?;
            reparees |= deja.is_some();
        }
    }
    let quoi = if nouvelles > 1 { dit!("{nouvelles} preuves ajoutées") } else { dit!("Preuve ajoutée").into() };
    let fait = changer(atelier, id, quoi, |element| {
        for copie in copies {
            match element.preuves.iter_mut().find(|p| p.empreinte == copie.empreinte) {
                Some(deja) if copie.intactes.contains(&deja.fichier) => {}
                Some(deja) => deja.fichier = copie.fichier,
                None => element.preuves.push(Preuve { id: nouvel_id(), nom: copie.nom, fichier: copie.fichier, empreinte: copie.empreinte, octets: copie.octets, ajoutee_le: maintenant() }),
            }
        }
        Ok(())
    });
    if fait.is_ok() || en_suspens(atelier) {
        chantier.garder();
    }
    let fait = fait?;
    if fait.action.is_some() || reparees {
        etat.annonces.push(Evenement::Bibliotheque);
    }
    Ok(fait)
}

/// Son fichier reste : annuler la ramène.
pub(crate) fn retirer(atelier: &mut Atelier, element: &Id, preuve: &Id) -> Result<Fait, Erreur> {
    changer(atelier, element, dit!("Preuve retirée"), |element| {
        let rang = element.preuves.iter().position(|p| p.id == *preuve).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette preuve n'est plus là.")))?;
        element.preuves.remove(rang);
        Ok(())
    })
}
