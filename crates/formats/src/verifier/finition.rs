use regie_langues::dit;
use super::{chemin, controle, chemins_courts, noms_courts, refus};
use crate::{bornes::*, ChoixMusique, DepartCouverture, Erreur, Fabrique, Fiche, Id, Partie, Piste, Volume};
use std::collections::{BTreeSet, HashSet};

pub(super) fn entre(valeur: f64, min: f64, max: f64) -> bool {
    (min..=max).contains(&valeur)
}

pub(super) fn volume(volume: &Volume) -> bool {
    let sain = |db: f64| entre(db, VOLUME_MIN_DB, VOLUME_MAX_DB);
    match volume {
        Volume::Constant(db) => sain(*db),
        Volume::Points(points) => {
            let dans_l_ordre = points.windows(2).all(|deux| deux[0].t < deux[1].t);
            (POINTS_VOLUME_MIN..=POINTS_VOLUME_MAX).contains(&points.len()) && dans_l_ordre && points.iter().all(|p| entre(p.t, 0.0, INSTANT_MAX_S) && sain(p.db))
        }
    }
}

pub(super) fn partie(partie: &Partie) -> Result<(), Erreur> {
    if !entre(partie.debut_s, 0.0, INSTANT_MAX_S) || !entre(partie.depart_s, 0.0, INSTANT_MAX_S) || !partie.duree_s.is_none_or(|d| entre(d, PARTIE_MIN_S, INSTANT_MAX_S)) {
        return Err(refus(dit!("Un morceau est placé hors de la vidéo, ou trop court.")));
    }
    if !entre(partie.vitesse, VITESSE_MIN, VITESSE_MAX) || !entre(partie.fondu_debut_s, 0.0, FONDU_MAX_S) || !entre(partie.fondu_fin_s, 0.0, FONDU_MAX_S) {
        return Err(refus(&dit!("Vitesse de {VITESSE_MIN} à {VITESSE_MAX}, fondus de {FONDU_MAX_S} secondes au plus.")));
    }
    if !volume(&partie.volume) {
        return Err(refus(&dit!("Volume de {VOLUME_MIN_DB} à {VOLUME_MAX_DB} dB, en {POINTS_VOLUME_MAX} points au plus.")));
    }
    Ok(())
}

pub(super) fn pistes(pistes: &[Piste]) -> Result<(), Erreur> {
    let parties = || pistes.iter().flat_map(|p| &p.parties);
    if pistes.len() > PISTES_MAX || parties().count() > PARTIES_MAX {
        return Err(refus(&dit!("{PISTES_MAX} pistes et {PARTIES_MAX} morceaux au plus.")));
    }
    // Elle se règle dans un montage : ici, rien ne l'entendrait.
    if parties().any(|p| p.baisse_db.is_some()) {
        return Err(refus(dit!("« Baisser sous la voix » se règle dans un montage.")));
    }
    let mut vus = HashSet::new();
    if pistes.iter().any(|p| p.parties.is_empty()) || !pistes.iter().map(|p| &p.id).chain(parties().map(|p| &p.id)).all(|id| vus.insert(id)) {
        return Err(refus(dit!("Une piste est vide, ou deux morceaux portent le même identifiant.")));
    }
    parties().try_for_each(partie)
}

pub(super) fn choix(choix: ChoixMusique, deja: &BTreeSet<Id>) -> Result<(), Erreur> {
    if deja.len() > SONS_MONTAGE_MAX {
        return Err(refus(&dit!("{SONS_MONTAGE_MAX} morceaux au plus.")));
    }
    if choix != ChoixMusique::DejaDedans && !deja.is_empty() {
        return Err(refus(dit!("Ces morceaux ne se notent que pour une vidéo qui a déjà sa musique.")));
    }
    Ok(())
}

impl DepartCouverture {
    pub(super) fn verifier(&self) -> Result<(), Erreur> {
        match self {
            Self::Instant { instant_s } if !entre(*instant_s, 0.0, INSTANT_MAX_S) => Err(refus(dit!("Cette seconde n'existe pas dans la vidéo."))),
            Self::Fichier { lieu } => chemin(lieu),
            Self::Instant { .. } | Self::Element { .. } => Ok(()),
        }
    }
}

pub(super) fn legende(texte: &str) -> Result<(), Erreur> {
    if texte.chars().count() <= LEGENDE_CARACTERES { Ok(()) } else { Err(refus(&dit!("Cette légende est trop longue : {LEGENDE_CARACTERES} caractères au plus."))) }
}

/// Des plafonds seulement, comme le reste de la fiche.
pub(super) fn tient(fiche: &Fiche) -> bool {
    let pistes = &fiche.musique.pistes;
    let parties = || pistes.iter().flat_map(|p| &p.parties);
    let peu_de_points = parties().all(|p| matches!(&p.volume, Volume::Points(points) if points.len() <= POINTS_VOLUME_MAX) || matches!(p.volume, Volume::Constant(_)));
    let courte = |f: &Fabrique| f.empreintes.len().max(f.sous_titres.len()) <= FABRIQUE_VERSIONS && noms_courts(f.empreintes.iter().chain(&f.sous_titres).chain([&f.reglages, &f.le])) && chemins_courts(std::iter::once(&f.chemin).chain(&f.depart));
    pistes.len() <= PISTES_MAX
        && parties().count() <= PARTIES_MAX
        && peu_de_points
        // Ceux qu'on entend dans une vidéo sortie d'un montage.
        && fiche.musique.deja.len() <= SONS_MONTAGE_MAX
        && fiche.legendes.values().all(|l| l.chars().count() <= LEGENDE_CARACTERES)
        && fiche.fabriques.values().all(courte)
        && controle::tient(&fiche.controle)
        && fiche.lecons_vues.len() <= LECONS_MAX
}
