//! La version finale : la vidéo de départ, et sa musique mélangée sous la voix. L'image n'est jamais recompressée.
mod baisse;
mod bande_son;
mod brouillon;
pub(crate) mod fiche;
mod image;
mod jonction;
mod melange;
pub(crate) mod mixage;
pub(crate) mod niveau;
pub(crate) mod place;
mod plan;
mod preparer;
mod son;
mod travail;

#[cfg(all(test, unix))]
pub(crate) use place::essai::place_libre;

#[cfg(test)]
pub(crate) use travail::Pose;
pub(crate) use bande_son::{coudre, ACoudre, Images};
pub(crate) use jonction::SorteSon;
pub(crate) use travail::lancer;

use regie_langues::dit;
use crate::ecriture::remettre_au_disque;
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::medias::{mesurer, patience};
use crate::sources::{dans_le_nuage, Trace};
use crate::travaux::Suivi;
use crate::Programmes;
use brouillon::{Brouillon, OCTETS_PAR_TRAME};
use image::{regarder, Regard};
use jonction::{joindre, AEcrire, Controle};
use regie_formats::bornes::INSTANT_MAX_S;
use regie_formats::{CodeErreur, Erreur, Id, Mesures, Piste, LUFS_DEPART};
pub(crate) use son::Source;
use std::collections::BTreeMap;
use std::fs::{File, Metadata};
use std::path::{Path, PathBuf};

/// À changer avec tout ce qui change le son : les versions déjà fabriquées deviennent dépassées.
pub(crate) const RECETTE: u32 = 1;
/// Échantillons par seconde.
const F: f64 = 48_000.0;
fn illisible() -> &'static str {
    dit!("Cette vidéo ne se lit pas : elle est abîmée, ou pas finie d'écrire. Vérifie-la dans un autre lecteur.")
}

/// Le son à sa vitesse : la hauteur gardée, ou montée avec elle. `avant` amène le son à 48 000 Hz.
pub(crate) fn a_la_vitesse(vitesse: f64, garder_hauteur: bool, avant: &str) -> String {
    match (vitesse == 1.0, garder_hauteur) {
        (true, _) => avant.to_owned(),
        (false, true) => format!("{avant},atempo={vitesse}"),
        (false, false) => format!("{avant},asetrate={},aresample=48000", (F * vitesse).round()),
    }
}

/// À gauche, à droite.
pub(crate) type Trame = [f32; 2];

pub(crate) struct Morceau {
    pub titre: String,
    /// Réel : liens résolus.
    pub chemin: PathBuf,
}

impl Morceau {
    /// Là, et pas resté en ligne : de quoi refuser avant tout travail.
    fn verifier(&self) -> Result<(), Erreur> {
        match self.chemin.metadata().ok().filter(|m| m.is_file()) {
            None => Err(refus(CodeErreur::Introuvable, &dit!("« {} » : le fichier de ce morceau n'est plus là. Remplace-le, puis recommence.", self.titre))),
            Some(infos) if dans_le_nuage(&infos) => Err(refus(CodeErreur::FichierIllisible, &dit!("« {} » est resté en ligne. Télécharge le dossier de Régie sur cet ordinateur, puis recommence.", self.titre))),
            Some(_) => Ok(()),
        }
    }

    fn illisible(&self) -> String {
        dit!("« {} » ne se lit pas : ce fichier est abîmé, ou n'est pas un son. Remplace-le, puis recommence.", self.titre)
    }
}

pub(crate) struct Demande<'d> {
    /// Une vidéo ou un son, chemin réel.
    pub depart: &'d Path,
    pub pistes: &'d [Piste],
    pub morceaux: &'d BTreeMap<Id, Morceau>,
    /// Là où une musique qui baisse sous la voix doit baisser. Rien hors d'un montage.
    pub parle: &'d [(f64, f64)],
    /// Où écrire ce qui ne sert que pendant le travail.
    pub provisoires: &'d Path,
    /// Le fichier à écrire. Raté ou arrêté, c'est à qui l'a nommé de le retirer (`fabriques::EnCours`).
    pub sortie: &'d Path,
}

/// Ce qu'on sait du fichier écrit, mesuré dans ce fichier.
#[derive(Debug)]
pub(crate) struct Posee {
    pub empreinte: String,
    pub duree_s: f64,
    pub lufs: f64,
    pub crete_db: f64,
}

/// De quelle part à quelle part du travail une étape fait avancer.
#[derive(Clone, Copy)]
pub(crate) struct Avancee<'s> {
    pub suivi: &'s Suivi<'s>,
    pub de: f64,
    pub a: f64,
}

impl Avancee<'_> {
    pub(crate) fn avancer(&self, part: f64) {
        self.suivi.avancer(self.de + (self.a - self.de) * part.clamp(0.0, 1.0));
    }

    pub(crate) fn bout(self, de: f64, a: f64) -> Self {
        let place = |part: f64| self.de + (self.a - self.de) * part;
        Self { de: place(de), a: place(a), ..self }
    }
}

fn echantillon(secondes: f64) -> u64 {
    (secondes * F).round() as u64
}

/// La vidéo de départ, là et pas restée en ligne.
pub(crate) fn regarder_le_depart(depart: &Path) -> Result<Metadata, Erreur> {
    let infos = depart.metadata().ok().filter(|m| m.is_file()).ok_or_else(fichier_introuvable)?;
    if dans_le_nuage(&infos) {
        return Err(refus(CodeErreur::FichierIllisible, dit!("Cette vidéo est restée en ligne. Télécharge-la sur cet ordinateur, puis recommence.")));
    }
    Ok(infos)
}

/// Ce qui change selon ce qu'on fabrique.
struct Voulu {
    /// Faux quand seul le niveau du son de départ se règle.
    musique: bool,
    sans_son: &'static str,
    change: &'static str,
}

pub(crate) fn poser(programmes: &Programmes, demande: &Demande<'_>, suivi: &Suivi<'_>) -> Result<Posee, Erreur> {
    plan::verifier(demande.pistes)?;
    let ce = Voulu { musique: true, sans_son: dit!("Cette vidéo n'a pas de son : la musique ne peut pas être réglée sous la voix."), change: dit!("Cette vidéo a changé pendant la pose de la musique. Recommence quand elle est finie.") };
    monter(programmes, demande, LUFS_DEPART, &ce, suivi)
}

/// La même chaîne sans musique : seul le niveau du son change.
pub(crate) fn regler_le_volume(programmes: &Programmes, depart: &Path, lufs: f64, provisoires: &Path, sortie: &Path, suivi: &Suivi<'_>) -> Result<Posee, Erreur> {
    let demande = Demande { depart, pistes: &[], morceaux: &BTreeMap::new(), parle: &[], provisoires, sortie };
    let ce = Voulu { musique: false, sans_son: dit!("Cette vidéo n'a pas de son."), change: dit!("Le fichier a changé pendant la préparation. Recommence quand il est fini.") };
    monter(programmes, &demande, lufs, &ce, suivi)
}

fn monter(programmes: &Programmes, demande: &Demande<'_>, voulu: f64, ce: &Voulu, suivi: &Suivi<'_>) -> Result<Posee, Erreur> {
    let etape = |de, a| Avancee { suivi, de, a };
    let infos = regarder_le_depart(demande.depart)?;
    let mesures = mesurer(programmes, demande.depart, suivi.arret).map_err(|e| e.dire(illisible()))?;
    if mesures.codec_son.is_none() {
        return Err(refus(CodeErreur::DemandeInvalide, ce.sans_son));
    }
    // Une voix qui commence après l'image garde son retard.
    let voix = Source::ouvrir(programmes, demande.depart, "aresample=48000:async=1:first_pts=0", suivi.arret).map_err(|e| e.dire(illisible()))?;
    let image = mesures.codec_video.as_ref().map(|_| regarder(programmes, demande.depart, Regard::Paquets, mesures.duree_s, suivi.arret)).transpose().map_err(|e| e.dire(illisible()))?;
    let compter = || voix.lire(echantillon(INSTANT_MAX_S) + 1, suivi.arret, &mut |_, _| Ok(())).map_err(|e| e.dire(illisible()));
    let total = match &image {
        Some(image) if ce.musique => echantillon(image.duree_s),
        // Sans musique, rien n'est coupé : le son peut dépasser l'image.
        Some(image) => echantillon(image.duree_s).max(compter()?),
        None => compter()?,
    };
    let duree_s = total as f64 / F;
    if total == 0 || duree_s > INSTANT_MAX_S {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Régie pose une musique sur une vidéo de douze heures au plus.")));
    }
    suivi.avancer(0.03);
    let final_octets = infos.len() + SorteSon::M4a.octets(duree_s);
    std::fs::create_dir_all(demande.provisoires).map_err(disque)?;
    let a_cote = demande.sortie.parent().unwrap_or(demande.sortie);
    place::verifier(&[(demande.provisoires, total * OCTETS_PAR_TRAME), (a_cote, final_octets)])?;

    let plan = plan::faire(programmes, demande.pistes, demande.morceaux, demande.parle, duree_s, etape(0.03, 0.10))?;
    let mut brouillon = Brouillon::creer(demande.provisoires, total).map_err(disque)?;
    melange::ajouter_la_musique(&plan, &mut brouillon, etape(0.10, 0.22))?;
    let crete = melange::ajouter_la_voix(Some(&voix), ce.musique, &mut brouillon, illisible(), etape(0.22, 0.30))?;
    let gain = niveau::regler(programmes, &mut brouillon, crete, voulu, etape(0.30, 0.75))?.ok_or_else(|| refus(CodeErreur::FichierIllisible, dit!("Ce son est trop court ou trop faible pour être réglé.")))?;
    let controle = Controle { sortie: demande.sortie, image: image.as_ref().map(|i| (demande.depart, i)), duree_s, lufs: Some(voulu) };
    // Sous son autre étiquette, les lecteurs d'Apple refusent la même image.
    let retouche: Option<&[&str]> = mesures.codec_video.as_deref().map(|codec| if codec == "hevc" { &["-tag:v", "hvc1"][..] } else { &[] });
    let a_ecrire = AEcrire { depart: Some(demande.depart), image: retouche, sorte: SorteSon::M4a, sortie: demande.sortie, octets_max: final_octets + place::MARGE };
    let mut ecrire = |gain, etape: Avancee<'_>| {
        joindre(programmes, &a_ecrire, &mut brouillon, gain, etape.bout(0.0, 0.5)).map_err(|e| e.dire(impossible(&mesures)))?;
        controle.ecouter(programmes, etape.bout(0.5, 1.0)).map_err(|e| e.dire(dit!("Le fichier fabriqué ne se relit pas.")))
    };
    let mut entendu = ecrire(gain, etape(0.75, 0.88))?;
    if let Some(gain) = niveau::corriger(gain, &entendu.niveau, voulu) {
        entendu = ecrire(gain, etape(0.88, 0.97))?;
    }
    drop(brouillon);
    controle.faire(programmes, &entendu, etape(0.97, 0.98))?;
    if demande.depart.metadata().map(|m| Trace::new(&m)).ok() != Some(Trace::new(&infos)) {
        return Err(refus(CodeErreur::ChangeAilleurs, ce.change));
    }
    let empreinte = crate::fabriques::empreinte(demande.sortie, suivi.arret).map_err(|e| e.dire(illisible()))?;
    File::options().write(true).open(demande.sortie).and_then(|f| remettre_au_disque(&f)).map_err(disque)?;
    Ok(Posee { empreinte, duree_s, lufs: entendu.niveau.lufs, crete_db: entendu.niveau.crete_db })
}

fn impossible(mesures: &Mesures) -> &'static str {
    if mesures.codec_video.is_some() { dit!("L'image de cette vidéo ne se range pas dans un fichier MP4 sans être recompressée. Exporte-la en H.264 ou en HEVC, puis recommence.") } else { dit!("Le nouveau son n'a pas pu être écrit. Recommence.") }
}
