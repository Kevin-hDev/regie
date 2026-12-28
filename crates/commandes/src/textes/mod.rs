//! Les scripts et les légendes : les seuls fichiers de l'utilisateur que Régie modifie, à sa demande.
pub(crate) mod codage;
mod creation;
pub(crate) mod versions;

pub(crate) use creation::{creer, nom_permis, nom_reserve, SIGNES_REFUSES};

use regie_langues::dit;
use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::chemins::{lire_borne, lire_morceau, poids};
use crate::ecriture::ecrire;
use crate::erreurs::{disque, fichier_introuvable, refus, trop_recent};
use crate::etat::Sources;
use crate::historique::{self, Defaire, Entree};
use crate::horloge::maintenant;
use crate::reperes::empreinte;
use codage::{decoder, encoder, Codage};
use regie_formats::bornes::{IA_VERSIONS_PAR_TEXTE, TEXTE_OCTETS};
use regie_formats::{Auteur, CodeErreur, Erreur, Id, TexteEcrit, TexteLu, VERSION_ATELIER};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

// Ce qu'un autre programme ferait au même moment.
#[cfg(test)]
thread_local! { pub(crate) static AVANT_D_ECRIRE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) }; }

pub(crate) fn est_texte(chemin: &Path) -> bool {
    chemin.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("txt") || e.eq_ignore_ascii_case("md"))
}

fn trop_gros() -> Erreur {
    refus(CodeErreur::FichierIllisible, dit!("Ce texte est trop gros pour Régie : 20 Mo au plus. Ouvre-le dans un autre programme."))
}

/// Le seul accès aux textes de l'utilisateur, pour les montrer comme pour les remettre dans un état d'avant.
pub(crate) fn ouvrir(atelier: &Atelier, sources: &Sources, video: &Id, chemin: &str) -> Result<(PathBuf, Vec<u8>), Erreur> {
    let fichier = sources.fichier(atelier.video(video)?, chemin)?;
    // Le nom demandé et le fichier réel derrière un lien doivent tous deux être des textes.
    if !est_texte(Path::new(chemin)) || !est_texte(&fichier) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Régie ne lit que les textes en .txt ou .md.")));
    }
    let octets = lire_borne(&fichier, TEXTE_OCTETS as u64).map_err(|panne| match panne.kind() {
        ErrorKind::FileTooLarge => trop_gros(),
        ErrorKind::InvalidInput => fichier_introuvable(),
        _ => disque(panne),
    })?;
    Ok((fichier, octets))
}

pub(crate) fn lire(atelier: &Atelier, sources: &Sources, video: &Id, chemin: &str) -> Result<TexteLu, Erreur> {
    let (_, octets) = ouvrir(atelier, sources, video, chemin)?;
    let lu = decoder(&octets);
    Ok(TexteLu { modifiable: lu.codage != Codage::Autre, contenu: lu.contenu, empreinte: empreinte(&octets), versions: versions::lister(atelier, video, chemin)? })
}

pub(crate) fn lire_version(atelier: &Atelier, video: &Id, chemin: &str, version: &Id) -> Result<String, Erreur> {
    atelier.video(video)?;
    let octets = lire_morceau(&atelier.racine, &versions::fichier(video, chemin, version), TEXTE_OCTETS as u64)?;
    let octets = octets.ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette ancienne version n'est plus gardée. Choisis-en une autre.")))?;
    Ok(decoder(&octets).contenu)
}

pub(crate) fn ecrire_texte(atelier: &mut Atelier, sources: &Sources, video: &Id, chemin: &str, contenu: &str, attendue: &str) -> Result<TexteEcrit, Erreur> {
    let (fichier, ancien) = ouvrir(atelier, sources, video, chemin)?;
    let actuelle = empreinte(&ancien);
    let lu = decoder(&ancien);
    if actuelle != attendue {
        return Ok(TexteEcrit::ChangeAilleurs { sur_le_disque: lu.contenu, empreinte: actuelle });
    }
    if atelier.fiche.version > VERSION_ATELIER {
        return Err(trop_recent());
    }
    let nouveau = encoder(contenu, lu.codage, lu.fin);
    let nouveau = nouveau.ok_or_else(|| refus(CodeErreur::FichierIllisible, dit!("Ce fichier a un codage ancien que Régie ne réécrit pas, pour ne pas l'abîmer. Enregistre-le en UTF-8 dans un autre programme.")))?;
    if nouveau.len() > TEXTE_OCTETS {
        return Err(trop_gros());
    }
    let apres = empreinte(&nouveau);
    if apres != actuelle {
        let note = noter(atelier, video, chemin, &ancien, &apres)?;
        #[cfg(test)]
        AVANT_D_ECRIRE.take().into_iter().for_each(|geste| geste());
        // Enregistré par un autre programme pendant que la note s'écrivait, il n'est dans aucune version : on n'y touche pas.
        let relu = ouvrir(atelier, sources, video, chemin).map(|(_, octets)| octets);
        if relu.as_ref().map_or(true, |relu| empreinte(relu) != actuelle) {
            match &note.prolongee {
                Some(avant) => historique::reecrire(atelier, avant)?,
                None => oublier(atelier, &note.entree)?,
            }
            return relu.map(|relu| TexteEcrit::ChangeAilleurs { empreinte: empreinte(&relu), sur_le_disque: decoder(&relu).contenu });
        }
        ecrire(&fichier, &nouveau).map_err(disque)?;
        // Revenu à son état de départ, il n'y a plus rien à annuler.
        if let Some(panne) = revient(&note.entree, &apres).then(|| oublier(atelier, &note.entree).err()).flatten() {
            eprintln!("action sans effet restée dans l'historique : {:?}", panne.code);
        }
    }
    Ok(TexteEcrit::Ecrit { empreinte: apres })
}

/// L'action et la version qu'elle gardait : sans elle, cette version occuperait une place pour rien.
fn oublier(atelier: &Atelier, entree: &Entree) -> Result<(), Erreur> {
    historique::oublier(atelier, entree)?;
    entree.defaire.iter().try_for_each(|d| match d {
        Defaire::Texte { video, chemin, version, .. } => versions::retirer(atelier, video, chemin, version),
        _ => Ok(()),
    })
}

/// L'action que cette écriture prolonge, au lieu d'en faire une autre. Une suite d'écritures de Régie en moins d'une minute
/// n'en fait qu'une, sinon l'enregistrement automatique viderait les 20 versions. Sans la version qu'elle rendrait, elle ne garde
/// plus rien : la prolonger perdrait aussi le texte d'à présent.
fn suite(atelier: &Atelier, video: &Id, chemin: &str, actuelle: &str) -> Result<Option<Entree>, Erreur> {
    let gardee = |version: &Id| poids(&atelier.racine, &versions::fichier(video, chemin, version)).is_some();
    let continue_ = |entree: &Entree| entree.defaire.iter().any(|d| matches!(d, Defaire::Texte { video: v, chemin: c, version, apres, avant } if v == video && c == chemin && (apres == actuelle || avant.iter().any(|a| a == actuelle)) && gardee(version)));
    Ok(historique::derniere(atelier)?.filter(continue_))
}

/// Une IA garde ses dix dernières récritures d'affilée : au-delà, les deux plus anciennes qui se suivent n'en font plus qu'une.
/// Sinon, en alternant deux textes, elle chasserait celui de l'utilisateur ; et sa dernière reste entière, pour que
/// « Annuler » rende le texte d'avant elle.
fn fondre(atelier: &Atelier, video: &Id, chemin: &str) -> Result<(), Erreur> {
    let siennes = historique::recritures_d_une_ia(atelier, video, IA_VERSIONS_PAR_TEXTE, |d| matches!(d, Defaire::Texte { chemin: c, .. } if c == chemin))?;
    if siennes.len() < IA_VERSIONS_PAR_TEXTE {
        return Ok(());
    }
    for paire in siennes.windows(2).rev() {
        let [seconde, premiere] = paire else { continue };
        let ([Defaire::Texte { apres: dernier, avant: milieu, .. }], [Defaire::Texte { version, apres, avant, .. }]) = (&seconde.defaire[..], &premiere.defaire[..]) else { continue };
        let Some(debut) = avant.first().filter(|_| milieu.first() == Some(apres)) else { continue };
        if debut == dernier {
            // L'une défait l'autre : ensemble, elles n'ont rien à annuler.
            oublier(atelier, seconde)?;
            return oublier(atelier, premiere);
        }
        // Coupée avant que la seconde s'oublie, tout s'annule encore : la seconde, puis la première depuis le texte du milieu.
        let defaire = Defaire::Texte { video: video.clone(), chemin: chemin.into(), version: version.clone(), apres: dernier.clone(), avant: vec![debut.clone(), apres.clone()] };
        historique::reecrire(atelier, &Entree { le: seconde.le.clone(), defaire: vec![defaire], ..premiere.clone() })?;
        return oublier(atelier, seconde);
    }
    Ok(())
}

/// L'action rendrait ce texte-là.
fn revient(entree: &Entree, texte: &str) -> bool {
    matches!(&entree.defaire[..], [Defaire::Texte { avant, .. }] if avant.first().is_some_and(|a| a == texte))
}

struct Note {
    entree: Entree,
    /// L'action telle qu'elle était, si celle-ci la prolonge.
    prolongee: Option<Entree>,
}

/// La version d'avant et l'entrée d'historique, écrites avant le texte.
fn noter(atelier: &mut Atelier, video: &Id, chemin: &str, ancien: &[u8], apres: &str) -> Result<Note, Erreur> {
    let actuelle = empreinte(ancien);
    // Ce que fait une IA se dit et s'annule toujours : revenue au départ, son écriture est une action de plus.
    if let Some(prolongee) = suite(atelier, video, chemin, &actuelle)?.filter(|e| e.par == Auteur::Utilisateur || !revient(e, apres)) {
        let mut entree = prolongee.clone();
        for morceau in &mut entree.defaire {
            if let Defaire::Texte { apres: a, avant, .. } = morceau {
                apres.clone_into(a);
                avant.truncate(1);
                avant.push(actuelle.clone());
            }
        }
        entree.le = maintenant();
        historique::reecrire(atelier, &entree)?;
        versions::signer(atelier, video, chemin, auteur() == Auteur::Ia, apres)?;
        return Ok(Note { entree, prolongee: Some(prolongee) });
    }
    if auteur() == Auteur::Ia {
        fondre(atelier, video, chemin)?;
    }
    let version = versions::garder(atelier, video, chemin, ancien)?;
    versions::borner(atelier, video, chemin, None)?;
    let defaire = Defaire::Texte { video: video.clone(), chemin: chemin.into(), version, apres: apres.into(), avant: vec![actuelle] };
    let entree = Entree::nouvelle(dit!("Texte modifié"), Some(video.clone()), vec![defaire]);
    historique::inscrire(atelier, entree.clone(), Vec::new())?;
    versions::signer(atelier, video, chemin, auteur() == Auteur::Ia, apres)?;
    Ok(Note { entree, prolongee: None })
}
