//! Deux sons d'une piste qu'un plan retiré ou déplacé pousse l'un sur l'autre se séparent : sinon l'un cacherait l'autre, et on ne
//! pourrait plus le prendre. Le même calcul que `ecrans/montage/demeler.ts`.
use crate::pose::mixage::fin_de;
use regie_formats::bornes::PISTES_MAX;
use regie_formats::{Id, Montage, Partie, PisteMontage};
use std::collections::{HashMap, HashSet};

/// Où chaque son commence et finit, sans la fin du montage qui le couperait.
type Bouts = HashMap<Id, (f64, f64)>;

/// Ceux qui se croisaient déjà dans `avant`, un fondu enchaîné par exemple, restent ensemble. À court de pistes, le son reste où il est.
pub(super) fn demeler(avant: &Montage, apres: &mut Montage) {
    // Un son joué jusqu'au bout de son fichier ne s'arrête pas pile sur une image : il mord un peu sur le suivant.
    let marge = 0.5 / f64::from(apres.format.images_par_s);
    let (anciens, ici) = (bouts(avant), bouts(apres));
    let croise = |bouts: &Bouts, a: &Id, b: &Id| bouts.get(a).zip(bouts.get(b)).is_some_and(|(a, b)| a.1.min(b.1) - a.0.max(b.0) > marge);
    let mut partis = Vec::new();
    for (rang, piste) in apres.pistes.iter_mut().enumerate() {
        // Le dernier garde sa place : c'est le son du plan parti qui s'en va, pas la suite de la voix.
        let mut restent = Vec::new();
        for son in std::mem::take(&mut piste.parties).into_iter().rev() {
            if restent.iter().any(|autre: &Partie| croise(&ici, &son.id, &autre.id) && !croise(&anciens, &son.id, &autre.id)) {
                partis.push((rang, son));
            } else {
                restent.push(son);
            }
        }
        restent.reverse();
        piste.parties = restent;
    }
    for (de, son) in partis {
        let (sorte, coupee) = (apres.pistes[de].sorte, apres.pistes[de].coupee);
        let libre = apres.pistes.iter().position(|p| p.sorte == sorte && p.coupee == coupee && !p.parties.iter().any(|autre| croise(&ici, &son.id, &autre.id)));
        let neuve = if libre.is_none() && apres.pistes.len() < PISTES_MAX { id_neuf(apres, &ici, &son.id) } else { None };
        match neuve {
            Some(id) => apres.pistes.push(PisteMontage { id, sorte, coupee, parties: vec![son] }),
            None => apres.pistes[libre.unwrap_or(de)].parties.push(son),
        }
    }
}

fn bouts(montage: &Montage) -> Bouts {
    montage.sons().map(|s| (s.id.clone(), (s.debut_s, fin_de(s.debut_s, s.duree_s, montage.reste_s(s), f64::INFINITY)))).collect()
}

/// Tiré de celui du son : la page et le moteur nomment la piste pareil. Un identifiant a 40 caractères au plus.
fn id_neuf(montage: &Montage, sons: &Bouts, son: &Id) -> Option<Id> {
    let pris: HashSet<&Id> = montage.plans.iter().map(|p| &p.id).chain(montage.dessus.iter().map(|d| &d.id)).chain(montage.pistes.iter().map(|p| &p.id)).chain(sons.keys()).collect();
    let debut: String = son.as_str().chars().take(36).collect();
    (0..100).filter_map(|numero| Id::try_from(format!("{debut}-p{numero}")).ok()).find(|id| !pris.contains(id))
}
