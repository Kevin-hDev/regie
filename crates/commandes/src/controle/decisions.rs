//! Ce que l'utilisateur décide d'un point. Une décision porte sur ce qui a été trouvé : elle ne se tient plus dès que cela change.
use regie_langues::dit;
use super::faits::Faits;
use super::image_et_son::le_meme;
use super::ouvrir::{regarder, Releve};
use super::{points, viser};
use crate::erreurs::{change_ailleurs, refus};
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::maintenant;
use crate::lecons::noter_revenues;
use crate::Regie;
use regie_formats::bornes::{DECISIONS_MAX, FIGES_MAX};
use regie_formats::{CodeErreur, Decision, Erreur, Evenement, Fait, Fiche, FicheAtelier, Id, Passage, Sujet, Verdict};

fn changer(regie: &Regie, video: Id, quoi: String, changement: impl FnOnce(&mut Fiche, &FicheAtelier)) -> Result<Fait, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let mut fiche = atelier.video(&video)?.clone();
    changement(&mut fiche, &atelier.fiche);
    if fiche == *atelier.video(&video)? {
        return Ok(Fait { action: None });
    }
    let action = inscrire(atelier, Entree::nouvelle(quoi, Some(video.clone()), Vec::new()), vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])?;
    etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
    Ok(Fait { action })
}

fn nom(sujet: &Sujet) -> &'static str {
    match sujet {
        Sujet::Compte => dit!("compte"),
        Sujet::Fichier => dit!("fichier"),
        Sujet::Format => dit!("format"),
        Sujet::Duree => dit!("durée"),
        Sujet::Volume => dit!("volume"),
        Sujet::Figes => dit!("passages figés"),
        Sujet::Couverture => dit!("couverture"),
        Sujet::Legende => dit!("légende"),
        Sujet::Musique => dit!("musique"),
        Sujet::Credits => dit!("crédits"),
        Sujet::Zones => dit!("zones couvertes par les boutons"),
        Sujet::Retours => dit!("retours"),
        Sujet::Lecon { .. } => dit!("erreur à ne plus refaire"),
    }
}

/// `None` : le point est déjà bon, il n'y a rien à écarter. `vu` : ce sur quoi il portait quand la personne l'a regardé.
fn decider(regie: &Regie, releve: &Releve, sujet: &Sujet, verdict: Verdict, vu: Option<String>, raison: Option<String>) -> Result<Option<Decision>, Erreur> {
    let faits = Faits::lire(releve.examen(), regarder(regie, releve.examen(), false));
    let point = points(&faits, &viser(&faits.regles.comptes, &faits.fiche.controle)).into_iter().find(|p| p.sujet == *sujet);
    let point = point.ok_or_else(change_ailleurs)?;
    if point.trouves.is_empty() {
        return Ok(None);
    }
    let pour = point.empreinte(&faits).ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Ce point n'est pas encore mesuré. Lance la mesure de la vidéo, puis recommence.")))?;
    if vu.as_ref() != Some(&pour) {
        return Err(change_ailleurs());
    }
    Ok(Some(Decision { sujet: sujet.clone(), verdict, pour, raison: raison.filter(|r| !r.trim().is_empty()), le: maintenant() }))
}

pub(crate) fn juger(regie: &Regie, video: Id, sujet: Sujet, verdict: Option<Verdict>, vu: Option<String>, raison: Option<String>) -> Result<Fait, Erreur> {
    let releve = Releve::en_cours(regie, &video)?;
    let decidee = match verdict {
        None => None,
        Some(verdict) => match decider(regie, &releve, &sujet, verdict, vu, raison)? {
            None => return Ok(Fait { action: None }),
            decidee => decidee,
        },
    };
    let suite = match verdict {
        None => dit!("à revoir"),
        Some(Verdict::Bon) => dit!("vérifié"),
        Some(Verdict::Present) => dit!("défaut noté"),
        Some(Verdict::Ecarte) => dit!("écarté"),
    };
    changer(regie, video, dit!("Contrôle, {} : {suite}", nom(&sujet)), |fiche, atelier| {
        if let (Some(Verdict::Present), Sujet::Lecon { lecon }) = (verdict, &sujet) {
            noter_revenues(fiche, &atelier.lecons, [lecon.clone()]);
        }
        let decisions = &mut fiche.controle.decisions;
        // Reprise, ou démentie sur le même fichier : un clic de trop. Démentie sur une autre version, l'erreur a été corrigée, et elle reste comptée.
        let dementie = |d: &Decision| decidee.as_ref().is_none_or(|n| n.verdict == Verdict::Bon && n.pour == d.pour);
        if let Sujet::Lecon { lecon } = &sujet {
            if decisions.iter().any(|d| d.sujet == sujet && d.verdict == Verdict::Present && dementie(d)) {
                fiche.lecons_vues.remove(lecon);
            }
        }
        // La même décision, sur la même chose : seule son heure changerait.
        let deja = |d: &Decision| decidee.as_ref().is_some_and(|n| (&d.sujet, d.verdict, &d.pour, &d.raison) == (&n.sujet, n.verdict, &n.pour, &n.raison));
        if decisions.iter().any(deja) {
            return;
        }
        decisions.retain(|d| d.sujet != sujet);
        decisions.extend(decidee);
        if decisions.len() > DECISIONS_MAX {
            decisions.retain(|d| if let Sujet::Lecon { lecon } = &d.sujet { atelier.lecons.iter().any(|l| l.id == *lecon) } else { true });
        }
    })
}

/// Un passage figé exprès : il ne compte plus parmi les défauts.
pub(crate) fn vouloir(regie: &Regie, video: Id, passage: Passage, voulu: bool) -> Result<Fait, Erreur> {
    let releve = Releve::en_cours(regie, &video)?;
    let figes = regarder(regie, releve.examen(), false).faite.map(|a| a.figes.clone()).unwrap_or_default();
    let mesure = figes.iter().find(|p| le_meme(p, &passage)).copied();
    let deja = releve.examen().fiche.controle.voulus.iter().any(|v| le_meme(v, &passage));
    if mesure.is_none() && !deja {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce passage figé n'est pas dans la vidéo telle qu'elle a été mesurée. Rouvre-la, puis recommence.")));
    }
    let quoi = if voulu { dit!("Passage figé gardé exprès") } else { dit!("Passage figé à revoir") };
    changer(regie, video, quoi.into(), |fiche, _| {
        let voulus = &mut fiche.controle.voulus;
        if !voulu {
            voulus.retain(|v| !le_meme(v, &passage));
        } else if let Some(mesure) = mesure.filter(|_| !deja) {
            // Les passages des versions d'avant ne servent plus qu'à prendre de la place.
            if voulus.len() >= FIGES_MAX {
                voulus.retain(|v| figes.iter().any(|p| le_meme(p, v)));
            }
            voulus.push(mesure);
        }
    })
}
