//! `montages/<vidéo>.json` : ce qu'on en lit, et ce qu'on a le droit d'y mettre. Il s'écrit par `historique`, comme
//! une fiche ; seul un montage repris d'une sauvegarde passe à côté, parce qu'il n'y a rien à annuler.
use super::changer::ranger;
use crate::chemins::lire_morceau;
use crate::erreurs::{disque, refus, trop_recent};
use crate::reperes::empreinte;
use regie_formats::bornes::MONTAGE_OCTETS;
use regie_formats::{CadragePlan, CodeErreur, Couleurs, Erreur, FormatMontage, Id, MediaMontage, Montage, PisteMontage, Plan, SousTitres, Volume, VERSION_MONTAGE};
use regie_langues::dit;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub(super) const DOSSIER: &str = "montages";

pub(crate) fn chemin(video: &Id) -> String {
    format!("{DOSSIER}/{video}.json")
}

pub(super) enum Lecture {
    Aucun,
    Lu(Box<Montage>),
    Illisible,
    /// Écrit par une Régie plus récente, sous une forme que celle-ci ne connaît pas.
    TropRecent,
}

#[derive(Deserialize)]
struct Numero {
    version: u32,
}

/// `racine` : l'atelier, ou une de ses sauvegardes.
pub(super) fn ouvrir(racine: &Path, video: &Id) -> Result<Lecture, Erreur> {
    let octets = match lire_morceau(racine, &chemin(video), MONTAGE_OCTETS) {
        // Trop gros : ce n'est pas Régie qui l'a écrit ainsi.
        Err(erreur) if erreur.code == CodeErreur::FichierIllisible => return Ok(Lecture::Illisible),
        lus => lus?,
    };
    let Some(octets) = octets else { return Ok(Lecture::Aucun) };
    if let Some(mut montage) = serde_json::from_slice::<Montage>(&octets).ok().filter(|m| m.video == *video && m.verifier().is_ok()) {
        // Le fichier a pu être retouché à la main.
        ranger(&mut montage);
        return Ok(Lecture::Lu(Box::new(montage)));
    }
    let recent = serde_json::from_slice::<Numero>(&octets).is_ok_and(|n| n.version > VERSION_MONTAGE);
    Ok(if recent { Lecture::TropRecent } else { Lecture::Illisible })
}

/// `None` : la vidéo n'a pas de montage. Illisible, il se dit : l'écraser perdrait un travail qu'une sauvegarde peut rendre.
pub(crate) fn lire(racine: &Path, video: &Id) -> Result<Option<Montage>, Erreur> {
    match ouvrir(racine, video)? {
        Lecture::Aucun => Ok(None),
        Lecture::Lu(montage) => Ok(Some(*montage)),
        Lecture::Illisible => Err(refus(CodeErreur::FichierIllisible, dit!("Ce montage ne se lit pas."))),
        Lecture::TropRecent => Err(trop_recent()),
    }
}

/// Pour le changer : celui d'une version plus récente ne se touche pas.
pub(crate) fn modifiables(racine: &Path, video: &Id) -> Result<Option<Montage>, Erreur> {
    let montage = lire(racine, video)?;
    if montage.as_ref().is_some_and(|m| m.version > VERSION_MONTAGE) { Err(trop_recent()) } else { Ok(montage) }
}

/// Sur une ligne : mis en page, le fichier pèserait trois fois plus. Refusé d'avance si Régie ne pouvait plus le relire.
pub(crate) fn en_texte(montage: &Montage) -> Result<String, Erreur> {
    montage.verifier()?;
    let texte = serde_json::to_string(montage).map_err(|e| disque(e.into()))?;
    if texte.len() as u64 > MONTAGE_OCTETS {
        return Err(refus(CodeErreur::Plein, dit!("Ce montage est trop chargé pour être gardé. Retire des plans ou des sons, puis recommence.")));
    }
    Ok(texte)
}

/// Sans sa révision ni sa date, qui changent à chaque écriture. Elle est notée dans l'historique et dans la fiche des vidéos exportées :
/// qu'un format gagne un champ ne doit pas la changer pour un montage qui ne s'en sert pas.
pub(crate) fn trace(montage: &Montage) -> Result<String, Erreur> {
    let texte = match au_premier_format(montage) {
        Some(premier) => serde_json::to_vec(&premier),
        None => serde_json::to_vec(&Montage { revision: 0, modifie_le: String::new(), ..montage.clone() }),
    };
    texte.map(|texte| empreinte(&texte)).map_err(|e| disque(e.into()))
}

/// Les champs de la version 1, dans l'ordre où elle les écrivait : un seul déplacé, et l'empreinte change.
#[derive(Serialize)]
struct PremierFormat<'m> {
    version: u32,
    video: &'m Id,
    revision: u64,
    format: &'m FormatMontage,
    plans_muets: bool,
    medias: &'m [MediaMontage],
    plans: Vec<PremierPlan<'m>>,
    pistes: &'m [PisteMontage],
    modifie_le: &'static str,
}

#[derive(Serialize)]
struct PremierPlan<'m> {
    id: &'m Id,
    media: &'m Id,
    debut_s: f64,
    duree_s: f64,
    cadrage: &'m CadragePlan,
    volume: &'m Volume,
    fondu_debut_s: f64,
    fondu_fin_s: f64,
    muet: bool,
    compte_comme_voix: bool,
}

/// `None` s'il porte quelque chose que la version 1 ne savait pas dire. Sans `..` : un champ ajouté demain doit choisir son côté ici.
fn au_premier_format(montage: &Montage) -> Option<PremierFormat<'_>> {
    let Montage { version, video, revision: _, format, plans_muets, medias, plans, pistes, dessus, sous_titres, modifie_le: _ } = montage;
    if *version > VERSION_MONTAGE || !dessus.is_empty() || *sous_titres != SousTitres::default() {
        return None;
    }
    let plans = plans.iter().map(premier_plan).collect::<Option<_>>()?;
    Some(PremierFormat { version: 1, video, revision: 0, format, plans_muets: *plans_muets, medias, plans, pistes, modifie_le: "" })
}

fn premier_plan(plan: &Plan) -> Option<PremierPlan<'_>> {
    let Plan { id, media, debut_s, duree_s, vitesse, garder_hauteur, cadrage, mouvement, couleurs, transition, volume, fondu_debut_s, fondu_fin_s, muet, compte_comme_voix } = plan;
    let neuf = *vitesse != 1.0 || !garder_hauteur || mouvement.is_some() || *couleurs != Couleurs::default() || transition.is_some();
    (!neuf).then_some(PremierPlan { id, media, debut_s: *debut_s, duree_s: *duree_s, cadrage, volume, fondu_debut_s: *fondu_debut_s, fondu_fin_s: *fondu_fin_s, muet: *muet, compte_comme_voix: *compte_comme_voix })
}
