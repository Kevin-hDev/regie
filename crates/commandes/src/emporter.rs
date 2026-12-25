//! Un fichier que l'utilisateur emporte dans le dossier qu'il a choisi : entier ou absent, et sans rien y remplacer.
use crate::bibliotheque::nettoyer;
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas, retirer_temporaire};
use crate::erreurs::disque;
use crate::sources::nommer_libre;
use crate::travaux::{Suivi, Travaux};
use regie_formats::{Erreur, Exporte, GenreTravail};
use std::path::Path;
use std::sync::Arc;

/// `nom` est nettoyé ici ; déjà pris, il devient « nom 2 ». `ecrire` crée le fichier et le remet au disque.
pub(crate) fn emporter(travaux: &Arc<Travaux>, dossier: &Path, nom: &str, ecrire: impl FnOnce(&Path, &Suivi<'_>) -> Result<(), Erreur>) -> Result<Exporte, Erreur> {
    travaux.sur_place(GenreTravail::Copie, |suivi| {
        effacer_les_restes(dossier).map_err(disque)?;
        let a_cote = nom_a_cote(dossier);
        let pose = ecrire(&a_cote, suivi).and_then(|()| pas().and_then(|()| nommer_libre(&a_cote, &nettoyer(nom), dossier)).map_err(disque));
        retirer_temporaire(&a_cote);
        Ok(Exporte { nom: pose?.file_name().unwrap_or_default().to_string_lossy().into_owned() })
    })
}
