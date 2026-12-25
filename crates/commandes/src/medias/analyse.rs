//! Ce que FFmpeg voit et entend dans une vidéo, en une seule lecture : son volume, sa crête, ses passages figés. Gardé dans le cache.
use super::lecture::{verifier, ILLISIBLE};
use super::{mesurer::mesurer, patience, Medias};
use crate::cache::cle;
use crate::chemins::lire_borne;
use crate::erreurs::{disque, remettre};
use crate::pose::niveau;
use crate::programmes::{executer_en_flux, par_ligne, Echec};
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use regie_formats::bornes::{FIGES_MAX, FIGE_MIN_S};
use regie_formats::{Erreur, Mesures, Passage, Repere};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// À changer avec la façon de mesurer : les analyses déjà faites seront refaites.
const RECETTE: &str = "analyse 1";
const EXTENSION: &str = "analyse";
/// `FIGES_MAX` passages en font moins de vingt.
const ANALYSE_OCTETS: u64 = 64 * 1024;
/// En dessous de ce qui change entre deux images, l'image est arrêtée. Plus haut (0,0003), un petit objet qui bouge le serait aussi.
const BRUIT: f64 = 0.0001;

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
        let (mesures, son, figes) = self.regarder_et_ecouter(chemin, suivi).map_err(|e| e.dire(ILLISIBLE))?;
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
            // `vu` marque chaque image : elles s'écrivent alors toutes, et disent où en est la lecture.
            let filtre = format!("scale=w='min(360,iw)':h=-2:flags=area,freezedetect=n={BRUIT}:d={FIGE_MIN_S},metadata=mode=add:key=vu:value=1,metadata=mode=print:file=-");
            commande.args(["-map", "0:V:0", "-vf", &filtre, "-f", "null", "-"]);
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
        let son = match mesures.codec_son {
            // Un son muet n'a pas de niveau : `-inf` n'est un nombre pour aucun écran.
            Some(_) => Some(niveau::lire(&plaintes).ok_or(Echec::Refuse)?).filter(|n| n.lufs.is_finite() && n.crete_db.is_finite()).map(|n| Son { lufs: n.lufs, crete_db: n.crete_db }),
            None => None,
        };
        let figes = figes.finir(mesures.duree_s);
        Ok((mesures, son, figes))
    }
}

#[derive(Default)]
struct Figes {
    ouvert: Option<f64>,
    passages: Vec<Passage>,
}

impl Figes {
    /// Rend l'instant de l'image, quand la ligne le dit.
    fn lire(&mut self, ligne: &str) -> Option<f64> {
        let nombre = |texte: &str| texte.trim().parse::<f64>().ok().filter(|n| n.is_finite());
        if let Some(debut) = ligne.strip_prefix("lavfi.freezedetect.freeze_start=") {
            self.ouvert = nombre(debut);
        } else if let Some(fin) = ligne.strip_prefix("lavfi.freezedetect.freeze_end=") {
            nombre(fin).into_iter().for_each(|fin| self.fermer(fin));
        } else if ligne.starts_with("frame:") {
            return nombre(ligne.rsplit_once("pts_time:")?.1);
        }
        None
    }

    /// Une vidéo de douze heures peut en avoir des milliers : seuls les plus longs restent.
    fn fermer(&mut self, fin_s: f64) {
        let centieme = |s: f64| (s * 100.0).round() / 100.0;
        let Some(debut_s) = self.ouvert.take().map(|debut| centieme(debut.max(0.0))).filter(|debut| *debut < centieme(fin_s)) else { return };
        self.passages.push(Passage { debut_s, fin_s: centieme(fin_s) });
        if self.passages.len() > FIGES_MAX {
            let duree = |p: &Passage| p.fin_s - p.debut_s;
            if let Some((rang, _)) = self.passages.iter().enumerate().min_by(|(_, a), (_, b)| duree(a).total_cmp(&duree(b))) {
                self.passages.remove(rang);
            }
        }
    }

    /// Un passage qui va jusqu'au bout n'a pas de fin : il se ferme avec la vidéo.
    fn finir(mut self, duree_s: f64) -> Vec<Passage> {
        self.fermer(duree_s);
        self.passages
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_passages_se_lisent_ligne_a_ligne_et_le_dernier_se_ferme_avec_la_video() {
        let mut figes = Figes::default();
        let lignes = ["frame:8    pts:16384   pts_time:1.6", "lavfi.freezedetect.freeze_start=1.004", "vu=1", "lavfi.freezedetect.freeze_duration=1.4", "lavfi.freezedetect.freeze_end=2.404", "lavfi.freezedetect.freeze_start=3", "lavfi.freezedetect.freeze_end=nan"];
        let instants: Vec<f64> = lignes.iter().filter_map(|l| figes.lire(l)).collect();
        assert_eq!((instants, figes.finir(4.0)), (vec![1.6], vec![Passage { debut_s: 1.0, fin_s: 2.4 }, Passage { debut_s: 3.0, fin_s: 4.0 }]));
        assert_eq!(Figes { ouvert: Some(4.0), ..Figes::default() }.finir(4.0), []);
    }

    #[test]
    fn au_dela_de_la_borne_les_plus_longs_restent_dans_l_ordre_du_temps() {
        let mut figes = Figes::default();
        for i in 0..FIGES_MAX + 50 {
            figes.ouvert = Some(i as f64 * 10.0);
            figes.fermer(i as f64 * 10.0 + if i < 50 { 0.5 } else { 1.0 });
        }
        assert!(figes.passages.len() == FIGES_MAX && figes.passages[0].debut_s == 500.0 && figes.passages.is_sorted_by(|a, b| a.fin_s < b.debut_s));
    }
}
