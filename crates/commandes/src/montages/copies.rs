//! Ce qu'un montage lit à la place de ses fichiers, et le travail qui fabrique ces copies.
use super::garder::modifiables;
use super::prets::{nommer_la_copie, son, vitesses, Situe};
use super::vue::Ouvert;
use crate::etat::{ouvrir, Etat};
use crate::medias::{bande, illisible, legere, sonde, wav, Image, Medias, Sonde};
use crate::pose::Avancee;
use crate::programmes::Echec;
use crate::travaux::Suivi;
use crate::{Erreur, Regie};
use regie_formats::{Evenement, Genre, GenreTravail, Id, MediaMontage, Montage, Travail};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub(crate) enum Lisible {
    /// La page lit le fichier de départ.
    Directement,
    ParCopie,
}

/// Au-delà, l'image lue par la page se verrait en retard sur le son préparé par FFmpeg.
const DEPART_MAX_S: f64 = 0.01;

/// H.264 8 bits 4:2:0 en couleurs ordinaires, dans un MP4 ou un MOV qui commence à zéro ; le HEVC de même sur Mac. Le reste, la page ne le lit pas.
pub(crate) fn lisible(sonde: &Sonde, sur_mac: bool) -> Lisible {
    let Some(images) = sonde.images() else { return Lisible::ParCopie };
    let codec = images.codec == "h264" || sur_mac && images.codec == "hevc";
    let ordinaire = matches!(images.points, "yuv420p" | "yuvj420p") && !legere::hdr(images.transfert);
    let a_zero = images.depart_s.abs() <= DEPART_MAX_S;
    if codec && ordinaire && a_zero && images.conteneur.contains("mp4") { Lisible::Directement } else { Lisible::ParCopie }
}

/// Ce qu'il faut à un média avant qu'on puisse le monter ; les copies pleine taille viennent après, pour tous.
fn preparer_le_leger(medias: &Medias, montage: &Montage, media: &MediaMontage, situe: &Situe, suivi: &Suivi<'_>, avancer: &mut dyn FnMut(f64)) -> Result<(), Echec> {
    let (chemin, arret) = (&situe.0, suivi.arret);
    let manque = |recette: &str, extension: &str| {
        let cle = nommer_la_copie(recette, situe);
        medias.copies.trouver(&cle, extension).is_none().then_some(cle)
    };
    if media.genre == Genre::Image {
        if let Some(cle) = manque("photo 1", "jpg").filter(|_| manque("photo 1", "png").is_some()) {
            medias.copier_la_photo(&cle, &Image { id: media.id.clone(), chemin: chemin.clone(), trace: situe.1 }, arret)?;
        }
        return Ok(());
    }
    if media.genre == Genre::Video {
        if let Some(cle) = manque("lisible 1", "txt") {
            let verdict = match lisible(&sonde(&medias.programmes, chemin, arret)?, cfg!(target_os = "macos")) {
                Lisible::Directement => "direct",
                Lisible::ParCopie => "copie",
            };
            medias.copies.fabriquer(&cle, "txt", |sortie| std::fs::write(sortie, verdict).map_err(Echec::from))?;
        }
        if let Some(cle) = manque("legere 1", "mp4") {
            copier(medias, &cle, situe, media, legere::LEGER, 20, suivi, avancer)?;
        }
    }
    for (vitesse, garder_hauteur) in vitesses(montage, media) {
        let (cle, filtres) = son(situe, vitesse, garder_hauteur);
        if medias.copies.trouver(&cle, "wav").is_none() || medias.copies.trouver(&cle, "niveaux").is_none() {
            let trames = (media.mesures.duree_s / vitesse * wav::FREQUENCE as f64).round() as u64;
            medias.ecrire_le_son(&cle, chemin, &filtres, trames, arret)?;
        }
    }
    if let Some((cle, legere)) = manque(bande::RECETTE, "jpg").zip(medias.copies.trouver(&nommer_la_copie("legere 1", situe), "mp4")) {
        medias.tirer_la_bande(&cle, &legere, &media.mesures, arret)?;
    }
    Ok(())
}

fn preparer_le_plein(medias: &Medias, media: &MediaMontage, situe: &Situe, suivi: &Suivi<'_>, avancer: &mut dyn FnMut(f64)) -> Result<(), Echec> {
    let cle = nommer_la_copie("pleine 1", situe);
    let verdict = medias.copies.trouver(&nommer_la_copie("lisible 1", situe), "txt").and_then(|v| std::fs::read_to_string(v).ok());
    if media.genre == Genre::Video && verdict.as_deref() == Some("copie") && medias.copies.trouver(&cle, "mp4").is_none() {
        copier(medias, &cle, situe, media, u32::MAX, 16, suivi, avancer)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn copier(medias: &Medias, cle: &str, situe: &Situe, media: &MediaMontage, petit_cote: u32, crf: u8, suivi: &Suivi<'_>, avancer: &mut dyn FnMut(f64)) -> Result<(), Echec> {
    let sonde = sonde(&medias.programmes, &situe.0, suivi.arret)?;
    let transfert = sonde.images().map_or("", |i| i.transfert);
    medias.copier_les_images(cle, &legere::Depart { chemin: &situe.0, transfert, mesures: &media.mesures }, petit_cote, crf, suivi.arret, avancer)?;
    Ok(())
}

pub(crate) fn preparer(regie: &Regie, video: Id) -> Result<Travail, Erreur> {
    let preparation = Preparation::de(regie);
    preparation.ouvrir(&video)?;
    // Un programme absent se dit tout de suite, pas dans un travail qui échoue plus tard.
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    let cle = format!("preparer {video}");
    preparation.lancer(video, Some(cle))
}

/// De quoi préparer un montage depuis un autre travail, qui n'a plus `Regie` sous la main.
#[derive(Clone)]
pub(super) struct Preparation {
    pub etat: Arc<Mutex<Etat>>,
    pub donnees: PathBuf,
    pub medias: Arc<Medias>,
}

impl Preparation {
    pub(super) fn de(regie: &Regie) -> Self {
        Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), medias: Arc::clone(&regie.medias) }
    }

    fn ouvrir(&self, video: &Id) -> Result<Ouvert, Erreur> {
        let etat = &mut *ouvrir(&self.etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(&self.donnees)?;
        atelier.video(video)?;
        let montage = modifiables(&atelier.racine, video)?.ok_or_else(super::sans_montage)?;
        Ok(Ouvert::new(atelier, montage, sources))
    }

    /// Le montage a reçu des fichiers. Une préparation qui ne part pas ne défait pas l'ajout : l'écran la redemandera.
    pub(super) fn dire_et_preparer(&self, video: &Id, suivi: &Suivi<'_>) {
        self.medias.annoncer(Evenement::Videos { videos: Some(vec![video.clone()]) });
        if let Err(panne) = self.clone().lancer(video.clone(), None) {
            suivi.noter("preparation_non_lancee", format!("{:?}", panne.code));
        }
    }

    /// Le montage se lit quand le travail commence : un fichier ajouté pendant l'attente en est.
    pub(super) fn lancer(self, video: Id, cle: Option<String>) -> Result<Travail, Erreur> {
        let travaux = Arc::clone(&self.medias.travaux);
        travaux.lancer(GenreTravail::PreparerMontage, Some(video.clone()), cle, move |suivi| {
            faire(&self.medias, &video, &mut self.ouvrir(&video)?, Avancee { suivi, de: 0.0, a: 1.0 }).map(|()| None)
        })
    }
}

/// Ce qui est déjà prêt n'est pas refait.
pub(super) fn faire(medias: &Medias, video: &Id, ouvert: &mut Ouvert, etape: Avancee<'_>) -> Result<(), Erreur> {
    let suivi = etape.suivi;
    let situes: Vec<Option<Situe>> = ouvert.situer_tous();
    let montage = &ouvert.montage;
    let (mut fait, total) = (0.0, (2 * montage.medias.len()) as f64);
    for plein in [false, true] {
        for (media, situe) in montage.medias.iter().zip(&situes) {
            suivi.continuer()?;
            if let Some(situe) = situe {
                let mut avancer = |part: f64| etape.avancer((fait + part.clamp(0.0, 1.0)) / total);
                let issue = match plein {
                    false => {
                        oublier_la_panne(medias, situe)?;
                        preparer_le_leger(medias, montage, media, situe, suivi, &mut avancer)
                    }
                    true => preparer_le_plein(medias, media, situe, suivi, &mut avancer),
                };
                noter(medias, situe, issue)?;
                medias.annoncer(Evenement::Videos { videos: Some(vec![video.clone()]) });
            }
            fait += 1.0;
            etape.avancer(fait / total);
        }
    }
    Ok(())
}

/// La note d'un essai d'avant ne vaut plus : on réessaie.
fn oublier_la_panne(medias: &Medias, situe: &Situe) -> Result<(), Erreur> {
    if let Some(panne) = medias.copies.trouver(&nommer_la_copie("panne 1", situe), "txt") {
        std::fs::remove_file(panne).map_err(crate::erreurs::disque)?;
    }
    Ok(())
}

/// Un fichier que FFmpeg ne sait pas lire se note à côté, et n'arrête pas les autres ; le reste arrête le travail.
fn noter(medias: &Medias, situe: &Situe, issue: Result<(), Echec>) -> Result<(), Erreur> {
    match issue {
        Ok(()) => Ok(()),
        Err(Echec::Refuse | Echec::TropLong) => {
            let cle = nommer_la_copie("panne 1", situe);
            medias.copies.fabriquer(&cle, "txt", |sortie| std::fs::write(sortie, illisible()).map_err(Echec::from)).map(drop).map_err(|e| e.dire(illisible()))
        }
        Err(echec) => Err(echec.dire(illisible())),
    }
}
