//! Les bruitages livrés avec Régie. Le catalogue est dans `bruitages_livres/`, une famille par fichier ; `bruitages/SOURCES.txt` en est tiré.
use crate::ecriture::ecrire;
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::reperes::empreinte;
use regie_formats::{BruitageLivre, CodeErreur, Erreur, Licence};
use regie_langues::dit;
use std::path::PathBuf;
use Licence::{Cc0, DomainePublic};

pub(crate) struct Livre {
    pub cle: &'static str,
    pub nom: &'static str,
    famille: &'static str,
    duree_s: f64,
    pub auteur: &'static str,
    pub licence: Licence,
    /// La page où il a été trouvé.
    pub source: &'static str,
    octets: &'static [u8],
}

macro_rules! livre {
    ($famille:expr, $cle:literal, $nom:expr, $duree_s:literal, $auteur:literal, $licence:ident, $source:literal) => {
        Livre { cle: $cle, nom: $nom, famille: $famille, duree_s: $duree_s, auteur: $auteur, licence: $licence, source: $source, octets: include_bytes!(concat!("../../bruitages/", $cle, ".mp3")) }
    };
}

mod ambiances;
mod clics;
mod droles;
mod gens;
mod impacts;
mod objets;
mod suspense;
mod transitions;

/// Dans l'ordre où l'écran les range : par famille, du plus court au plus long.
pub(crate) fn tous() -> Vec<Livre> {
    [transitions::liste(), impacts::liste(), suspense::liste(), clics::liste(), droles::liste(), objets::liste(), gens::liste(), ambiances::liste()].into_iter().flatten().collect()
}

pub(crate) fn trouver(cle: &str) -> Result<Livre, Erreur> {
    tous().into_iter().find(|livre| livre.cle == cle).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce bruitage n'est pas livré avec cette version de Régie. Choisis-en un autre.")))
}

pub(crate) fn lister(medias: &Medias) -> Result<Vec<BruitageLivre>, Erreur> {
    let vue = |livre: Livre| {
        let adresse = medias.adresse(livre.poser(medias)?);
        Ok(BruitageLivre { cle: livre.cle.into(), nom: livre.nom.into(), famille: livre.famille.into(), duree_s: livre.duree_s, adresse })
    };
    tous().into_iter().map(vue).collect()
}

impl Livre {
    /// Son fichier dans le cache, écrit s'il n'y est pas : la page ne lit, et la bibliothèque ne copie, que des fichiers.
    pub(crate) fn poser(&self, medias: &Medias) -> Result<PathBuf, Erreur> {
        let cle = empreinte(self.octets);
        match medias.cache.trouver(&cle, "mp3") {
            Some(la) => {
                medias.cache.servi(&la);
                Ok(la)
            }
            None => medias.cache.fabriquer(&cle, "mp3", |place| ecrire(place, self.octets)).map_err(disque),
        }
    }
}
