//! Vérifie une demande à son arrivée, une seule fois : longueurs, bornes, valeurs permises. Les chemins se vérifient sur le disque.
use crate::{bornes::*, Action, CodeErreur, Erreur, ListeEtapes, Point};
use std::collections::HashSet;

fn refus(message: &str) -> Erreur {
    Erreur::new(CodeErreur::DemandeInvalide, message)
}

fn nom(texte: &str, quoi: &str) -> Result<(), Erreur> {
    if texte.trim().is_empty() {
        return Err(refus(&format!("{quoi} ne peut pas être vide.")));
    }
    if texte.chars().count() > NOM_CARACTERES || texte.chars().any(char::is_control) {
        return Err(refus(&format!("{quoi} est trop long, ou contient un caractère interdit. {NOM_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

fn chemin(texte: &str) -> Result<(), Erreur> {
    if texte.is_empty() || texte.len() > CHEMIN_CARACTERES || texte.contains('\0') {
        return Err(refus("Ce fichier ne peut pas être désigné."));
    }
    Ok(())
}

fn message(texte: &str) -> Result<(), Erreur> {
    if texte.trim().is_empty() {
        return Err(refus("Écris quelque chose avant d'enregistrer."));
    }
    if texte.chars().count() > RETOUR_CARACTERES {
        return Err(refus(&format!("Ce texte est trop long : {RETOUR_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

fn point(point: &Option<Point>) -> Result<(), Erreur> {
    match point {
        Some(p) if !(0.0..=1.0).contains(&p.x) || !(0.0..=1.0).contains(&p.y) => Err(refus("Cet endroit est hors de l'image.")),
        _ => Ok(()),
    }
}

fn lieux(lieux: &[String]) -> Result<(), Erreur> {
    if lieux.is_empty() || lieux.len() > DEPOT_FICHIERS {
        return Err(refus(&format!("Dépose entre 1 et {DEPOT_FICHIERS} fichiers à la fois.")));
    }
    lieux.iter().try_for_each(|lieu| chemin(lieu))
}

pub(crate) fn listes(listes: &[ListeEtapes]) -> Result<(), Erreur> {
    if listes.is_empty() || listes.len() > LISTES_MAX {
        return Err(refus(&format!("Il faut entre 1 et {LISTES_MAX} listes d'étapes.")));
    }
    let mut vues = HashSet::new();
    for liste in listes {
        nom(&liste.nom, "Le nom de la liste")?;
        if !(ETAPES_MIN..=ETAPES_MAX).contains(&liste.etapes.len()) {
            return Err(refus(&format!("Une liste a entre {ETAPES_MIN} et {ETAPES_MAX} étapes.")));
        }
        if !vues.insert(&liste.id) {
            return Err(refus("Deux listes portent le même identifiant."));
        }
        let mut etapes = HashSet::new();
        for etape in &liste.etapes {
            nom(&etape.nom, "Le nom de l'étape")?;
            if !etapes.insert(&etape.id) || etape.exigences.iter().collect::<HashSet<_>>().len() != etape.exigences.len() {
                return Err(refus("Une étape ou une de ses conditions est en double."));
            }
        }
    }
    Ok(())
}

impl Action {
    pub fn verifier(&self) -> Result<(), Erreur> {
        match self {
            Self::Demarrage {} | Self::Videos {} | Self::Historique {} | Self::Travaux {} | Self::RelireSources {} | Self::EssayerExemple {} | Self::QuitterExemple {} => Ok(()),
            Self::Video { .. } | Self::RetirerSource { .. } | Self::RetirerRetour { .. } | Self::ArreterTravail { .. } | Self::Annuler { .. } => Ok(()),
            Self::LireTexte { chemin: c, .. } | Self::LireVersion { chemin: c, .. } | Self::PreparerLecture { chemin: c, .. } => chemin(c),
            Self::Rechercher { texte } if texte.chars().count() > RECHERCHE_CARACTERES => Err(refus("Cette recherche est trop longue.")),
            Self::Rechercher { .. } => Ok(()),
            Self::ChoisirAtelier { lieu, .. } | Self::RetrouverAtelier { lieu } | Self::ExaminerSource { lieu, .. } | Self::RetrouverSource { lieu, .. } => chemin(lieu),
            Self::AjouterSource { lieu, nom: n, .. } => chemin(lieu).and_then(|()| nom(n, "Le nom de la source")),
            Self::ExaminerDepot { lieux: l } | Self::CopierDansAtelier { lieux: l } => lieux(l),
            Self::ChangerListes { listes: l } => listes(l),
            Self::Classer { videos, .. } | Self::RetirerVideos { videos } if videos.is_empty() || videos.len() > VIDEOS_MAX => Err(refus("Choisis au moins une vidéo.")),
            Self::Classer { .. } | Self::RetirerVideos { .. } => Ok(()),
            Self::Renommer { titre, .. } => nom(titre, "Le titre"),
            Self::Designer { chemin: c, .. } => c.as_deref().map_or(Ok(()), chemin),
            Self::AjouterRetour { instant_s, texte, point: p, .. } => {
                if !(0.0..=INSTANT_MAX_S).contains(instant_s) {
                    return Err(refus("Cette seconde n'existe pas dans la vidéo."));
                }
                message(texte).and_then(|()| point(p))
            }
            Self::ModifierRetour { texte, etat, reponse, .. } => {
                if texte.is_none() && etat.is_none() && reponse.is_none() {
                    return Err(refus("Rien à changer dans ce retour."));
                }
                [texte, reponse].into_iter().flatten().try_for_each(|t| message(t))
            }
            Self::EcrireTexte { chemin: c, contenu, .. } => {
                if contenu.len() > TEXTE_OCTETS {
                    return Err(refus("Ce texte est trop gros : 20 Mo au plus."));
                }
                chemin(c)
            }
            Self::CreerTexte { nom: n, .. } => nom(n, "Le nom du fichier"),
        }
    }
}
