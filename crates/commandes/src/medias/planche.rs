//! Des images réparties sur toute la vidéo, à regarder sous les boutons des réseaux.
use super::lecture::{verifier, illisible};
use super::{a_une_image, mesurer::mesurer, patience, Medias, COULEURS_JPEG};
use crate::cache::cle;
use crate::programmes::{executer, Echec};
use crate::sources::Trace;
use regie_formats::bornes::PLANCHE_IMAGES;
use regie_formats::{Erreur, GenreTravail, ImagePlanche};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// À changer avec le filtre ou les instants : les images déjà faites seront refaites.
const RECETTE: &str = "planche 1";

impl Medias {
    /// Un son seul n'en a pas.
    pub(crate) fn planche(&self, chemin: &Path, trace: Trace) -> Result<Vec<ImagePlanche>, Erreur> {
        self.programmes.ffmpeg().and(self.programmes.ffprobe())?;
        // Quelqu'un attend devant l'écran. Le contrat n'a pas de genre pour la planche.
        self.travaux.sans_attendre(GenreTravail::Planche, |suivi| {
            let mesures = mesurer(&self.programmes, chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
            let nombre = if a_une_image(&mesures) { PLANCHE_IMAGES } else { 0 };
            let mut planche = Vec::with_capacity(nombre);
            for rang in 0..nombre {
                let instant_s = (rang as f64 + 0.5) * mesures.duree_s / nombre as f64;
                let cle = cle(&format!("{RECETTE} {rang}"), chemin, trace.octets, trace.modifie);
                let image = match self.cache.trouver(&cle, "jpg") {
                    Some(gardee) => gardee,
                    None => {
                        let tiree = self.tirer(&cle, chemin, instant_s, mesures.duree_s, suivi.arret).map_err(|e| e.dire(illisible()))?;
                        verifier(chemin, trace).inspect_err(|_| crate::ecriture::retirer_temporaire(&tiree))?;
                        tiree
                    }
                };
                planche.push(ImagePlanche { instant_s, adresse: self.adresse(image) });
                suivi.avancer((rang + 1) as f64 / nombre as f64);
            }
            Ok(planche)
        })
    }

    fn tirer(&self, cle: &str, chemin: &Path, instant_s: f64, duree_s: f64, arret: &AtomicBool) -> Result<PathBuf, Echec> {
        // `dar` : la vraie forme à l'écran, quand les points de la vidéo ne sont pas carrés.
        let filtre = format!("scale=w='min(360,round(ih*dar))':h='round(ow/dar)':{COULEURS_JPEG},setsar=1,format=yuvj420p");
        let instant = format!("{instant_s:.3}");
        self.cache.fabriquer(cle, "jpg", |sortie| {
            // Rien ne commence plus après cet instant (image fixe, ou son plus long que l'image) : FFmpeg réussit sans rien écrire.
            // C'est alors la dernière image qui se voit : on les écrit toutes l'une sur l'autre depuis le début.
            for (avant, apres) in [(["-ss", &instant], ["-frames:v", "1"]), (["-ss", "0"], ["-to", &instant])] {
                let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
                commande.args(avant).arg("-i").arg(chemin).args(["-map", "0:V:0"]).args(apres);
                commande.args(["-vf", &filtre, "-q:v", "4", "-f", "image2", "-update", "1"]).arg(sortie);
                executer(commande, patience(duree_s), arret, |_| {})?;
                if sortie.metadata().is_ok_and(|m| m.len() > 0) {
                    return Ok(());
                }
            }
            Err(Echec::Refuse)
        })
    }
}
