//! Une prise finie : convertie, rangée en « Voix » dans la bibliothèque et posée dans le montage, d'un seul geste annulable.
use super::{Provisoire, Sortie};
use crate::erreurs::refus;
use crate::horloge::ici;
use crate::medias::{patience, wav::CALE};
use crate::montages::copies::Preparation;
use crate::montages::poser::composer;
use crate::montages::{changer::{appliquer, plus_la}, son_apporte::{montage, SonApporte}};
use crate::programmes::executer;
use crate::travaux::Suivi;
use crate::{Programmes, Regie};
use regie_formats::bornes::PRISE_S;
use regie_formats::{ChangementMontage, CodeErreur, Erreur, GenreTravail, Id, MediaMontage, Montage, Partie, Rayon, Travail, Volume};
use regie_langues::dit;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Une prise finie, et où elle va.
pub(crate) struct APoser {
    preparation: Preparation,
    sortie: Sortie,
    /// Ce que le micro a rendu.
    brut: PathBuf,
    video: Id,
    a_s: f64,
    remplace: Option<Id>,
    titre: String,
}

pub(crate) fn finir(regie: &Regie, prise: &Id, video: Id, a_s: f64, remplace: Option<Id>) -> Result<Travail, Erreur> {
    lancer(regie, preparer(regie, prise, video, a_s, remplace)?)
}

pub(crate) fn lancer(regie: &Regie, a_poser: APoser) -> Result<Travail, Erreur> {
    regie.travaux.lancer(GenreTravail::AjouterAuMontage, Some(a_poser.video.clone()), None, move |suivi| a_poser.faire(suivi).map(|()| None))
}

/// Sur le fil de l'essai : les coupures ne valent que sur le leur.
#[cfg(test)]
pub(crate) fn finir_sur_place(regie: &Regie, prise: &Id, video: &Id, a_s: f64) -> Result<(), Erreur> {
    let a_poser = preparer(regie, prise, video.clone(), a_s, None)?;
    regie.travaux.sur_place(GenreTravail::AjouterAuMontage, |suivi| a_poser.faire(suivi))
}

/// Refusée ici, la prise reste : la page peut recommencer. Vide, elle part.
pub(crate) fn preparer(regie: &Regie, prise: &Id, video: Id, a_s: f64, remplace: Option<Id>) -> Result<APoser, Erreur> {
    {
        let mut etat = regie.etat()?;
        let montage = montage(etat.atelier(&regie.lieux.donnees)?, &video)?;
        remplace.as_ref().map(|id| voix(&montage, id)).transpose()?;
    }
    regie.travaux.place_pour(1)?;
    let prise = regie.prises.sortir(prise)?;
    if prise.fin == 0 {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Rien n'a été enregistré. Vérifie ton micro, puis recommence.")));
    }
    let titre = titre(&prise.le, regie.ordinateur.as_ref().map_or(0, |ordinateur| ordinateur.decalage_s()));
    let (brut, sortie) = (prise.chemin.0.clone(), Sortie { prises: Arc::clone(&regie.prises), prise: Some(prise) });
    Ok(APoser { preparation: Preparation::de(regie), sortie, brut, video, a_s, remplace, titre })
}

/// Le son d'une piste de voix, et sa piste.
fn voix<'m>(montage: &'m Montage, id: &Id) -> Result<(&'m Id, &'m Partie), Erreur> {
    let trouvee = montage.pistes.iter().filter(|p| p.sorte == Rayon::Voix).find_map(|p| Some((&p.id, p.parties.iter().find(|s| s.id == *id)?)));
    trouvee.ok_or_else(plus_la)
}

impl APoser {
    fn faire(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        self.ranger(suivi)?;
        self.sortie.prise = None;
        Ok(())
    }

    fn ranger(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let Self { preparation, brut, video, a_s, remplace, titre, .. } = self;
        let wav = Provisoire(brut.with_extension("wav"));
        convertir(&preparation.medias.programmes, brut, &wav.0, suivi)?;
        let son = SonApporte { preparation, video, rayon: Rayon::Voix, chemin: wav.0.clone(), fichier: &format!("{titre}.wav") };
        son.poser(suivi, |element| element.titre.clone_from(titre), |avant, media, rayon| match remplace {
            Some(ancienne) => Ok((remplacer(avant, ancienne, media, *a_s)?, dit!("Voix enregistrée de nouveau").into())),
            None => Ok((composer(avant, vec![(media, rayon)], Some(*a_s), None)?.0, dit!("Voix enregistrée").into())),
        })
    }
}

fn convertir(programmes: &Programmes, prise: &Path, sortie: &Path, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    let mut commande = programmes.ffmpeg()?;
    commande.arg("-i").arg(prise).args(["-map", "0:a:0", "-af", CALE, "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le", "-t", &PRISE_S.to_string(), "-f", "wav"]).arg(sortie);
    executer(commande, patience(f64::from(PRISE_S)), suivi.arret, |_| {}).map_err(|e| e.dire(dit!("Régie n'arrive pas à lire cette prise de voix. Recommence l'enregistrement.")))
}

/// La nouvelle prise garde l'identifiant, la piste et le volume de l'ancienne ; entière, à l'instant où elle a commencé.
fn remplacer(avant: &Montage, id: &Id, media: MediaMontage, a_s: f64) -> Result<Montage, Erreur> {
    let (piste, ancienne) = voix(avant, id)?;
    let volume = match ancienne.volume {
        Volume::Constant(db) => db,
        // Ses points suivaient les mots de l'ancienne.
        Volume::Points(_) => 0.0,
    };
    let son = Partie { morceau: media.id.clone(), debut_s: a_s, depart_s: 0.0, duree_s: None, volume: Volume::Constant(volume), ..ancienne.clone() };
    let geste = ChangementMontage::PoserSon { piste: piste.clone(), son };
    let mut apres = avant.clone();
    if apres.media(&media.id).is_none() {
        apres.medias.push(media);
    }
    appliquer(&apres, true, &[geste])
}

/// « Voix du 29 décembre, 14 h 32 »
fn titre(le: &str, decalage_s: i32) -> String {
    let Some(le) = ici(le, decalage_s) else { return dit!("Voix enregistrée").into() };
    let mois = [dit!("janvier"), dit!("février"), dit!("mars"), dit!("avril"), dit!("mai"), dit!("juin"), dit!("juillet"), dit!("août"), dit!("septembre"), dit!("octobre"), dit!("novembre"), dit!("décembre")];
    let (jour, mois, heure, minute) = (le.day(), mois[usize::from(u8::from(le.month())) - 1], le.hour(), format!("{:02}", le.minute()));
    dit!("Voix du {jour} {mois}, {heure} h {minute}")
}
