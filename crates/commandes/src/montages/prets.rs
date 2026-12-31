//! Les noms des copies d'un média, et ce qui en est prêt : le travail les fait, la vue les montre.
use crate::cache::{cle, Cache};
use crate::medias::{bande, wav, Medias};
use crate::sources::Trace;
use regie_formats::{Genre, MediaMontage, Montage, Partie};
use std::path::PathBuf;

/// Le fichier de départ d'un média, tel qu'il est.
pub(super) type Situe = (PathBuf, Trace);

/// À changer avec les réglages : les copies déjà faites seront refaites.
pub(super) fn nommer_la_copie(recette: &str, (chemin, trace): &Situe) -> String {
    cle(recette, chemin, trace.octets, trace.modifie)
}

/// Le WAV d'un média à une vitesse : sa clé et ses filtres.
pub(super) fn son(situe: &Situe, vitesse: f64, garder_hauteur: bool) -> (String, String) {
    let filtres = crate::pose::a_la_vitesse(vitesse, garder_hauteur, wav::CALE);
    (nommer_la_copie(&format!("wav 1 {filtres}"), situe), filtres)
}

/// Les vitesses où ce média s'écoute : la sienne, qui dessine son onde et se joue en attendant les autres, puis celles de ses
/// plans et de ses sons posés.
pub(super) fn vitesses(montage: &Montage, media: &MediaMontage) -> Vec<(f64, bool)> {
    if media.genre == Genre::Image || media.mesures.codec_son.is_none() {
        return Vec::new();
    }
    let mut vitesses = vec![(1.0, true)];
    let des_plans = montage.plans.iter().filter(|p| p.media == media.id && p.vitesse != 1.0).map(|p| (p.vitesse, p.garder_hauteur));
    let des_sons = montage.sons().filter(|p| p.morceau == media.id).map(|p| (p.vitesse, p.garder_hauteur));
    for voulue in des_plans.chain(des_sons) {
        if !vitesses.contains(&voulue) {
            vitesses.push(voulue);
        }
    }
    vitesses
}

/// Ce que la page lit comme fichier d'origine.
pub(super) enum Original {
    Pas,
    Depart,
    Copie(PathBuf),
}

pub(super) struct SonPret {
    pub vitesse: f64,
    pub garder_hauteur: bool,
    pub wav: PathBuf,
    pub niveaux: PathBuf,
}

impl SonPret {
    /// Fait pour cette partie : à la vitesse 1, garder la hauteur ne change rien.
    pub(super) fn sert(&self, partie: &Partie) -> bool {
        self.vitesse == partie.vitesse && (self.vitesse == 1.0 || self.garder_hauteur == partie.garder_hauteur)
    }
}

/// Ce qui est prêt d'un média : rien n'est lu ni fabriqué ici.
pub(super) struct Pret {
    pub legere: Option<PathBuf>,
    pub original: Original,
    pub bande: Option<PathBuf>,
    pub sons: Vec<SonPret>,
    pub complet: bool,
    /// Ce qui a empêché de finir, s'il manque quelque chose.
    pub panne: Option<String>,
}

pub(super) fn chercher(copies: &Cache, montage: &Montage, media: &MediaMontage, situe: &Situe) -> Pret {
    let trouver = |recette: &str, extension: &str| copies.trouver(&nommer_la_copie(recette, situe), extension);
    let voulues = vitesses(montage, media);
    let sons: Vec<SonPret> = voulues.iter().filter_map(|&(vitesse, garder_hauteur)| {
        let (cle, _) = son(situe, vitesse, garder_hauteur);
        Some(SonPret { vitesse, garder_hauteur, wav: copies.trouver(&cle, "wav")?, niveaux: copies.trouver(&cle, "niveaux")? })
    }).collect();
    let mut pret = Pret { legere: None, original: Original::Pas, bande: None, complet: sons.len() == voulues.len(), sons, panne: None };
    match media.genre {
        Genre::Image => {
            pret.legere = trouver("photo 1", "png").or_else(|| trouver("photo 1", "jpg"));
            pret.original = pret.legere.clone().map_or(Original::Pas, Original::Copie);
            pret.complet = pret.legere.is_some();
        }
        Genre::Video => {
            pret.legere = trouver("legere 1", "mp4");
            pret.bande = trouver(bande::RECETTE, "jpg");
            let verdict = trouver("lisible 1", "txt").and_then(|v| std::fs::read_to_string(v).ok());
            pret.original = match verdict.as_deref() {
                Some("direct") => Original::Depart,
                Some(_) => trouver("pleine 1", "mp4").map_or(Original::Pas, Original::Copie),
                None => Original::Pas,
            };
            pret.complet &= pret.legere.is_some() && pret.bande.is_some() && !matches!(pret.original, Original::Pas);
        }
        _ => {}
    }
    if !pret.complet {
        pret.panne = trouver("panne 1", "txt").and_then(|p| std::fs::read_to_string(p).ok());
    }
    pret
}

pub(super) fn bande_vue(medias: &Medias, chemin: PathBuf, media: &MediaMontage) -> regie_formats::Bande {
    let bande::Grille { pas_s, nombre, largeur } = bande::grille(&media.mesures);
    regie_formats::Bande { adresse: medias.adresse(chemin), pas_s, colonnes: bande::COLONNES, nombre, largeur, hauteur: bande::HAUTEUR }
}
