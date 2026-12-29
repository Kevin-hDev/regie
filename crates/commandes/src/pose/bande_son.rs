//! Ce qui sort d'un montage : la bande de tous ses sons, posée sous ses images ou seule. Tout est déjà étiré et à 48 000 Hz.
use super::brouillon::{Brouillon, OCTETS_PAR_TRAME};
use super::image::{regarder, Regard};
use super::jonction::{joindre, AEcrire, Controle, Entendu, SorteSon};
use super::{echantillon, melange, niveau, place, plan, Avancee, Morceau, Posee, F};
use crate::ecriture::remettre_au_disque;
use crate::erreurs::{disque, refus};
use crate::medias::mesurer;
use crate::Programmes;
use regie_formats::{CodeErreur, Erreur, Id, Piste, LUFS_DEPART};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;

/// Les couleurs ordinaires d'une vidéo (BT.709, plage réduite) : ce que la page dessine, et ce qu'elle n'écrit pas toujours. Une image
/// qui n'est pas en H.264 est refusée là.
const COULEURS: [&str; 2] = ["-bsf:v", "h264_metadata=colour_primaries=1:transfer_characteristics=1:matrix_coefficients=1:video_full_range_flag=0"];
/// Une crête à moins d'un décibel de la limite : le son ne peut plus monter sans grésiller.
const AU_PLAFOND_DB: f64 = -4.7;

pub(crate) struct Images<'d> {
    /// Toutes, dans un MP4 H.264 sans son.
    pub fichier: &'d Path,
    pub nombre: u32,
    /// Largeur et hauteur attendues.
    pub cadre: (u32, u32),
}

pub(crate) struct ACoudre<'d> {
    /// Rien quand le son sort seul.
    pub image: Option<Images<'d>>,
    pub sorte: SorteSon,
    /// À la vitesse 1 : c'est le fichier du morceau qui porte la leur.
    pub sons: &'d [Piste],
    pub morceaux: &'d BTreeMap<Id, Morceau>,
    /// Là où l'on parle, en secondes de la vidéo.
    pub parle: &'d [(f64, f64)],
    pub duree_s: f64,
    pub provisoires: &'d Path,
    pub sortie: &'d Path,
}

pub(crate) fn coudre(programmes: &Programmes, voulue: &ACoudre<'_>, etape: Avancee<'_>) -> Result<Posee, Erreur> {
    let ACoudre { ref image, sorte, sons, morceaux, parle, duree_s, provisoires, sortie } = *voulue;
    let (illisible, arret) = (dit!("Le fichier fabriqué ne se relit pas."), etape.suivi.arret);
    let total = echantillon(duree_s);
    let image_octets = image.as_ref().map(|i| i.fichier.metadata().map(|m| m.len())).transpose().map_err(disque)?;
    let final_octets = image_octets.unwrap_or(0) + sorte.octets(duree_s);
    let a_cote = sortie.parent().unwrap_or(sortie);
    place::verifier(&[(provisoires, total * OCTETS_PAR_TRAME), (a_cote, final_octets)])?;

    let plan = plan::faire(programmes, sons, morceaux, parle, duree_s, etape.bout(0.0, 0.1))?;
    let mut brouillon = Brouillon::creer(provisoires, total).map_err(disque)?;
    melange::ajouter_la_musique(&plan, &mut brouillon, etape.bout(0.1, 0.3))?;
    let crete = melange::ajouter_la_voix(None, false, &mut brouillon, illisible, etape.bout(0.3, 0.35))?;
    // Rien à entendre, ou presque : du silence, sans niveau à atteindre.
    let regle = niveau::regler(programmes, &mut brouillon, crete, LUFS_DEPART, etape.bout(0.35, 0.65))?;
    let ecoute = Controle { sortie, image: None, duree_s, lufs: None };
    let a_ecrire = AEcrire { depart: image.as_ref().map(|i| i.fichier), image: image.as_ref().map(|_| &COULEURS[..]), sorte, sortie, octets_max: place::octets_max(final_octets) };
    let rate = if image.is_some() { dit!("La vidéo n'a pas pu être assemblée avec son son. Recommence.") } else { dit!("Le nouveau son n'a pas pu être écrit. Recommence.") };
    let mut ecrire = |gain, etape: Avancee<'_>| {
        joindre(programmes, &a_ecrire, &mut brouillon, gain, etape.bout(0.0, 0.5)).map_err(|e| e.dire(rate))?;
        ecoute.ecouter(programmes, etape.bout(0.5, 1.0)).map_err(|e| e.dire(illisible))
    };
    let mut entendu = ecrire(regle.unwrap_or(1.0), etape.bout(0.65, 0.8))?;
    if let Some(gain) = regle.and_then(|gain| niveau::corriger(gain, &entendu.niveau, LUFS_DEPART)) {
        entendu = ecrire(gain, etape.bout(0.8, 0.95))?;
    }
    drop(brouillon);
    Controle { lufs: regle.map(|_| attendu(&entendu)), ..ecoute }.faire(programmes, &entendu, etape.bout(0.95, 0.96))?;
    if let Some(image) = image {
        verifier_l_image(programmes, image, sortie, duree_s, etape)?;
    }
    let empreinte = crate::fabriques::empreinte(sortie, arret).map_err(|e| e.dire(illisible))?;
    File::options().write(true).open(sortie).and_then(|f| remettre_au_disque(&f)).map_err(disque)?;
    etape.avancer(1.0);
    Ok(Posee { empreinte, duree_s, lufs: entendu.niveau.lufs, crete_db: entendu.niveau.crete_db })
}

/// Quelques bruits brefs au milieu du silence n'atteignent jamais le niveau des réseaux, même au plus fort : ce n'est pas une panne.
fn attendu(Entendu { niveau, .. }: &Entendu) -> f64 {
    if niveau.lufs < LUFS_DEPART && niveau.crete_db > AU_PLAFOND_DB { niveau.lufs } else { LUFS_DEPART }
}

/// Une page qui s'est trompée d'images laisse un fichier qui se lit très bien : on les compte.
fn verifier_l_image(programmes: &Programmes, voulue: &Images<'_>, sortie: &Path, duree_s: f64, etape: Avancee<'_>) -> Result<(), Erreur> {
    let (arret, dire) = (etape.suivi.arret, |e: crate::programmes::Echec| e.dire(dit!("Le fichier fabriqué ne se relit pas.")));
    let mesures = mesurer(programmes, sortie, arret).map_err(dire)?;
    let vue = regarder(programmes, sortie, Regard::Paquets, duree_s, arret).map_err(dire)?;
    let une_image_s = duree_s / f64::from(voulue.nombre.max(1));
    let mut fautes = Vec::new();
    if vue.images != u64::from(voulue.nombre) {
        fautes.push(dit!("il a {} images au lieu de {}", vue.images, voulue.nombre));
    }
    if (vue.duree_s - duree_s).abs() > une_image_s + 1.0 / F {
        fautes.push(dit!("l'image dure {:.2} s au lieu de {:.2} s", vue.duree_s, duree_s));
    }
    let cadre = (mesures.largeur.unwrap_or(0), mesures.hauteur.unwrap_or(0));
    if cadre != voulue.cadre {
        fautes.push(dit!("l'image fait {} × {} au lieu de {} × {}", cadre.0, cadre.1, voulue.cadre.0, voulue.cadre.1));
    }
    if fautes.is_empty() {
        return Ok(());
    }
    Err(refus(CodeErreur::FichierIllisible, &dit!("Le fichier fabriqué n'est pas bon, Régie ne l'a pas gardé : {}.", fautes.join(" ; "))))
}
