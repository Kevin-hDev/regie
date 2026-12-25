//! Les scripts et les légendes : les seuls fichiers de l'utilisateur que Régie modifie, à sa demande.
pub(crate) mod codage;
mod creation;
pub(crate) mod versions;

pub(crate) use creation::{creer, nom_permis, SIGNES_REFUSES};

use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::chemins::{lire_borne, lire_morceau};
use crate::ecriture::ecrire;
use crate::erreurs::{disque, fichier_introuvable, refus, trop_recent};
use crate::etat::Sources;
use crate::historique::{self, Defaire, Entree};
use crate::horloge::{maintenant, millis, millis_de};
use crate::reperes::empreinte;
use codage::{decoder, encoder, Codage};
use regie_formats::bornes::TEXTE_OCTETS;
use regie_formats::{CodeErreur, Erreur, Id, TexteEcrit, TexteLu, VERSION_ATELIER};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) const REGROUPEES_MS: u64 = 60_000;

pub(crate) fn est_texte(chemin: &Path) -> bool {
    chemin.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("txt") || e.eq_ignore_ascii_case("md"))
}

fn trop_gros() -> Erreur {
    refus(CodeErreur::FichierIllisible, "Ce texte est trop gros pour Régie : 20 Mo au plus. Ouvre-le dans un autre programme.")
}

/// Le seul accès aux textes de l'utilisateur, pour les montrer comme pour les remettre dans un état d'avant.
pub(crate) fn ouvrir(atelier: &Atelier, sources: &Sources, video: &Id, chemin: &str) -> Result<(PathBuf, Vec<u8>), Erreur> {
    let fichier = sources.fichier(atelier.video(video)?, chemin)?;
    // Le nom demandé et le fichier réel derrière un lien doivent tous deux être des textes.
    if !est_texte(Path::new(chemin)) || !est_texte(&fichier) {
        return Err(refus(CodeErreur::DemandeInvalide, "Régie ne lit que les textes en .txt ou .md."));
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
    let octets = octets.ok_or_else(|| refus(CodeErreur::Introuvable, "Cette ancienne version n'est plus gardée. Choisis-en une autre."))?;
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
    let nouveau = nouveau.ok_or_else(|| refus(CodeErreur::FichierIllisible, "Ce fichier a un codage ancien que Régie ne réécrit pas, pour ne pas l'abîmer. Enregistre-le en UTF-8 dans un autre programme."))?;
    if nouveau.len() > TEXTE_OCTETS {
        return Err(trop_gros());
    }
    let apres = empreinte(&nouveau);
    if apres != actuelle {
        let sans_effet = noter(atelier, video, chemin, &ancien, &apres)?;
        ecrire(&fichier, &nouveau).map_err(disque)?;
        if let Some(panne) = sans_effet.and_then(|entree| historique::oublier(atelier, &entree).err()) {
            eprintln!("action sans effet restée dans l'historique : {:?}", panne.code);
        }
    }
    Ok(TexteEcrit::Ecrit { empreinte: apres })
}

/// La version d'avant et l'entrée d'historique, écrites avant le texte. Une suite d'écritures de Régie
/// en moins d'une minute n'en fait qu'une, sinon l'enregistrement automatique viderait les 20 versions.
/// Rend l'action à oublier une fois le texte écrit, s'il revient à son état de départ : l'annuler ne ferait rien.
fn noter(atelier: &mut Atelier, video: &Id, chemin: &str, ancien: &[u8], apres: &str) -> Result<Option<Entree>, Erreur> {
    let actuelle = empreinte(ancien);
    let suite = historique::derniere(atelier)?.filter(|entree| {
        let meme = entree.defaire.iter().any(|d| matches!(d, Defaire::Texte { video: v, chemin: c, apres: a, avant, .. } if v == video && c == chemin && (*a == actuelle || avant.contains(&actuelle))));
        meme && entree.par == auteur() && millis().saturating_sub(millis_de(&entree.id)) < REGROUPEES_MS
    });
    if let Some(mut entree) = suite {
        for morceau in &mut entree.defaire {
            if let Defaire::Texte { apres: a, avant, .. } = morceau {
                apres.clone_into(a);
                avant.truncate(1);
                avant.push(actuelle.clone());
            }
        }
        entree.le = maintenant();
        historique::reecrire(atelier, &entree)?;
        let revenu = matches!(&entree.defaire[..], [Defaire::Texte { avant, .. }] if avant.first().is_some_and(|a| a == apres));
        return Ok(revenu.then_some(entree));
    }
    let version = versions::garder(atelier, video, chemin, ancien)?;
    versions::borner(atelier, video, chemin, None)?;
    let defaire = Defaire::Texte { video: video.clone(), chemin: chemin.into(), version, apres: apres.into(), avant: vec![actuelle] };
    historique::inscrire(atelier, Entree::nouvelle("Texte modifié", Some(video.clone()), vec![defaire]), Vec::new())?;
    Ok(None)
}
