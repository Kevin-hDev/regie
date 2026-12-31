//! Le montage passe à une autre cadence.
use super::changer::au_plus;
use super::temps::plus_court;
use regie_formats::{FormatMontage, Montage};

/// Tout finit à l'image la plus proche de son ancienne fin : arrondir les durées décalerait l'image du son, et ouvrirait un trou entre
/// deux moitiés.
pub(super) fn changer_le_format(montage: &mut Montage, format: FormatMontage) {
    let ancien = std::mem::replace(&mut montage.format, format);
    let ici = |image: i64| format.image_de(ancien.instant_de(image));
    let recaler = |debut_s: &mut f64, duree_s: Option<&mut f64>| {
        let debut = ancien.image_de(*debut_s);
        if let Some(duree_s) = duree_s {
            *duree_s = format.instant_de((ici(debut + ancien.image_de(*duree_s)) - ici(debut)).max(plus_court(format)));
        }
        *debut_s = format.instant_de(ici(debut));
    };
    let (mut fin_avant, mut place) = (0, 0);
    for plan in &mut montage.plans {
        fin_avant += ancien.image_de(plan.duree_s);
        let media = montage.medias.iter().find(|m| m.id == plan.media);
        let au_plus = media.map_or(i64::MAX, |m| au_plus(format, m, plan));
        let images = (ici(fin_avant) - place).min(au_plus).max(plus_court(format));
        plan.duree_s = format.instant_de(images);
        place += images;
    }
    montage.pistes.iter_mut().flat_map(|p| &mut p.parties).for_each(|son| recaler(&mut son.debut_s, son.duree_s.as_mut()));
    montage.dessus.iter_mut().for_each(|dessus| recaler(&mut dessus.debut_s, Some(&mut dessus.duree_s)));
}
