//! La copie qu'on fait d'une vidéo que le lecteur refuse : H.264 et AAC, dans le cache.
use regie_langues::dit;
use super::mesurer::mesurer;
use super::{patience, poids_video, Medias};
use crate::cache::cle;
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::horloge::nouvel_id;
use crate::pose::place;
use crate::programmes::{executer, Echec};
use crate::reconnaitre::genre;
use crate::sources::{dans_le_nuage, Trace};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatTravail, Genre, GenreTravail, Id, Travail};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// À changer avec les réglages de la copie.
const RECETTE: &str = "lecture 1";
/// Le petit côté à `petit_cote` au plus, jamais agrandi, les deux côtés pairs comme H.264 l'exige.
pub(crate) fn filtre(petit_cote: u32) -> String {
    format!("scale=w='if(gt(iw,ih),-2,min({petit_cote},trunc(iw/2)*2))':h='if(gt(iw,ih),min({petit_cote},trunc(ih/2)*2),-2)'")
}
pub(crate) fn illisible() -> &'static str {
    dit!("Ce fichier ne se lit pas : il est abîmé, ou pas fini d'écrire. Vérifie-le dans un autre lecteur.")
}

/// Une vidéo ou un son qu'on peut lire en entier : là, et pas resté en ligne.
pub(super) fn ouvrir(regie: &Regie, video: &Id, relatif: &str) -> Result<(PathBuf, Trace), Erreur> {
    let chemin = regie.fichier(video, relatif)?;
    let infos = chemin.metadata().ok().filter(|m| m.is_file()).ok_or_else(fichier_introuvable)?;
    if !matches!(genre(&chemin), Genre::Video | Genre::Son) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier n'est ni une vidéo ni un son. Choisis-en un autre.")));
    }
    if dans_le_nuage(&infos) {
        return Err(refus(CodeErreur::FichierIllisible, dit!("Ce fichier est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.")));
    }
    let trace = Trace::new(&infos);
    Ok((chemin, trace))
}

/// Le fichier est resté le même pendant qu'on le lisait.
pub(super) fn verifier(chemin: &Path, trace: Trace) -> Result<(), Erreur> {
    let encore = chemin.metadata().is_ok_and(|m| Trace::new(&m) == trace);
    encore.then_some(()).ok_or_else(|| refus(CodeErreur::ChangeAilleurs, dit!("Le fichier a changé pendant la préparation. Recommence quand il est fini.")))
}

pub(crate) fn preparer(regie: &Regie, video: Id, relatif: &str) -> Result<Travail, Erreur> {
    let (chemin, trace) = ouvrir(regie, &video, relatif)?;
    let medias = &regie.medias;
    let cle = cle(RECETTE, &chemin, trace.octets, trace.modifie);
    if let Some(prete) = medias.cache.trouver(&cle, "mp4") {
        medias.cache.servi(&prete);
        let etat = EtatTravail::Fini { adresse: Some(medias.adresse(prete)) };
        return Ok(Travail { id: nouvel_id(), genre: GenreTravail::CopieDeLecture, video: Some(video), etat, copie: None });
    }
    // Un programme absent se dit tout de suite, pas dans un travail qui échoue plus tard.
    medias.programmes.ffmpeg().and(medias.programmes.ffprobe())?;
    let moi = Arc::clone(medias);
    medias.travaux.lancer(GenreTravail::CopieDeLecture, Some(video), Some(cle.clone()), move |suivi| moi.copier_pour_lire(&cle, &chemin, trace, suivi).map(Some))
}

impl Medias {
    fn copier_pour_lire(&self, cle: &str, chemin: &Path, trace: Trace, suivi: &Suivi<'_>) -> Result<String, Erreur> {
        if let Some(prete) = self.cache.trouver(cle, "mp4") {
            return Ok(self.adresse(prete));
        }
        let mesures = mesurer(&self.programmes, chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
        // Le petit côté ramené à 1080, comme le fait le filtre.
        let points = mesures.largeur.zip(mesures.hauteur).map_or(0.0, |(l, h)| f64::from(l) * f64::from(h) * (1080.0 / f64::from(l.min(h).max(1))).min(1.0).powi(2));
        std::fs::create_dir_all(&self.cache.dossier).map_err(disque)?;
        // En H.264 à cette qualité, un dixième de bit par point est déjà large.
        place::verifier(&[(&self.cache.dossier, poids_video(points / 10.0, &mesures))])?;
        let octets_max = place::octets_max(poids_video(points, &mesures));
        let mut refusee = None;
        let copie: Result<PathBuf, Echec> = self.cache.fabriquer(cle, "mp4", |sortie| {
            let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
            commande.args(["-nostats", "-stats_period", "1", "-progress", "pipe:1", "-i"]).arg(chemin);
            if mesures.largeur.is_some() {
                commande.args(["-map", "0:V:0", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-vf", &filtre(1080)]);
            }
            commande.args(["-map", "0:a:0?", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", "-f", "mp4", "-fs", &octets_max.to_string()]).arg(sortie);
            let mut avance = Avance::default();
            // À une ligne d'avancée par seconde, la sortie reste sous sa borne.
            executer(commande, patience(mesures.duree_s), suivi.arret, |morceau| {
                if let Some(secondes) = avance.lire(morceau) {
                    suivi.avancer(secondes / mesures.duree_s);
                }
            })?;
            // Avant qu'elle prenne son nom : coupée là, une copie incomplète passerait pour bonne à la lecture suivante.
            let coupee = sortie.metadata()?.len() >= octets_max;
            if coupee { Err(place::trop_gros()) } else { verifier(chemin, trace) }.map_err(|erreur| {
                refusee = Some(erreur);
                Echec::Refuse
            })
        });
        let copie = copie.map_err(|e| refusee.unwrap_or_else(|| e.dire(illisible())))?;
        Ok(self.adresse(copie))
    }
}

/// Lit `out_time_us=…` dans ce que FFmpeg écrit, même coupé entre deux morceaux.
#[derive(Default)]
pub(crate) struct Avance(String);

impl Avance {
    pub(crate) fn lire(&mut self, morceau: &[u8]) -> Option<f64> {
        self.0.push_str(&String::from_utf8_lossy(morceau));
        let (lignes, reste) = self.0.rsplit_once('\n')?;
        let micros = lignes.lines().rev().find_map(|l| l.strip_prefix("out_time_us=")?.trim().parse::<f64>().ok());
        self.0 = reste.to_owned();
        micros.map(|m| m / 1e6)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_progression_se_lit_meme_coupee() {
        let mut avance = Avance::default();
        assert_eq!(avance.lire(b"frame=1\nout_time_us=N/A\nout_time"), None);
        assert_eq!(avance.lire(b"_us=1500000\nprogress=continue\n"), Some(1.5));
        assert_eq!(avance.lire(b"out_time_us=20"), None);
        assert_eq!(avance.lire(b"00000\n"), Some(2.0));
    }
}
