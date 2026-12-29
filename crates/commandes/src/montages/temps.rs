//! Le temps du montage, compté en images : la place des plans, ce qui se cale sur une image, et ce qui bouge quand un plan arrive
//! ou s'en va.
use crate::pose::mixage::fin_de;
use regie_formats::bornes::PARTIE_MIN_S;
use regie_formats::{FormatMontage, Id, Montage, Partie, Rayon};
use std::collections::HashSet;

/// En images.
#[derive(Clone, Copy)]
pub(super) enum Decalage {
    Ajoute { a: i64, longueur: i64 },
    Retire { de: i64, longueur: i64 },
}

/// Le plus court qu'un plan ou un son puisse durer.
pub(super) fn plus_court(format: FormatMontage) -> i64 {
    // Trois images à 30 par seconde, et non quatre : 0,1 × 30 dépasse 3 d'un milliardième.
    (PARTIE_MIN_S * f64::from(format.images_par_s) - 1e-9).ceil() as i64
}

/// Une durée, en nombre entier d'images.
pub(super) fn calee(format: FormatMontage, duree_s: f64) -> f64 {
    format.instant_de(format.image_de(duree_s).max(plus_court(format)))
}

pub(super) fn caler_le_son(format: FormatMontage, son: &mut Partie) {
    son.debut_s = format.instant_de(format.image_de(son.debut_s));
    son.duree_s = son.duree_s.map(|duree| calee(format, duree));
}

/// La place du plan `rang` : la somme de ceux d'avant.
pub(super) fn place(montage: &Montage, rang: usize) -> i64 {
    montage.plans.iter().take(rang).map(|p| montage.format.image_de(p.duree_s)).sum()
}

fn decaler(debut: i64, sorte: Rayon, d: Decalage) -> i64 {
    match d {
        // Une musique posée depuis le début accompagne tout le film : un plan glissé devant ne la fait pas attendre.
        Decalage::Ajoute { a: 0, .. } if sorte == Rayon::Musique && debut == 0 => 0,
        Decalage::Ajoute { a, longueur } if debut >= a => debut + longueur,
        Decalage::Retire { de, longueur } if debut >= de + longueur => debut - longueur,
        Decalage::Retire { de, .. } if debut > de => de,
        _ => debut,
    }
}

/// `partis` : ceux qui suivent un plan qu'on déplace ne bougent pas ici.
pub(super) fn decaler_les_sons(montage: &mut Montage, partis: &HashSet<Id>, d: Decalage) {
    let format = montage.format;
    for piste in &mut montage.pistes {
        for son in piste.parties.iter_mut().filter(|s| !partis.contains(&s.id)) {
            son.debut_s = format.instant_de(decaler(format.image_de(son.debut_s), piste.sorte, d));
        }
    }
}

/// Les sons qui tiennent en entier dans ce morceau du montage.
pub(super) fn dedans(montage: &Montage, de: i64, a: i64) -> HashSet<Id> {
    let (format, fin_s) = (montage.format, montage.duree_s());
    let tient = |son: &&Partie| {
        let fin = fin_de(son.debut_s, son.duree_s, montage.reste_s(son), fin_s);
        format.image_de(son.debut_s) >= de && format.image_de(fin) <= a
    };
    montage.sons().filter(tient).map(|son| son.id.clone()).collect()
}
