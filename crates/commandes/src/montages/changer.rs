//! Ce qu'un geste change au montage, et ce qui le suit. La même règle que `ecrans/montage/appliquer.ts` : la page montre le résultat
//! sans attendre le moteur, et les deux lisent les mêmes vecteurs, posés à côté de ce fichier.
use super::temps::{caler_le_son, calee, decaler_les_sons, dedans, place, plus_court, Decalage};
use super::volume::recouper;
use crate::erreurs::refus;
use regie_formats::{ChangementMontage, CodeErreur, Erreur, FormatMontage, Genre, Id, MediaMontage, Montage, OrigineMedia, Partie, PisteMontage, Plan, Rayon};
use regie_langues::dit;
use std::collections::{BTreeSet, HashSet};

/// Dans l'ordre, tous ou aucun. `aimant` : les sons suivent leur image.
pub(crate) fn appliquer(montage: &Montage, aimant: bool, changements: &[ChangementMontage]) -> Result<Montage, Erreur> {
    let mut apres = montage.clone();
    changements.iter().try_for_each(|changement| changer(&mut apres, aimant, changement))?;
    ranger(&mut apres);
    apres.verifier()?;
    Ok(apres)
}

fn plus_la() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Ce plan, ce son ou ce fichier n'est plus dans le montage. Relis-le, puis recommence."))
}

fn changer(montage: &mut Montage, aimant: bool, changement: &ChangementMontage) -> Result<(), Erreur> {
    match changement {
        ChangementMontage::PoserPlan { plan, rang } => poser_plan(montage, aimant, plan, rang.map(|r| r as usize)),
        ChangementMontage::RetirerPlan { id } => {
            let rang = rang_de(montage, id)?;
            let de = place(montage, rang);
            let longueur = montage.format.image_de(montage.plans.remove(rang).duree_s);
            suivre(montage, aimant, Decalage::Retire { de, longueur });
            Ok(())
        }
        ChangementMontage::CouperPlan { id, a_s, neuf } => couper(montage, id, *a_s, neuf),
        ChangementMontage::PoserPiste { id, sorte, coupee } => {
            match montage.pistes.iter_mut().find(|p| p.id == *id) {
                Some(piste) => (piste.sorte, piste.coupee) = (*sorte, *coupee),
                None => montage.pistes.push(PisteMontage { id: id.clone(), sorte: *sorte, coupee: *coupee, parties: Vec::new() }),
            }
            Ok(())
        }
        ChangementMontage::PoserSon { piste, son } => poser_son(montage, piste, son),
        ChangementMontage::RetirerSon { id } => {
            let avant = montage.sons().count();
            montage.pistes.iter_mut().for_each(|p| p.parties.retain(|s| s.id != *id));
            if montage.sons().count() < avant { Ok(()) } else { Err(plus_la()) }
        }
        ChangementMontage::RetirerMedia { id } => {
            montage.media(id).ok_or_else(plus_la)?;
            if servis(montage).contains(id) {
                return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier sert encore dans le montage. Retire d'abord le plan ou le son.")));
            }
            montage.medias.retain(|m| m.id != *id);
            Ok(())
        }
        ChangementMontage::Format { format } => {
            changer_le_format(montage, *format);
            Ok(())
        }
        ChangementMontage::PlansMuets { muets } => {
            montage.plans_muets = *muets;
            Ok(())
        }
        // Jetable : disparaît quand ces changements auront leur règle ici et dans `appliquer.ts`.
        ChangementMontage::PoserDessus { .. }
        | ChangementMontage::RetirerDessus { .. }
        | ChangementMontage::StyleSousTitres { .. }
        | ChangementMontage::PoserPhrases { .. }
        | ChangementMontage::PoserPhrase { .. }
        | ChangementMontage::RetirerPhrase { .. } => Err(refus(CodeErreur::DemandeInvalide, "Pas encore possible.")),
    }
}

fn rang_de(montage: &Montage, id: &Id) -> Result<usize, Erreur> {
    montage.plans.iter().position(|p| p.id == *id).ok_or_else(plus_la)
}

fn suivre(montage: &mut Montage, aimant: bool, d: Decalage) {
    if aimant {
        decaler_les_sons(montage, &HashSet::new(), d);
    }
}

/// Le plus long qu'un plan puisse durer, en images. Il s'arrête sur une image : sa fin tombe au plus une image après celle du fichier.
fn au_plus(format: FormatMontage, media: &MediaMontage, debut_s: f64) -> i64 {
    if media.genre == Genre::Image { i64::MAX } else { ((media.mesures.duree_s - debut_s + 1e-9) * f64::from(format.images_par_s)).floor() as i64 + 1 }
}

fn poser_plan(montage: &mut Montage, aimant: bool, voulu: &Plan, rang: Option<usize>) -> Result<(), Erreur> {
    let format = montage.format;
    let plan = Plan { duree_s: calee(format, voulu.duree_s), ..voulu.clone() };
    let media = montage.media(&plan.media).ok_or_else(plus_la)?;
    if format.image_de(plan.duree_s) > au_plus(format, media, plan.debut_s) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce plan va plus loin que la fin de son fichier.")));
    }
    let Ok(ici) = rang_de(montage, &plan.id) else {
        let rang = rang.unwrap_or(usize::MAX).min(montage.plans.len());
        let (a, longueur) = (place(montage, rang), format.image_de(plan.duree_s));
        montage.plans.insert(rang, plan);
        suivre(montage, aimant, Decalage::Ajoute { a, longueur });
        return Ok(());
    };
    remplacer(montage, aimant, ici, plan);
    let la = rang.unwrap_or(ici).min(montage.plans.len() - 1);
    if la != ici {
        deplacer(montage, aimant, ici, la);
    }
    Ok(())
}

/// Un plan raccourci par le début enlève ce début : ce qui se passait ensuite dans l'image garde ses sons en face.
fn remplacer(montage: &mut Montage, aimant: bool, rang: usize, plan: Plan) {
    let (format, ici) = (montage.format, place(montage, rang));
    let avant = std::mem::replace(&mut montage.plans[rang], plan);
    let apres = &montage.plans[rang];
    let (fin_d_avant, fin_d_apres) = (avant.debut_s + avant.duree_s, apres.debut_s + apres.duree_s);
    let longueur = format.image_de(avant.duree_s);
    let total = format.image_de(apres.duree_s) - longueur;
    let meme_passage = avant.media == apres.media && apres.debut_s < fin_d_avant && avant.debut_s < fin_d_apres;
    let fin = if meme_passage { format.image_de(fin_d_apres - fin_d_avant) } else { total };
    let debut = total - fin;
    let bout = ici + longueur + debut;
    for (instant, images) in [(ici, debut), (bout.min(bout + fin), fin)] {
        if images != 0 {
            suivre(montage, aimant, if images > 0 { Decalage::Ajoute { a: instant, longueur: images } } else { Decalage::Retire { de: instant, longueur: -images } });
        }
    }
}

fn deplacer(montage: &mut Montage, aimant: bool, de: usize, vers: usize) {
    let (format, depart) = (montage.format, place(montage, de));
    let longueur = format.image_de(montage.plans[de].duree_s);
    let avec_lui = if aimant { dedans(montage, depart, depart + longueur) } else { HashSet::new() };
    let plan = montage.plans.remove(de);
    let arrivee = place(montage, vers);
    montage.plans.insert(vers, plan);
    if !aimant {
        return;
    }
    decaler_les_sons(montage, &avec_lui, Decalage::Retire { de: depart, longueur });
    decaler_les_sons(montage, &avec_lui, Decalage::Ajoute { a: arrivee, longueur });
    for son in montage.pistes.iter_mut().flat_map(|p| &mut p.parties).filter(|s| avec_lui.contains(&s.id)) {
        son.debut_s = format.instant_de(format.image_de(son.debut_s) - depart + arrivee);
    }
}

fn couper(montage: &mut Montage, id: &Id, a_s: f64, neuf: &Id) -> Result<(), Erreur> {
    let (format, rang) = (montage.format, rang_de(montage, id)?);
    let passe = format.image_de(a_s) - place(montage, rang);
    let plan = montage.plans[rang].clone();
    let longueur = format.image_de(plan.duree_s);
    if passe < plus_court(format) || longueur - passe < plus_court(format) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Un plan ne se coupe pas si près de son bord.")));
    }
    let passe_s = format.instant_de(passe);
    let droite = Plan {
        id: neuf.clone(),
        debut_s: plan.debut_s + passe_s,
        duree_s: format.instant_de(longueur - passe),
        volume: recouper(&plan.volume, passe_s, f64::INFINITY),
        fondu_debut_s: 0.0,
        ..plan.clone()
    };
    let volume = recouper(&plan.volume, 0.0, passe_s);
    montage.plans[rang] = Plan { duree_s: passe_s, volume, fondu_fin_s: 0.0, ..plan };
    montage.plans.insert(rang + 1, droite);
    Ok(())
}

fn poser_son(montage: &mut Montage, piste: &Id, voulu: &Partie) -> Result<(), Erreur> {
    let mut son = voulu.clone();
    caler_le_son(montage.format, &mut son);
    montage.media(&son.morceau).ok_or_else(plus_la)?;
    montage.pistes.iter_mut().for_each(|p| p.parties.retain(|s| s.id != son.id));
    montage.pistes.iter_mut().find(|p| p.id == *piste).ok_or_else(plus_la)?.parties.push(son);
    Ok(())
}

/// Chaque plan finit à l'image la plus proche de son ancienne fin : arrondir les durées une à une décalerait peu à peu l'image du son.
fn changer_le_format(montage: &mut Montage, format: FormatMontage) {
    let ancien = std::mem::replace(&mut montage.format, format);
    let (mut fin_avant, mut place) = (0, 0);
    for plan in &mut montage.plans {
        fin_avant += ancien.image_de(plan.duree_s);
        let media = montage.medias.iter().find(|m| m.id == plan.media);
        let au_plus = media.map_or(i64::MAX, |m| au_plus(format, m, plan.debut_s));
        let images = (format.image_de(ancien.instant_de(fin_avant)) - place).min(au_plus).max(plus_court(format));
        plan.duree_s = format.instant_de(images);
        place += images;
    }
    montage.pistes.iter_mut().flat_map(|p| &mut p.parties).for_each(|son| caler_le_son(format, son));
}

pub(super) fn servis(montage: &Montage) -> BTreeSet<Id> {
    montage.plans.iter().map(|p| &p.media).chain(montage.sons().map(|s| &s.morceau)).cloned().collect()
}

/// Une piste vide s'en va, un son de la bibliothèque aussi quand plus rien ne s'en sert. Un fichier que l'utilisateur a apporté reste.
pub(super) fn ranger(montage: &mut Montage) {
    montage.pistes.retain(|p| !p.parties.is_empty());
    montage.pistes.iter_mut().for_each(|p| p.parties.sort_by(|a, b| a.debut_s.total_cmp(&b.debut_s)));
    montage.pistes.sort_by_key(|p| match p.sorte {
        Rayon::Voix => 0,
        Rayon::Musique => 1,
        Rayon::Bruitage | Rayon::Image => 2,
    });
    let servis = servis(montage);
    montage.medias.retain(|m| !matches!(m.origine, OrigineMedia::Bibliotheque {}) || servis.contains(&m.id));
}
