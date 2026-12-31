//! Le nouveau son posé sous l'image, sans y toucher, puis le contrôle de ce qui a été écrit.
use regie_langues::dit;
use super::brouillon::Brouillon;
use super::image::{regarder, Image, Regard};
use super::niveau::{lire, limiteur, verser, Niveau, ENTREE, MESURE};
use super::{patience, Avancee, F};
use crate::erreurs::refus;
use crate::programmes::{devant_une_entree, executer_en_flux, Echec};
use crate::Programmes;
use regie_formats::bornes::{DEBIT_SON, DEBIT_WAV};
use regie_formats::{CodeErreur, Erreur};
use std::path::Path;

const DUREE_PRES_S: f64 = 0.05;
const NIVEAU_PRES: f64 = 0.5;
const CRETE_MAX_DB: f64 = -1.0;

/// Comment le son s'écrit. Sans image, c'est aussi la sorte du fichier.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SorteSon {
    M4a,
    Wav,
}

impl SorteSon {
    /// Ce qu'il pèse au plus, d'ordinaire.
    pub(super) fn octets(self, duree_s: f64) -> u64 {
        match self {
            Self::M4a => (duree_s * f64::from(DEBIT_SON) / 8.0 * 1.1) as u64,
            Self::Wav => (duree_s * f64::from(DEBIT_WAV) / 8.0) as u64,
        }
    }
}

pub(super) struct AEcrire<'f> {
    /// Ce dont le fichier garde les informations, et l'image s'il y en a une. Rien pour le son tiré d'un montage.
    pub depart: Option<&'f Path>,
    /// Ce qui range l'image du départ dans un MP4 sans la recompresser, ou rien pour un son seul.
    pub image: Option<&'f [&'f str]>,
    pub sorte: SorteSon,
    pub sortie: &'f Path,
    /// Au-delà, le fichier écrit n'est pas celui qu'on attend.
    pub octets_max: u64,
}

pub(super) fn joindre(programmes: &Programmes, voulu: &AEcrire<'_>, brouillon: &mut Brouillon, gain: f64, etape: Avancee<'_>) -> Result<(), Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    commande.arg("-y").args(ENTREE);
    if let Some(depart) = voulu.depart {
        devant_une_entree(&mut commande);
        commande.arg("-i").arg(depart).args(["-map_metadata", "1"]);
    }
    commande.args(["-map", "0:a:0"]);
    if let Some(retouche) = voulu.image {
        commande.args(["-map", "1:V:0", "-c:v", "copy", "-map_chapters", "1"]).args(retouche);
    }
    commande.args(["-af", &limiteur(brouillon.total)]);
    match voulu.sorte {
        SorteSon::M4a => commande.args(["-c:a", "aac", "-b:a", &DEBIT_SON.to_string(), "-movflags", "+faststart"]),
        SorteSon::Wav => commande.args(["-c:a", "pcm_s16le"]),
    };
    let conteneur = match (voulu.image, voulu.sorte) {
        (Some(_), _) => "mp4",
        (None, SorteSon::M4a) => "ipod",
        (None, SorteSon::Wav) => "wav",
    };
    commande.args(["-fs", &voulu.octets_max.to_string(), "-f", conteneur]).arg(voulu.sortie);
    let duree_max = patience(brouillon.duree_s());
    executer_en_flux(commande, duree_max, etape.suivi.arret, Some(&mut verser(brouillon, gain, etape)), &mut |_| Ok(()))?;
    Ok(())
}

/// Ce qui s'entend vraiment dans le fichier écrit.
pub(super) struct Entendu {
    pub niveau: Niveau,
    pub son_s: f64,
}

pub(super) struct Controle<'c> {
    pub sortie: &'c Path,
    /// La vidéo de départ et son image ; rien pour un son seul.
    pub image: Option<(&'c Path, &'c Image)>,
    pub duree_s: f64,
    /// Rien quand il n'y a pas de niveau à atteindre : du silence.
    pub lufs: Option<f64>,
}

impl Controle<'_> {
    pub(super) fn faire(&self, programmes: &Programmes, entendu: &Entendu, etape: Avancee<'_>) -> Result<(), Erreur> {
        let Entendu { niveau, son_s } = entendu;
        let mut fautes = Vec::new();
        if self.image.is_some_and(|(depart, avant)| !self.meme_image(programmes, depart, avant, etape)) {
            etape.suivi.continuer()?;
            fautes.push(dit!("l'image n'est plus celle de départ").to_owned());
        }
        // « Pas dans la fourchette » plutôt que « en dehors » : une mesure illisible n'est dans aucune des deux.
        let pres = |mesure: f64, voulu: f64, ecart: f64| (mesure - voulu).abs() <= ecart;
        if !pres(*son_s, self.duree_s, DUREE_PRES_S) {
            fautes.push(dit!("le son dure {son_s:.2} s au lieu de {:.2} s", self.duree_s));
        }
        if let Some(voulu) = self.lufs.filter(|voulu| !pres(niveau.lufs, *voulu, NIVEAU_PRES)) {
            fautes.push(dit!("le son est à {:.1} LUFS au lieu de {}", niveau.lufs, voulu));
        }
        let sans_gresiller = niveau.crete_db < CRETE_MAX_DB;
        if !sans_gresiller {
            fautes.push(dit!("le son monte à {:.1} dB, il risque de grésiller", niveau.crete_db));
        }
        if fautes.is_empty() {
            return Ok(());
        }
        Err(refus(CodeErreur::FichierIllisible, &dit!("Le fichier fabriqué n'est pas bon, Régie ne l'a pas gardé : {}.", fautes.join(" ; "))))
    }

    /// Un relevé raté compte pour une image différente : rien n'est gardé sans preuve.
    fn meme_image(&self, programmes: &Programmes, depart: &Path, avant: &Image, etape: Avancee<'_>) -> bool {
        let voir = |chemin: &Path, regard: Regard| regarder(programmes, chemin, regard, self.duree_s, etape.suivi.arret).map(|i| i.empreinte);
        if voir(self.sortie, Regard::Paquets).is_ok_and(|apres| apres == avant.empreinte) {
            return true;
        }
        // Certains formats de caméra (.mts) rangent les mêmes images autrement : on les compare une fois décodées.
        matches!((voir(depart, Regard::Images), voir(self.sortie, Regard::Images)), (Ok(avant), Ok(apres)) if avant == apres)
    }

    /// Le niveau mesuré dans le fichier fini, et la durée de son qu'on y entend vraiment.
    pub(super) fn ecouter(&self, programmes: &Programmes, etape: Avancee<'_>) -> Result<Entendu, Echec> {
        let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
        commande.args(["-v", "info", "-nostats", "-i"]).arg(self.sortie).args(["-map", "0:a:0", "-af", MESURE, "-f", "null", "-"]);
        commande.args(["-map", "0:a:0", "-ac", "1", "-ar", "48000", "-f", "s16le", "pipe:1"]);
        let mut octets = 0;
        let plaintes = executer_en_flux(commande, patience(self.duree_s), etape.suivi.arret, None, &mut |morceau| {
            octets += morceau.len();
            etape.avancer(octets as f64 / 2.0 / F / self.duree_s);
            Ok(())
        })?;
        Ok(Entendu { niveau: lire(&plaintes).ok_or(Echec::Refuse)?, son_s: octets as f64 / 2.0 / F })
    }
}
