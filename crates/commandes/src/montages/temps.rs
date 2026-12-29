//! Le temps du montage, compté en images : la place des plans, ce qui se cale sur une image, et ce qui bouge quand un plan arrive
//! ou s'en va.
use crate::pose::mixage::fin_de;
use regie_formats::bornes::PARTIE_MIN_S;
use regie_formats::{Dessus, FormatMontage, Id, Montage, Partie, Rayon};
use std::collections::HashSet;

/// En images.
#[derive(Clone, Copy)]
pub(super) enum Decalage {
    Ajoute { a: i64, longueur: i64 },
    Retire { de: i64, longueur: i64 },
}

/// Le plus court qu'un plan ou un son puisse durer.
pub(super) fn plus_court(format: FormatMontage) -> i64 {
    (PARTIE_MIN_S * f64::from(format.images_par_s)).ceil() as i64
}

/// Une durée, en nombre entier d'images.
pub(super) fn calee(format: FormatMontage, duree_s: f64) -> f64 {
    format.instant_de(format.image_de(duree_s).max(plus_court(format)))
}

pub(super) fn caler_le_son(format: FormatMontage, son: &mut Partie) {
    son.debut_s = format.instant_de(format.image_de(son.debut_s));
    son.duree_s = son.duree_s.map(|duree| calee(format, duree));
}

pub(super) fn caler_le_dessus(format: FormatMontage, dessus: &mut Dessus) {
    dessus.debut_s = format.instant_de(format.image_de(dessus.debut_s));
    dessus.duree_s = calee(format, dessus.duree_s);
}

/// La place du plan `rang` : la somme de ceux d'avant.
pub(super) fn place(montage: &Montage, rang: usize) -> i64 {
    montage.plans.iter().take(rang).map(|p| montage.format.image_de(p.duree_s)).sum()
}

/// `fin` : celle des plans, avant le changement. Ce qui commence après n'est sur aucun plan, et rien ne suit un changement fait au bout.
fn decaler(debut: i64, sorte: Option<Rayon>, fin: i64, d: Decalage) -> i64 {
    match d {
        _ if debut >= fin => debut,
        Decalage::Retire { de, longueur } if de + longueur >= fin => debut,
        // Une musique posée depuis le début accompagne tout le film : un plan glissé devant ne la fait pas attendre.
        Decalage::Ajoute { a: 0, .. } if sorte == Some(Rayon::Musique) && debut == 0 => 0,
        Decalage::Ajoute { a, longueur } if debut >= a => debut + longueur,
        Decalage::Retire { de, longueur } if debut >= de + longueur => debut - longueur,
        Decalage::Retire { de, .. } if debut > de => de,
        _ => debut,
    }
}

/// `vers` reçoit et rend une image. Le rayon est celui de la piste, aucun par-dessus les plans.
pub(super) fn replacer(montage: &mut Montage, vers: impl Fn(i64, &Id, Option<Rayon>) -> i64) {
    let format = montage.format;
    let ici = |debut_s: f64, id: &Id, sorte: Option<Rayon>| format.instant_de(vers(format.image_de(debut_s), id, sorte));
    for piste in &mut montage.pistes {
        for son in &mut piste.parties {
            son.debut_s = ici(son.debut_s, &son.id, Some(piste.sorte));
        }
    }
    for dessus in &mut montage.dessus {
        dessus.debut_s = ici(dessus.debut_s, &dessus.id, None);
    }
}

/// Les sons, les textes et les images par-dessus. `partis` : ceux qui suivent un plan qu'on déplace ne bougent pas ici.
pub(super) fn decaler_le_reste(montage: &mut Montage, partis: &HashSet<Id>, fin: i64, d: Decalage) {
    replacer(montage, |debut, id, sorte| if partis.contains(id) { debut } else { decaler(debut, sorte, fin, d) });
}

/// Une voix qui passe par-dessus une coupe, ou qui continue après le dernier plan, n'est posée sur aucun : c'est elle qui mène,
/// et changer les images ne déplace rien d'autre. Sans cela, une image glissée devant ferait attendre toute la voix off.
pub(super) fn voix_menante(montage: &Montage) -> bool {
    let (format, assez) = (montage.format, plus_court(montage.format));
    let coupes: Vec<i64> = (1..=montage.plans.len()).map(|rang| place(montage, rang)).collect();
    montage.pistes.iter().filter(|p| p.sorte == Rayon::Voix).flat_map(|p| &p.parties).any(|voix| {
        let duree_s = voix.duree_s.unwrap_or(f64::INFINITY).min(montage.reste_s(voix));
        let (debut, fin) = (format.image_de(voix.debut_s), format.image_de(voix.debut_s + duree_s));
        coupes.iter().any(|coupe| coupe - debut >= assez && fin - coupe >= assez)
    })
}

/// Ce qui tient en entier dans ce morceau du montage. Un son posé pile à la fin des plans n'est pas dans le dernier, même si rien
/// n'en dépasse.
pub(super) fn dedans(montage: &Montage, de: i64, a: i64) -> HashSet<Id> {
    let (format, fin_s) = (montage.format, montage.fin_des_plans_s());
    let sons = montage.sons().map(|s| (&s.id, s.debut_s, fin_de(s.debut_s, s.duree_s, montage.reste_s(s), fin_s)));
    let dessus = montage.dessus.iter().map(|d| (&d.id, d.debut_s, d.debut_s + d.duree_s));
    sons.chain(dessus).filter(|(_, debut_s, fin_s)| (de..a).contains(&format.image_de(*debut_s)) && format.image_de(*fin_s) <= a).map(|(id, ..)| id.clone()).collect()
}
