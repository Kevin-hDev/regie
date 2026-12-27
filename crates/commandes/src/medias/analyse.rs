//! Ce que FFmpeg voit et entend dans une vidéo, en une seule lecture : son volume, sa crête, ses passages figés. Gardé dans le cache.
use super::figes::{self, Figes};
use super::lecture::{verifier, illisible};
use super::{mesurer::mesurer, patience, Medias};
use crate::cache::cle;
use crate::chemins::lire_borne;
use crate::erreurs::{disque, remettre};
use crate::pose::niveau;
use crate::programmes::{executer_en_flux, par_ligne, Echec};
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use regie_formats::bornes::FIGES_MAX;
use regie_formats::{Erreur, Mesures, Passage, Repere};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// À changer avec la façon de mesurer : les analyses déjà faites seront refaites.
const RECETTE: &str = "analyse 3";
const EXTENSION: &str = "analyse";
/// Ce qu'une lecture entière peut finir avant la durée annoncée : la dernière fenêtre d'images, et un son un peu plus court.
const FIN_S: f64 = 1.0;
/// `FIGES_MAX` passages en font moins de vingt.
const ANALYSE_OCTETS: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Son {
    pub lufs: f64,
    pub crete_db: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Analyse {
    pub mesures: Mesures,
    /// Du fichier lu, au moment où il l'a été.
    pub repere: Repere,
    /// `None` : pas de son, ou un son muet.
    pub son: Option<Son>,
    /// Dans l'ordre du temps.
    pub figes: Vec<Passage>,
}

impl Analyse {
    /// Le cache est un dossier ordinaire : ce qu'on y relit a pu être abîmé.
    fn tient(&self) -> bool {
        let passage = |p: &Passage| p.debut_s >= 0.0 && p.debut_s < p.fin_s && p.fin_s.is_finite();
        self.mesures.duree_s.is_finite() && self.mesures.duree_s > 0.0 && self.son.is_none_or(|s| s.lufs.is_finite() && s.crete_db.is_finite()) && self.figes.len() <= FIGES_MAX && self.figes.iter().all(passage)
    }
}

pub(crate) fn a_une_image(mesures: &Mesures) -> bool {
    mesures.codec_video.is_some() || mesures.largeur.is_some()
}

/// L'instant où FFmpeg s'est arrêté, tel qu'il l'écrit à la fin de ses plaintes : `time=00:01:02.50`. Zéro quand il n'a rien lu.
fn lu_jusqu_a(plaintes: &str) -> f64 {
    let instant = plaintes.rsplit_once("time=").and_then(|(_, suite)| suite.split_whitespace().next()).unwrap_or_default();
    instant.split(':').try_fold(0.0, |total, part| Some(total * 60.0 + part.parse::<f64>().ok()?)).unwrap_or(0.0)
}

impl Medias {
    pub(crate) fn cle_d_analyse(chemin: &Path, trace: Trace) -> String {
        cle(RECETTE, chemin, trace.octets, trace.modifie)
    }

    /// Celle d'un lancement d'avant. `None` aussi quand elle ne se lit plus : elle se refait.
    pub(crate) fn analyse_gardee(&self, cle: &str) -> Option<Analyse> {
        let gardee = self.cache.trouver(cle, EXTENSION)?;
        self.cache.servi(&gardee);
        serde_json::from_slice::<Analyse>(&lire_borne(&gardee, ANALYSE_OCTETS).ok()?).ok().filter(Analyse::tient)
    }

    /// `trace` : celle du fichier quand la mesure a été demandée. Il doit être resté le même jusqu'au bout.
    pub(crate) fn analyser(&self, chemin: &Path, trace: Trace, suivi: &Suivi<'_>) -> Result<Arc<Analyse>, Erreur> {
        let (mesures, son, figes) = self.regarder_et_ecouter(chemin, suivi).map_err(|e| e.dire(illisible()))?;
        let analyse = Analyse { mesures, repere: repere(chemin).map_err(disque)?, son, figes };
        verifier(chemin, trace)?;
        // La mesure est là : un cache qu'on ne peut pas écrire n'empêche pas de s'en servir.
        let ecrite = self.cache.fabriquer(&Self::cle_d_analyse(chemin, trace), EXTENSION, |sortie| std::fs::write(sortie, serde_json::to_vec(&analyse)?));
        if let Err(panne) = ecrite {
            remettre(panne.kind());
        }
        Ok(Arc::new(analyse))
    }

    fn regarder_et_ecouter(&self, chemin: &Path, suivi: &Suivi<'_>) -> Result<(Mesures, Option<Son>, Vec<Passage>), Echec> {
        let mesures = mesurer(&self.programmes, chemin, suivi.arret)?;
        let mut commande = self.programmes.ffmpeg().map_err(|_| Echec::Absent)?;
        commande.args(["-v", "info", "-nostats", "-i"]).arg(chemin);
        if a_une_image(&mesures) {
            commande.args(["-map", "0:V:0", "-vf", &figes::filtre(), "-f", "null", "-"]);
        }
        if mesures.codec_son.is_some() {
            commande.args(["-map", "0:a:0", "-af", niveau::MESURE, "-f", "null", "-"]);
        }
        let mut figes = Figes::default();
        let plaintes = executer_en_flux(commande, patience(mesures.duree_s), suivi.arret, None, &mut par_ligne(|ligne| {
            if let Some(instant_s) = figes.lire(ligne) {
                suivi.avancer(instant_s / mesures.duree_s);
            }
            Ok(())
        }))?;
        // Un fichier coupé en route se lit sans échec jusqu'à la coupure : sa fin n'a été ni vue ni entendue.
        if mesures.duree_s - lu_jusqu_a(&plaintes) > FIN_S {
            return Err(Echec::Refuse);
        }
        let son = match mesures.codec_son {
            // Un son muet n'a pas de niveau : `-inf` n'est un nombre pour aucun écran.
            Some(_) => Some(niveau::lire(&plaintes).ok_or(Echec::Refuse)?).filter(|n| n.lufs.is_finite() && n.crete_db.is_finite()).map(|n| Son { lufs: n.lufs, crete_db: n.crete_db }),
            None => None,
        };
        let figes = if a_une_image(&mesures) { figes.finir(mesures.duree_s) } else { Vec::new() };
        Ok((mesures, son, figes))
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_fin_de_la_lecture_se_lit_dans_la_derniere_ligne() {
        for (plaintes, attendu) in [
            ("title: time=09:00:00.00\nframe=  304 Lsize=N/A time=00:00:10.14 bitrate=N/A", 10.14),
            ("time=11:59:58.50 bitrate=N/A", 43_198.5),
            ("time=N/A bitrate=N/A", 0.0),
            ("rien", 0.0),
            ("", 0.0),
        ] {
            assert_eq!(lu_jusqu_a(plaintes), attendu, "{plaintes}");
        }
    }
}
