//! Ce qu'on entend dans la vidéo, comme le mélange le lit : chaque son à la vitesse 1, sur un WAV qui porte déjà la sienne.
use crate::horloge::nouvel_id;
use crate::montages::prets::SonPret;
use crate::montages::sons::sons_des_plans;
use crate::montages::vue::la_voix;
use crate::pose::Morceau;
use regie_formats::{Id, Montage, Partie, Piste};
use std::collections::BTreeMap;

/// Moins qu'un échantillon à 48 000 Hz : un son qui part là n'a rien à dire.
const RIEN_S: f64 = 1.0 / 48_000.0;

pub(super) struct Sons {
    pub pistes: Vec<Piste>,
    pub morceaux: BTreeMap<Id, Morceau>,
    /// Là où l'on parle.
    pub parle: Vec<(f64, f64)>,
}

/// `montage` : sans ses pistes coupées.
pub(super) fn rassembler(montage: &Montage, prets: &[(Id, SonPret)]) -> Sons {
    let wavs: Vec<(Id, &Id, &SonPret)> = prets.iter().map(|(media, son)| (nouvel_id(), media, son)).collect();
    let poser = |partie: &Partie| {
        let (wav, ..) = wavs.iter().find(|(_, media, son)| **media == partie.morceau && son.sert(partie))?;
        // La page le saute aussi : un départ après la fin du fichier ne s'entend pas.
        (montage.reste_s(partie) > RIEN_S).then(|| Partie { morceau: wav.clone(), depart_s: partie.depart_s / partie.vitesse, vitesse: 1.0, garder_hauteur: true, ..partie.clone() })
    };
    let piste = |parties: &[Partie]| Piste { id: nouvel_id(), coupee: false, parties: parties.iter().filter_map(poser).collect() };
    let pistes = std::iter::once(piste(&sons_des_plans(montage))).chain(montage.pistes.iter().map(|p| piste(&p.parties))).filter(|p| !p.parties.is_empty()).collect();
    let titre = |media: &Id| montage.media(media).map_or_else(String::new, |m| m.nom.clone());
    let morceaux = wavs.iter().map(|(wav, media, son)| (wav.clone(), Morceau { titre: titre(media), chemin: son.wav.clone() })).collect();
    Sons { pistes, morceaux, parle: la_voix(montage, prets) }
}
