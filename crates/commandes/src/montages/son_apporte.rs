//! Un son que Régie apporte elle-même, une prise de voix ou un bruitage livré : rangé dans la bibliothèque et posé dans le
//! montage, d'un seul geste annulable.
use super::apporter::media_de;
use super::copies::Preparation;
use super::garder::modifiables;
use super::sans_montage;
use crate::atelier::Atelier;
use crate::bibliotheque::Apport;
use crate::erreurs::change_ailleurs;
use crate::etat::ouvrir;
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::travaux::Suivi;
use regie_formats::{Element, Erreur, Evenement, Id, MediaMontage, Montage, Rayon};
use std::path::PathBuf;

/// Le montage de cette vidéo, s'il peut changer.
pub(super) fn montage(atelier: &Atelier, video: &Id) -> Result<Montage, Erreur> {
    atelier.video(video)?;
    modifiables(&atelier.racine, video)?.ok_or_else(sans_montage)
}

pub(super) struct SonApporte<'a> {
    pub preparation: &'a Preparation,
    pub video: &'a Id,
    pub rayon: Rayon,
    pub chemin: PathBuf,
    /// Le nom qu'il prend dans son rayon.
    pub fichier: &'a str,
}

impl SonApporte<'_> {
    /// `habiller` : la fiche d'un son qui entre dans la bibliothèque. `composer` : le montage d'après, et ce que l'historique en dit.
    pub(super) fn poser(self, suivi: &Suivi<'_>, habiller: impl FnOnce(&mut Element), composer: impl FnOnce(&Montage, MediaMontage, Rayon) -> Result<(Montage, String), Erreur>) -> Result<(), Erreur> {
        let Self { preparation, video, rayon, chemin, fichier } = self;
        let (racine, connus) = {
            let mut etat = ouvrir(&preparation.etat)?;
            let atelier = etat.atelier(&preparation.donnees)?;
            (atelier.racine.clone(), atelier.elements.par_id.clone())
        };
        let apport = Apport::recevoir(&preparation.medias, suivi, rayon, &racine, connus, chemin, fichier)?;

        let mut etat = ouvrir(&preparation.etat)?;
        let atelier = etat.atelier(&preparation.donnees)?;
        if atelier.racine != racine {
            return Err(change_ailleurs());
        }
        let avant = montage(atelier, video)?;
        suivi.continuer()?;
        let (element, neuf, mut posee) = apport.inscrire(atelier, habiller)?;
        let (apres, quoi) = composer(&avant, media_de(&element)?, element.rayon)?;
        let changements = neuf.into_iter().chain([Changement::Montage(video.clone(), Some(Box::new(apres)))]).collect();
        let inscrite = inscrire(atelier, Entree::nouvelle(quoi, Some(video.clone()), Vec::new()), changements);
        if inscrite.is_ok() || en_suspens(atelier) {
            posee.garder();
        }
        inscrite?;
        drop(etat);
        preparation.medias.annoncer(Evenement::Bibliotheque);
        preparation.dire_et_preparer(video, suivi);
        Ok(())
    }
}
