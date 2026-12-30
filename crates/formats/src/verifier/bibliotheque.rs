use regie_langues::dit;
use super::{chemin, message, nom, noms_courts, refus};
use crate::{bornes::*, ChampElement, Element, Erreur, Id, Licence, LicenceNotee, Rayon, SonDesigne};
use std::collections::{BTreeSet, HashSet};

/// Vide permis : ce champ peut se compléter plus tard.
fn facultatif(texte: &str, quoi: &str) -> Result<(), Erreur> {
    if texte.is_empty() { Ok(()) } else { nom(texte, quoi) }
}

/// Il s'ouvrira dans le navigateur de l'utilisateur.
pub(super) fn lien(texte: &str) -> Result<(), Erreur> {
    let entier = |suite: &str| !suite.is_empty() && texte.chars().count() <= LIEN_CARACTERES && !suite.chars().any(|c| c.is_whitespace() || c.is_control());
    if texte.is_empty() || texte.strip_prefix("https://").is_some_and(entier) {
        Ok(())
    } else {
        Err(refus(&dit!("Ce lien doit commencer par https://, sans espace, et tenir en {LIEN_CARACTERES} caractères.")))
    }
}

/// AAAA-MM-JJ, et ce jour existe.
pub(super) fn jour(texte: &str) -> bool {
    let chiffres = texte.len() == 10 && texte.bytes().enumerate().all(|(rang, o)| if rang == 4 || rang == 7 { o == b'-' } else { o.is_ascii_digit() });
    let nombre = |de: usize, a: usize| texte.get(de..a).and_then(|t| t.parse::<u32>().ok()).unwrap_or(0);
    let (annee, mois, jour) = if chiffres { (nombre(0, 4), nombre(5, 7), nombre(8, 10)) } else { return false };
    let dernier = match mois {
        2 if annee.is_multiple_of(4) && (!annee.is_multiple_of(100) || annee.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    (1..=dernier).contains(&jour)
}

fn licence(notee: &LicenceNotee) -> Result<(), Erreur> {
    if notee.licence == Licence::Autre {
        nom(&notee.precision, dit!("Le nom de cette licence"))?;
    } else {
        facultatif(&notee.precision, dit!("La précision"))?;
    }
    match &notee.fin {
        Some(fin) if !jour(fin) => Err(refus(dit!("La date de fin de la licence n'existe pas."))),
        _ => Ok(()),
    }
}

pub(super) fn etiquettes(etiquettes: &BTreeSet<String>) -> Result<(), Erreur> {
    let saine = |e: &String| !e.trim().is_empty() && e.chars().count() <= ETIQUETTE_CARACTERES && !e.chars().any(char::is_control);
    if etiquettes.len() <= ETIQUETTES_MAX && etiquettes.iter().all(saine) {
        Ok(())
    } else {
        Err(refus(&dit!("{ETIQUETTES_MAX} étiquettes au plus, de {ETIQUETTE_CARACTERES} caractères chacune.")))
    }
}

impl ChampElement {
    pub(super) fn verifier(&self) -> Result<(), Erreur> {
        match self {
            Self::Titre { texte } => nom(texte, dit!("Le titre")),
            Self::Auteur { texte } => facultatif(texte, dit!("Le nom de l'auteur")),
            Self::Lien { texte } => lien(texte),
            Self::Credit { texte } if texte.is_empty() => Ok(()),
            Self::Credit { texte } => message(texte),
            Self::Etiquettes { etiquettes: e } => etiquettes(e),
            Self::Licence { licence: notee } => notee.as_ref().map_or(Ok(()), licence),
            Self::Rayon { .. } | Self::ContentId { .. } => Ok(()),
        }
    }
}

impl Element {
    /// Des plafonds seulement, comme pour une fiche.
    pub fn verifier(&self) -> Result<(), Erreur> {
        if self.preuves.len() > PREUVES_MAX || self.reclamations.len() > RECLAMATIONS_MAX || self.etiquettes.len() > ETIQUETTES_MAX {
            return Err(refus(&dit!("Un élément a {PREUVES_MAX} preuves, {RECLAMATIONS_MAX} réclamations et {ETIQUETTES_MAX} étiquettes au plus. Retires-en, puis recommence.")));
        }
        let propres = [&self.titre, &self.auteur, &self.fichier, &self.empreinte, &self.cree_le, &self.modifie_le].into_iter().chain(&self.etiquettes);
        let des_preuves = self.preuves.iter().flat_map(|p| [&p.nom, &p.fichier, &p.empreinte, &p.ajoutee_le]);
        let de_la_licence = self.licence.iter().flat_map(|l| std::iter::once(&l.precision).chain(&l.fin));
        let codecs = self.mesures.iter().flat_map(|m| m.codec_video.iter().chain(&m.codec_son));
        let noms = propres.chain(des_preuves).chain(de_la_licence).chain(codecs).chain(self.reclamations.iter().map(|r| &r.cree_le));
        let mut textes = std::iter::once(&self.credit).chain(self.reclamations.iter().map(|r| &r.texte));
        if noms_courts(noms) && textes.all(|t| t.chars().count() <= RETOUR_CARACTERES) && self.lien.chars().count() <= LIEN_CARACTERES {
            Ok(())
        } else {
            Err(refus(dit!("Un texte de cet élément est trop long. Raccourcis-le, puis recommence.")))
        }
    }
}

pub(super) fn elements(elements: &[Id]) -> Result<(), Erreur> {
    let uniques = elements.iter().collect::<HashSet<_>>().len();
    if (1..=ELEMENTS_MAX).contains(&uniques) && uniques == elements.len() {
        Ok(())
    } else {
        Err(refus(dit!("Choisis au moins un élément de la bibliothèque.")))
    }
}

pub(super) fn retraits(sons: &[SonDesigne]) -> Result<(), Erreur> {
    if sons.is_empty() || sons.len() > DEPOT_FICHIERS {
        return Err(refus(&dit!("Choisis entre 1 et {DEPOT_FICHIERS} sons à la fois.")));
    }
    sons.iter().try_for_each(|son| chemin(&son.chemin))
}

/// Que chaque son a bien été trouvé, et qu'il est resté dans son dossier, se vérifie au moment de le prendre.
pub(super) fn sons(rayon: Rayon, sons: &[SonDesigne]) -> Result<(), Erreur> {
    if rayon == Rayon::Image {
        return Err(refus(dit!("Un son ne se range pas avec les images.")));
    }
    if sons.is_empty() || sons.len() > DEPOT_FICHIERS {
        return Err(refus(&dit!("Choisis entre 1 et {DEPOT_FICHIERS} sons à la fois.")));
    }
    sons.iter().try_for_each(|son| chemin(&son.chemin))
}
