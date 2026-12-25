//! Où en est chaque vidéo quand on arrive dans l'exemple. Les instants et le point montrent ce qu'on voit vraiment dans ces vidéos.
use super::collection;
use super::contenu::{ARROSAGE, BASILIC, MENTHE, RADIS, SCRIPT, SEMIS, TOMATES, VACANCES};
use crate::atelier::Atelier;
use crate::erreurs::{disque, video_introuvable};
use crate::historique::{inscrire, tout_oublier, Changement, Entree};
use crate::horloge::{maintenant, nouvel_id};
use crate::reconnaitre::compose;
use crate::reperes::repere;
use crate::Regie;
use regie_formats::{Action, ChoixMusique, Compte, CompteType, Consigne, Erreur, Etape, EtatRetour, Exemple, Fiche, Id, Limites, Modele, Piece, Point, Reseau, Role, Taille, Verification, VERSION_FICHE};
use std::collections::BTreeMap;
use std::path::Path;

fn etape(atelier: &Atelier, nom: &str) -> Result<Etape, Erreur> {
    let trouvee = atelier.fiche.listes.iter().find_map(|l| Some((l, l.etapes.iter().find(|e| e.id.as_str() == nom)?)));
    trouvee.map(|(l, e)| Etape::EnCours { liste: l.id.clone(), etape: e.id.clone() }).ok_or_else(video_introuvable)
}

/// Une idée n'a pas de vidéo, et un dossier sans vidéo n'en devient jamais une tout seul.
fn idee(atelier: &mut Atelier, videos: &Path) -> Result<(), Erreur> {
    let source = atelier.fiche.sources.first().ok_or_else(video_introuvable)?.id.clone();
    let script = Piece { chemin: format!("{SEMIS}/{SCRIPT}"), repere: repere(&videos.join(SEMIS).join(SCRIPT)).map_err(disque)?, choisi: false };
    let (le, etape) = (maintenant(), etape(atelier, "idee")?);
    let fiche = Fiche {
        version: VERSION_FICHE, id: nouvel_id(), revision: 0, titre: SEMIS.into(), source, dossier: SEMIS.into(), pieces: BTreeMap::from([(Role::Script, script)]),
        ecartes: Default::default(), etape, retours: Vec::new(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), creee_le: le.clone(), modifiee_le: le,
    };
    inscrire(atelier, Entree::nouvelle("Idée ajoutée", None, Vec::new()), vec![Changement::Fiche(fiche.id.clone(), Some(Box::new(fiche)))]).map(drop)
}

/// Un retour, puis ce qui lui est arrivé.
fn retour(regie: &Regie, video: &Id, instant_s: f64, texte: &str, point: Option<Point>, suite: Option<(EtatRetour, Option<&str>)>) -> Result<(), Erreur> {
    regie.agir(Action::AjouterRetour { video: video.clone(), instant_s, texte: texte.into(), point })?;
    let Some((etat, reponse)) = suite else { return Ok(()) };
    let pose = regie.etat()?.atelier(&regie.lieux.donnees)?.video(video)?.retours.last().map(|r| r.id.clone());
    let pose = pose.ok_or_else(video_introuvable)?;
    regie.agir(Action::ModifierRetour { video: video.clone(), retour: pose, texte: None, etat: Some(etat), reponse: reponse.map(Into::into) }).map(drop)
}

fn par_dossier<'a>(fiches: impl Iterator<Item = &'a Fiche>) -> BTreeMap<String, Id> {
    fiches.map(|f| (compose(&f.dossier).into_owned(), f.id.clone())).collect()
}

/// Un compte inventé, à la taille de ces vidéos.
fn compte() -> Compte {
    let limites = |reseau: Reseau| (reseau, Limites { taille: Some(Taille { largeur: 540, hauteur: 960 }), ..reseau.limites(Modele::VideoCourte) });
    let modele = CompteType::de(Modele::VideoCourte);
    Compte { id: nouvel_id(), nom: "Potager au balcon".into(), reseaux: [Reseau::Tiktok, Reseau::Instagram].map(limites).into(), autre: String::new(), son: modele.son, fige_s: modele.fige_s }
}

pub(super) fn remplir(regie: &Regie, videos: &Path) -> Result<(), Erreur> {
    let donnees = &regie.lieux.donnees;
    let (par_dossier, etapes) = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(donnees)?;
        idee(atelier, videos)?;
        collection::remplir(atelier)?;
        (par_dossier(atelier.fiches.par_id.values()), [etape(atelier, "finition")?, etape(atelier, "tournage-montage")?, etape(atelier, "prete")?])
    };
    let id = |dossier: &str| par_dossier.get(dossier).cloned().ok_or_else(video_introuvable);
    let (tomates, arrosage) = (id(TOMATES)?, id(ARROSAGE)?);
    let [finition, tournage, prete] = etapes;
    for (videos, etape) in [(vec![tomates.clone(), arrosage.clone(), id(MENTHE)?], finition), (vec![id(VACANCES)?], tournage), (vec![id(RADIS)?], prete), (vec![id(BASILIC)?], Etape::Publiee)] {
        regie.agir(Action::Classer { videos, etape })?;
    }
    regie.agir(Action::Renommer { video: id(VACANCES)?, titre: "Partir une semaine sans arroser".into() })?;

    // Leur mélodie est déjà dedans. « Arroser au bon moment » reste à décider : on y voit que la musique se réclame.
    for video in [tomates.clone(), id(MENTHE)?, id(RADIS)?, id(BASILIC)?] {
        regie.agir(Action::ChoisirMusique { video, choix: ChoixMusique::DejaDedans, deja: Default::default() })?;
    }

    retour(regie, &tomates, 0.6, "Le titre arrive trop tard. Montre-le dès la première image.", None, Some((EtatRetour::Fait, None)))?;
    retour(regie, &tomates, 5.8, "Cette grappe rougit après les autres. Décale-la un peu plus tôt.", Some(Point { x: 0.6, y: 0.36 }), None)?;
    retour(regie, &arrosage, 1.6, "Le doigt cache la terre. On voit bien qu'il s'enfonce ?", None, Some((EtatRetour::Clos, Some("Oui, l'ongle disparaît dans le pot. Je garde."))))?;
    retour(regie, &arrosage, 6.6, "La fin est un peu vide. Rapproche la caméra de la plante.", None, None)?;

    regie.agir(Action::ChangerComptes { comptes: vec![compte()] })?;
    let consigne = Consigne { phrase: "Le titre arrive après la première image.".into(), exemple: Some(Exemple { video: tomates, instant_s: 0.6 }), verification: Verification::ARegarder {}, compte: None, au_repos: false };
    regie.agir(Action::EcrireLecon { lecon: None, consigne })?;

    // La première annulation de l'utilisateur ne doit pas défaire l'exemple lui-même.
    let mut etat = regie.etat()?;
    tout_oublier(&etat.atelier(donnees)?.racine)
}

#[cfg(test)]
mod essais {
    use super::*;
    use unicode_normalization::UnicodeNormalization;

    /// Une clé USB ou un ancien disque de Mac rend « à » en deux signes : la vidéo se retrouve quand même.
    #[test]
    fn un_disque_qui_decompose_les_accents_rend_les_memes_videos() {
        let fiche = |dossier: &str| Fiche {
            version: VERSION_FICHE, id: nouvel_id(), revision: 1, titre: dossier.into(), source: nouvel_id(), dossier: dossier.nfd().collect(), pieces: Default::default(),
            ecartes: Default::default(), etape: Etape::ATrier, retours: Vec::new(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), creee_le: maintenant(), modifiee_le: maintenant(),
        };
        let dossiers = [TOMATES, BASILIC, RADIS, ARROSAGE, MENTHE, VACANCES, SEMIS];
        let fiches = dossiers.map(fiche);
        assert!(fiches.iter().any(|f| !dossiers.contains(&f.dossier.as_str())), "aucun accent à essayer");
        let trouves = par_dossier(fiches.iter());
        assert!(dossiers.iter().all(|d| trouves.contains_key(*d)), "{trouves:?}");
    }
}
