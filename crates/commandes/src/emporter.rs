//! Un fichier que l'utilisateur emporte dans le dossier qu'il a choisi : entier ou absent, et sans rien y remplacer.
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas, retirer_temporaire};
use crate::erreurs::disque;
use crate::noms::nettoyer;
use crate::sources::nommer_libre;
use crate::travaux::{Suivi, Travaux};
use regie_formats::{Erreur, Exporte, GenreTravail};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `ecrire` crée le fichier à côté et le remet au disque ; il prend ensuite son nom, ou « nom 2 », sans rien remplacer.
/// Raté, il ne reste rien.
pub(crate) fn poser_entier(dossier: &Path, nom: &str, ecrire: impl FnOnce(&Path) -> Result<(), Erreur>) -> Result<PathBuf, Erreur> {
    effacer_les_restes(dossier).map_err(disque)?;
    let a_cote = nom_a_cote(dossier);
    let pose = ecrire(&a_cote).and_then(|()| pas().and_then(|()| nommer_libre(&a_cote, nom, dossier, |_| false)).map_err(disque));
    retirer_temporaire(&a_cote);
    pose
}

/// `nom` est nettoyé ici ; déjà pris, il devient « nom 2 ».
pub(crate) fn emporter(travaux: &Arc<Travaux>, dossier: &Path, nom: &str, ecrire: impl FnOnce(&Path, &Suivi<'_>) -> Result<(), Erreur>) -> Result<Exporte, Erreur> {
    travaux.sur_place(GenreTravail::Copie, |suivi| {
        let pose = poser_entier(dossier, &nettoyer(nom), |a_cote| ecrire(a_cote, suivi))?;
        Ok(Exporte { nom: pose.file_name().unwrap_or_default().to_string_lossy().into_owned() })
    })
}
