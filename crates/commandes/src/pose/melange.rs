//! Les parties, puis la voix, ajoutées au brouillon. Rien n'est gardé en mémoire, quelle que soit la durée.
use regie_langues::dit;
use super::baisse::part_de_baisse;
use super::brouillon::Brouillon;
use super::mixage::{gain_a, BORD_S};
use super::plan::{Groupe, Plan};
use super::son::Source;
use super::{echantillon, Avancee, F};
use crate::erreurs::refus;
use crate::programmes::Echec;
use regie_formats::{CodeErreur, Erreur};

/// Sous ce niveau, une musique ne s'entend pas.
const MUETTE_DB: f64 = -70.0;

pub(super) fn ajouter_la_musique(plan: &Plan<'_>, brouillon: &mut Brouillon, etape: Avancee<'_>) -> Result<(), Erreur> {
    let nombre = plan.groupes.len() as f64;
    for (fait, groupe) in plan.groupes.iter().enumerate() {
        let etape = etape.bout(fait as f64 / nombre, (fait + 1) as f64 / nombre);
        ajouter_un_groupe(plan, groupe, brouillon, etape).map_err(|e| e.dire(&groupe.morceau.illisible()))?;
    }
    Ok(())
}

/// D'où à où dans le morceau joué, et à partir d'où dans la vidéo. En échantillons.
struct Trajet {
    piste: usize,
    rang: usize,
    depart: u64,
    debut: u64,
    nombre: u64,
    baisse_db: Option<f64>,
}

fn ajouter_un_groupe(plan: &Plan<'_>, groupe: &Groupe<'_>, brouillon: &mut Brouillon, etape: Avancee<'_>) -> Result<(), Echec> {
    let trajets: Vec<Trajet> = groupe.parties.iter().map(|placee| {
        let bornee = &plan.pistes[placee.piste][placee.rang];
        let (debut, fin) = (echantillon(bornee.debut_s), echantillon(bornee.fin_s + BORD_S).min(brouillon.total));
        Trajet { piste: placee.piste, rang: placee.rang, depart: echantillon(placee.depart_s()), debut, nombre: fin.saturating_sub(debut), baisse_db: placee.partie.baisse_db }
    }).collect();
    let max = trajets.iter().map(|t| t.depart + t.nombre).max().unwrap_or(0);
    groupe.son.lire(max, etape.suivi.arret, &mut |place, trames| {
        let suite = place + trames.len() as u64;
        for Trajet { piste, rang, depart, debut, nombre, baisse_db } in &trajets {
            let (de, a) = (place.max(*depart), suite.min(depart + nombre));
            if de >= a {
                continue;
            }
            let (ou, parties) = (debut + de - depart, &plan.pistes[*piste]);
            brouillon.modifier(ou, a - de, |i, somme| {
                let t = (ou + i) as f64 / F;
                let baisse = baisse_db.map_or(1.0, |db| 10_f64.powf(-db * part_de_baisse(plan.parle, t) / 20.0));
                let gain = gain_a(parties, *rang, t) * baisse;
                let son = trames[(de - place + i) as usize];
                *somme = [somme[0] + (f64::from(son[0]) * gain) as f32, somme[1] + (f64::from(son[1]) * gain) as f32];
            })?;
        }
        etape.avancer(suite as f64 / max as f64);
        Ok(())
    })?;
    Ok(())
}

/// Ajoute la voix, s'il y en a une à ajouter, et rend la crête de l'ensemble. Sans musique, on règle le seul son de départ.
pub(super) fn ajouter_la_voix(voix: Option<&Source<'_>>, avec_musique: bool, brouillon: &mut Brouillon, illisible: &str, etape: Avancee<'_>) -> Result<f64, Erreur> {
    let (mut crete_musique, mut crete) = (0_f32, 0_f32);
    let plus_fort = |trame: &[f32; 2]| trame[0].abs().max(trame[1].abs());
    let total = brouillon.total;
    let mut entendre = |place: u64, nombre: u64, voix: &[[f32; 2]]| {
        brouillon.modifier(place, nombre, |i, somme| {
            crete_musique = crete_musique.max(plus_fort(somme));
            if let Some(voix) = voix.get(i as usize) {
                *somme = [somme[0] + voix[0], somme[1] + voix[1]];
            }
            crete = crete.max(plus_fort(somme));
        })?;
        etape.avancer((place + nombre) as f64 / total as f64);
        Ok(())
    };
    let mut lues = voix.map_or(Ok(0), |voix| voix.lire(total, etape.suivi.arret, &mut |place, trames| entendre(place, trames.len() as u64, trames))).map_err(|e| e.dire(illisible))?;
    // Une voix plus courte que l'image : la musique continue seule.
    while lues < total {
        etape.suivi.continuer()?;
        let bloc = (total - lues).min(F as u64);
        entendre(lues, bloc, &[]).map_err(|e: Echec| e.dire(illisible))?;
        lues += bloc;
    }
    // Sans groupe, on règle le seul son de départ : aucune musique n'est attendue.
    if avec_musique && f64::from(crete_musique) < 10_f64.powf(MUETTE_DB / 20.0) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Aucune musique ne s'entend : tout est muet à cet endroit, ou placé après la fin de la vidéo.")));
    }
    Ok(f64::from(crete))
}
