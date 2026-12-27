//! Le niveau du mélange, ramené à celui qu'on vise (celui des réseaux, par défaut), sans crête qui sature.
use regie_langues::dit;
use super::brouillon::Brouillon;
use super::{patience, Avancee};
use crate::erreurs::refus;
use crate::programmes::{executer_en_flux, Echec};
use crate::Programmes;
use regie_formats::{CodeErreur, Erreur};
use serde::Deserialize;

const LIMITE: f64 = 0.65;
const PASSES: u32 = 3;
const ASSEZ_PRES: f64 = 0.1;
/// 5 ms : le son ne s'arrête pas net.
const FONDU_FINAL: u64 = 240;
pub(crate) const MESURE: &str = "loudnorm=print_format=json";
/// Le mélange tel que l'écrit `Brouillon`, sur l'entrée du programme.
pub(super) const ENTREE: [&str; 8] = ["-f", "f32le", "-ar", "48000", "-ac", "2", "-i", "pipe:0"];

/// Le limiteur, puis du silence jusqu'à la longueur du mélange.
fn complete(total: u64) -> String {
    format!("alimiter=limit={LIMITE}:attack=5:release=60:level=disabled:latency=1,apad=whole_len={total}")
}

/// Le limiteur, à la longueur exacte du mélange.
pub(super) fn limiteur(total: u64) -> String {
    format!("{},atrim=end_sample={total}", complete(total))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Niveau {
    pub lufs: f64,
    pub crete_db: f64,
}

/// Ce que `loudnorm` écrit à la toute fin des plaintes. Avant, il peut y avoir n'importe quel titre lu dans un fichier.
pub(crate) fn lire(plaintes: &str) -> Option<Niveau> {
    #[derive(Deserialize)]
    struct Dit {
        input_i: String,
        input_tp: String,
    }
    let bloc = &plaintes[plaintes.rfind('{')?..];
    let dit: Dit = serde_json::from_str(&bloc[..=bloc.find('}')?]).ok()?;
    Some(Niveau { lufs: dit.input_i.parse().ok()?, crete_db: dit.input_tp.parse().ok()? })
}

/// Donne le mélange à un programme, bloc par bloc, avec ce gain et le fondu final.
pub(super) fn verser<'b>(brouillon: &'b mut Brouillon, gain: f64, etape: Avancee<'b>) -> impl FnMut(&mut Vec<u8>) -> Result<(), Echec> + 'b {
    let (mut place, total) = (0, brouillon.total);
    let fondu = move |i: u64| ((total - 1 - i) as f64 / (FONDU_FINAL - 1) as f64).min(1.0);
    move |morceau| {
        place += brouillon.verser(place, morceau, |i| gain * fondu(i))?;
        etape.avancer(place as f64 / total as f64);
        Ok(())
    }
}

/// Le gain à appliquer au mélange avant le limiteur. Le limiteur mange une part de ce qu'on ajoute : on mesure, et on corrige.
pub(super) fn regler(programmes: &Programmes, brouillon: &mut Brouillon, crete: f64, voulu: f64, etape: Avancee<'_>) -> Result<f64, Erreur> {
    let depart = (LIMITE / crete).min(1.0);
    let (mut gain_db, mut avant): (f64, Option<(f64, f64)>) = (0.0, None);
    for passe in 0..PASSES {
        let bout = etape.bout(f64::from(passe) / f64::from(PASSES), f64::from(passe + 1) / f64::from(PASSES));
        let lufs = mesurer(programmes, brouillon, depart * 10_f64.powf(gain_db / 20.0), bout).map_err(|e| e.dire(dit!("Le niveau du son n'a pas pu être mesuré. Recommence.")))?.lufs;
        if !lufs.is_finite() {
            return Err(refus(CodeErreur::FichierIllisible, dit!("Ce son est trop court ou trop faible pour être réglé.")));
        }
        let ecart = voulu - lufs;
        if ecart.abs() < ASSEZ_PRES {
            break;
        }
        // Ce que le dernier réglage a vraiment changé dit combien il faut en ajouter pour arriver.
        let pente = avant.map_or(1.0, |(gain, mesure)| ((gain_db - gain) / (lufs - mesure)).clamp(1.0, 4.0));
        avant = Some((gain_db, lufs));
        gain_db += ecart * pente;
    }
    Ok(depart * 10_f64.powf(gain_db / 20.0))
}

/// Le gain corrigé d'après le fichier fini, s'il s'écarte trop : l'AAC coupe le plus aigu, et une pluie ou un souffle y perd un
/// demi-LUFS que le réglage, fait avant lui, ne voit pas. Au-delà de 3, c'est autre chose qui cloche : au contrôle de le dire.
pub(super) fn corriger(gain: f64, entendu: &Niveau, voulu: f64) -> Option<f64> {
    let ecart = voulu - entendu.lufs;
    (0.3..3.0).contains(&ecart.abs()).then(|| gain * 10_f64.powf(ecart / 20.0))
}

fn mesurer(programmes: &Programmes, brouillon: &mut Brouillon, gain: f64, etape: Avancee<'_>) -> Result<Niveau, Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    // Sans la coupe : un `atrim` juste avant `loudnorm` fausse sa mesure de plus de 20 LUFS.
    commande.args(["-v", "info", "-nostats"]).args(ENTREE).args(["-af", &format!("{},{MESURE}", complete(brouillon.total)), "-f", "null", "-"]);
    let duree_max = patience(brouillon.duree_s());
    let plaintes = executer_en_flux(commande, duree_max, etape.suivi.arret, Some(&mut verser(brouillon, gain, etape)), &mut |_| Ok(()))?;
    lire(&plaintes).ok_or(Echec::Refuse)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_mesure_se_lit_a_la_fin_meme_apres_un_titre_piege() {
        let titre = "title : { \"input_i\" : \"-3\" }\n";
        let lu = lire(&format!("{titre}[Parsed_loudnorm_0]\n{{\n\t\"input_i\" : \"-14.02\",\n\t\"input_tp\" : \"-3.70\"\n}}\n[out#0/null] fini\n")).unwrap();
        assert_eq!((lu.lufs, lu.crete_db), (-14.02, -3.7));
        assert!(!lire("{ \"input_i\" : \"-inf\", \"input_tp\" : \"-inf\" }").unwrap().lufs.is_finite());
        for rien in ["", "{", "}{", "{}", "{ \"input_i\" : \"bas\", \"input_tp\" : \"-1\" }"] {
            assert!(lire(rien).is_none(), "{rien}");
        }
    }
}
