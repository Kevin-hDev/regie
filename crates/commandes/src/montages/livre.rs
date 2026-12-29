//! Un bruitage livré avec Régie, posé dans un montage. La première fois, il entre dans la bibliothèque avec sa licence.
use super::copies::Preparation;
use super::poser::composer;
use super::son_apporte::{montage, SonApporte};
use crate::bruitages_livres::{trouver, Livre};
use crate::erreurs::refus;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Element, Erreur, GenreTravail, Id, Licence, LicenceNotee, Rayon, Travail};
use regie_langues::dit;

struct APoser {
    preparation: Preparation,
    livre: Livre,
    video: Id,
    a_s: f64,
}

pub(super) fn poser(regie: &Regie, video: Id, cle: &Id, a_s: Option<f64>) -> Result<Travail, Erreur> {
    let a_poser = preparer(regie, video.clone(), cle, a_s)?;
    regie.travaux.lancer(GenreTravail::AjouterAuMontage, Some(video), None, move |suivi| a_poser.faire(suivi).map(|()| None))
}

/// Sur le fil de l'essai : les coupures ne valent que sur le leur.
#[cfg(test)]
pub(crate) fn poser_sur_place(regie: &Regie, video: &Id, cle: &Id, a_s: f64) -> Result<(), Erreur> {
    let a_poser = preparer(regie, video.clone(), cle, Some(a_s))?;
    regie.travaux.sur_place(GenreTravail::AjouterAuMontage, |suivi| a_poser.faire(suivi))
}

fn preparer(regie: &Regie, video: Id, cle: &Id, a_s: Option<f64>) -> Result<APoser, Erreur> {
    let livre = trouver(cle.as_str())?;
    let a_s = a_s.ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Un son de la bibliothèque se pose à un instant : glisse-le sur les pistes.")))?;
    let mut etat = regie.etat()?;
    montage(etat.atelier(&regie.lieux.donnees)?, &video)?;
    Ok(APoser { preparation: Preparation::de(regie), livre, video, a_s })
}

impl APoser {
    fn faire(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let Self { preparation, livre, video, a_s } = self;
        let chemin = livre.poser(&preparation.medias)?;
        let habiller = |element: &mut Element| {
            element.titre = livre.nom.into();
            element.auteur = livre.auteur.into();
            element.lien = livre.page();
            element.licence = Some(LicenceNotee { licence: Licence::Cc0, version_cc: Default::default(), precision: String::new(), fin: None });
        };
        let son = SonApporte { preparation, video, rayon: Rayon::Bruitage, chemin, fichier: &format!("{}.mp3", livre.nom) };
        son.poser(suivi, habiller, |avant, media, rayon| composer(avant, vec![(media, rayon)], Some(*a_s), None))
    }
}
