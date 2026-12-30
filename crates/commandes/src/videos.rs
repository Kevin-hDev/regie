//! Classer, renommer, désigner un fichier, retirer : ce qui touche aux fiches et aux listes.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::{change_ailleurs, disque, fichier_introuvable, refus};
use crate::etapes::place;
use crate::etat::{Etat, Sources};
use crate::historique::{inscrire, Changement, Entree};
use crate::reperes::{inconnu, repere};
use crate::sources::{a_regarder, dans_le_nuage};
use crate::Regie;
use regie_formats::bornes::IGNORES_MAX;
use regie_formats::{CodeErreur, Decoupe, Erreur, Etape, Evenement, Fait, Fiche, FicheAtelier, Id, ListeEtapes, Piece, Role, Source};
use std::collections::BTreeSet;

pub(crate) fn fait(atelier: &mut Atelier, quoi: String, video: Option<Id>, changements: Vec<Changement>) -> Result<Fait, Erreur> {
    if changements.is_empty() {
        return Ok(Fait { action: None });
    }
    Ok(Fait { action: inscrire(atelier, Entree::nouvelle(quoi, video, Vec::new()), changements)? })
}

/// Une action annulable sur une vidéo ; rien ne s'écrit si `changement` n'a rien changé.
pub(crate) fn changer(atelier: &mut Atelier, video: &Id, quoi: &str, changement: impl FnOnce(&mut Fiche) -> Result<(), Erreur>) -> Result<Fait, Erreur> {
    let avant = atelier.video(video)?;
    let mut fiche = avant.clone();
    changement(&mut fiche)?;
    let changements = if fiche == *avant { Vec::new() } else { vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))] };
    fait(atelier, quoi.into(), Some(video.clone()), changements)
}

pub(crate) fn classer(atelier: &mut Atelier, videos: Vec<Id>, etape: Etape) -> Result<Fait, Erreur> {
    if matches!(etape, Etape::EnCours { .. }) && place(&etape, &atelier.fiche.listes).is_none() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette étape n'existe pas. Choisis-en une dans la liste.")));
    }
    let mut changements = Vec::new();
    for id in videos.into_iter().collect::<BTreeSet<_>>() {
        let fiche = atelier.video(&id)?;
        if fiche.etape != etape {
            let voulue = Fiche { etape: etape.clone(), ..fiche.clone() };
            changements.push(Changement::Fiche(id, Some(Box::new(voulue))));
        }
    }
    let nombre = changements.len();
    let seule = match changements.as_slice() {
        [Changement::Fiche(id, _)] => Some(id.clone()),
        _ => None,
    };
    let quoi = if nombre == 1 { dit!("Étape changée").into() } else { dit!("Étape changée pour {nombre} vidéos") };
    fait(atelier, quoi, seule, changements)
}

pub(crate) fn renommer(atelier: &mut Atelier, video: Id, titre: String) -> Result<Fait, Erreur> {
    changer(atelier, &video, dit!("Titre changé"), |fiche| {
        fiche.titre = titre;
        Ok(())
    })
}

/// Une vidéo faite d'un sous-dossier entier, et non d'un seul fichier.
pub(crate) fn est_un_dossier(fiche: &Fiche, source: &Source) -> bool {
    source.decoupe == Decoupe::Dossier && !fiche.dossier.is_empty()
}

pub(crate) fn designer(atelier: &mut Atelier, sources: &Sources, video: Id, role: Role, chemin: Option<String>) -> Result<Fait, Erreur> {
    let mut fiche = atelier.video(&video)?.clone();
    let avant = fiche.clone();
    match chemin {
        Some(chemin) => {
            let fichier = sources.fichier(&fiche, &chemin)?;
            if !fichier.is_file() {
                return Err(fichier_introuvable());
            }
            let infos = fichier.metadata().map_err(disque)?;
            // L'ouvrir lancerait son téléchargement : la relecture prendra son repère quand il sera là.
            let repere = if dans_le_nuage(&infos) { inconnu(infos.len()) } else { repere(&fichier).map_err(disque)? };
            fiche.pieces.insert(role, Piece { chemin, repere, choisi: true });
            fiche.ecartes.remove(&role);
        }
        None => {
            fiche.pieces.remove(&role);
            fiche.ecartes.insert(role);
        }
    }
    let mut voulu = atelier.fiche.clone();
    let mut changements = Vec::new();
    // En vrac, une vidéo est son fichier à regarder : elle est rangée où il est, et celui qu'elle quitte ne doit pas
    // revenir comme une vidéo de plus.
    let en_vrac = voulu.sources.iter_mut().find(|s| s.id == fiche.source && s.decoupe == Decoupe::Fichier);
    if let Some(source) = en_vrac.filter(|_| role == Role::Regarder) {
        if let Some(piece) = fiche.pieces.get(&role) {
            fiche.dossier = piece.chemin.rsplit_once('/').map_or("", |(dossier, _)| dossier).into();
        }
        if let Some(quitte) = avant.pieces.get(&role).filter(|p| fiche.pieces.values().all(|q| q.chemin != p.chemin)) {
            source.ignores.push(quitte.chemin.clone());
            borner_ignores(source);
            changements.push(Changement::Atelier(Box::new(voulu)));
        }
    }
    if fiche == avant {
        return Ok(Fait { action: None });
    }
    changements.push(Changement::Fiche(video.clone(), Some(Box::new(fiche))));
    fait(atelier, dit!("Fichier désigné").into(), Some(video), changements)
}

/// L'utilisateur ne choisit plus ce qui se regarde : Régie relève le dossier maintenant, et le suivra aux relectures.
/// Ce relevé peut être long : il se fait sans tenir l'état, et ne sert que si la vidéo est restée la même pendant ce temps.
pub(crate) fn rendre_le_choix(regie: &Regie, video: Id) -> Result<Fait, Erreur> {
    let regarder = |etat: &mut Etat| -> Result<_, Erreur> {
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let fiche = atelier.video(&video)?.clone();
        let entier = atelier.fiche.sources.iter().any(|s| s.id == fiche.source && est_un_dossier(&fiche, s));
        let racine = if entier { Some(sources.racine(&fiche.source)?) } else { None };
        let montes = crate::montages::dans(&atelier.montages, &fiche.source);
        Ok((fiche, racine, montes, atelier.racine.clone()))
    };
    let vue = regarder(&mut *regie.etat()?)?;
    let reconnue = vue.1.as_ref().map(|racine| a_regarder(&vue.3, racine, &vue.0, &vue.2)).transpose()?;
    let mut etat = regie.etat()?;
    if regarder(&mut etat)? != vue {
        return Err(change_ailleurs());
    }
    let sources = etat.sources();
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let fait = match reconnue {
        // Un seul fichier, en vrac : rien d'autre à regarder.
        None => designer(atelier, &sources, video, Role::Regarder, None)?,
        Some(piece) => {
            let mut fiche = vue.0.clone();
            fiche.pieces.remove(&Role::Regarder);
            fiche.ecartes.remove(&Role::Regarder);
            fiche.pieces.extend(piece.map(|piece| (Role::Regarder, piece)));
            let changements = if fiche == vue.0 { Vec::new() } else { vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))] };
            fait(atelier, dit!("Fichier désigné").into(), Some(video), changements)?
        }
    };
    // Une pièce que Régie choisit elle-même ne laisse rien à annuler, mais la vidéo n'est plus la même.
    if atelier.fiches.par_id.get(&vue.0.id) != Some(&vue.0) {
        etat.annonces.push(Evenement::Videos { videos: None });
    }
    Ok(fait)
}

/// Ce qui ramènerait la vidéo à la prochaine relecture de sa source.
fn a_ignorer(fiche: &Fiche, source: &Source) -> Vec<String> {
    if est_un_dossier(fiche, source) {
        return vec![fiche.dossier.clone()];
    }
    let siens = [Role::Regarder, Role::Finale].iter().filter_map(|role| fiche.pieces.get(role)).map(|piece| &piece.chemin);
    // Ce que Régie a fabriqué reste sur le disque sans sa fiche.
    let chemins: BTreeSet<&String> = siens.chain(fiche.fabriques.values().map(|f| &f.chemin)).collect();
    chemins.into_iter().cloned().collect()
}

fn borner_ignores(source: &mut Source) {
    let trop = source.ignores.len().saturating_sub(IGNORES_MAX);
    source.ignores.drain(..trop);
}

pub(crate) fn retirer(atelier: &mut Atelier, videos: Vec<Id>) -> Result<Fait, Erreur> {
    let videos = videos.into_iter().collect::<BTreeSet<_>>();
    let mut voulu = atelier.fiche.clone();
    let mut changements = Vec::new();
    for id in &videos {
        let fiche = atelier.video(id)?;
        if let Some(source) = voulu.sources.iter_mut().find(|s| s.id == fiche.source) {
            source.ignores.extend(a_ignorer(fiche, source));
        }
        changements.push(Changement::Fiche(id.clone(), None));
    }
    voulu.sources.iter_mut().for_each(borner_ignores);
    if voulu != atelier.fiche {
        changements.push(Changement::Atelier(Box::new(voulu)));
    }
    let quoi = if videos.len() == 1 { dit!("Vidéo retirée").into() } else { dit!("{} vidéos retirées", videos.len()) };
    let seule = videos.iter().next().filter(|_| videos.len() == 1).cloned();
    fait(atelier, quoi, seule, changements)
}

pub(crate) fn changer_listes(atelier: &mut Atelier, listes: Vec<ListeEtapes>) -> Result<Fait, Erreur> {
    let orphelines = atelier.fiches.par_id.values().filter(|f| matches!(f.etape, Etape::EnCours { .. }) && place(&f.etape, &listes).is_none()).count();
    if orphelines > 0 {
        let message = if orphelines == 1 {
            dit!("Impossible : 1 vidéo est encore à une étape que tu retires. Classe-la à une autre étape, puis recommence.").into()
        } else {
            dit!("Impossible : {orphelines} vidéos sont encore à une étape que tu retires. Classe-les à une autre étape, puis recommence.")
        };
        return Err(refus(CodeErreur::DemandeInvalide, &message));
    }
    if atelier.fiche.listes == listes {
        return Ok(Fait { action: None });
    }
    let voulu = FicheAtelier { listes, ..atelier.fiche.clone() };
    fait(atelier, dit!("Étapes modifiées").into(), None, vec![Changement::Atelier(Box::new(voulu))])
}

/// La source et ses fiches ; aucun fichier de l'utilisateur. Son emplacement reste noté, pour l'annulation.
pub(crate) fn retirer_source(atelier: &mut Atelier, source: Id) -> Result<Fait, Erreur> {
    let mut voulu = atelier.fiche.clone();
    voulu.sources.retain(|s| s.id != source);
    if voulu.sources.len() == atelier.fiche.sources.len() {
        return Err(refus(CodeErreur::Introuvable, dit!("Ce dossier de vidéos n'est plus dans la liste.")));
    }
    let quoi = if atelier.fiche.sources.iter().any(|s| s.id == source && s.de_sons()) { dit!("Dossier de sons retiré") } else { dit!("Dossier de vidéos retiré") };
    let mut changements = vec![Changement::Atelier(Box::new(voulu))];
    changements.extend(atelier.fiches.par_id.values().filter(|f| f.source == source).map(|f| Changement::Fiche(f.id.clone(), None)));
    fait(atelier, quoi.into(), None, changements)
}
