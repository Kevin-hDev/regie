//! Une demande d'IA, de la ligne reçue à la ligne rendue. Tout ce qui arrive est hostile jusqu'à ce que le jeton soit reconnu.
use super::ecoute::Rendu;
use super::{a_faire, ecritures, lectures, lots, montage, prendre};
use crate::auteur::au_nom_de_l_ia;
use crate::erreurs::{detail, refus, remis};
use crate::horloge::{maintenant, nouvel_id};
use crate::guide;
use crate::journal::{nom_de, Journal, Ligne};
use crate::reperes::empreinte;
use crate::montages::export::voir_images;
use crate::Regie;
use regie_formats::bornes::IA_LIGNE_OCTETS;
use regie_formats::{CodeErreur, DemandeIa, Erreur, Evenement, LettreIa, PreuveIa, RetourIa, SalutIa, VERSION_PORTE_IA};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::time::Instant;

const AUTRE_VERSION: &str = "Cette IA est branchée à une autre version de Régie. Relance-la, puis recommence.";
const PAS_COMPRISE: &str = "Régie ne comprend pas cette demande : un champ manque, est de trop, ou n'a pas la bonne forme. Relis la description de l'outil.";

/// À qui appelle : c'est bien Régie. `None` : ce n'est pas un salut.
pub(super) fn prouver(jeton: &str, salut: &[u8]) -> Option<Vec<u8>> {
    let salut: SalutIa = serde_json::from_slice(salut).ok()?;
    en_ligne(&PreuveIa { preuve: regie_formats::preuve(jeton, &salut.hasard) })
}

/// `attendue` : l'empreinte du jeton. Comparer des empreintes ne dit pas, par le temps mis, combien de signes étaient justes.
/// `porte` : le numéro de celle par où elle est entrée.
/// `None` : personne que Régie connaisse, donc pas un mot.
pub(super) fn repondre(regie: &Regie, attendue: &str, porte: u64, ligne: &[u8]) -> Option<Rendu> {
    let lettre: LettreIa<Value> = serde_json::from_slice(ligne).ok()?;
    if empreinte(lettre.jeton.as_bytes()) != attendue {
        return None;
    }
    *prendre(&regie.porte_ia.derniere_le) = Some(maintenant());
    *prendre(&regie.porte_ia.passage) = Some(Instant::now());
    regie.annonces.dire(Evenement::PorteIa);
    if lettre.version == VERSION_PORTE_IA { servir(regie, porte, lettre.demande) } else { rendre(Err(refus(CodeErreur::DemandeInvalide, AUTRE_VERSION))).map(Rendu::Ligne) }
}

fn rendre(resultat: Result<Value, Erreur>) -> Option<Vec<u8>> {
    en_ligne(&resultat.map_or_else(|refus| RetourIa::Refus(refus.message), RetourIa::Donnees))
}

fn en_ligne(donnees: &impl Serialize) -> Option<Vec<u8>> {
    let mut octets = serde_json::to_vec(donnees).ok()?;
    octets.push(b'\n');
    Some(octets)
}

fn servir(regie: &Regie, porte: u64, demande: Value) -> Option<Rendu> {
    let lue = serde_json::from_value::<DemandeIa>(demande).map_err(|_| refus(CodeErreur::DemandeInvalide, PAS_COMPRISE)).and_then(|d| d.verifier().map(|()| d));
    let demande = match lue {
        Ok(demande) => demande,
        Err(refus) => return rendre(Err(refus)).map(Rendu::Ligne),
    };
    let nom = nom_de(&demande);
    let conseil = a_la_place(&demande);
    detail();
    remis();
    let journal = Arc::clone(&regie.journal);
    let conclure = move |resultat: Result<Value, Erreur>| {
        let resultat = resultat.and_then(|donnees| tenir(donnees, conseil));
        noter(&journal, &nom, &resultat);
        rendre(resultat)
    };
    match demande {
        // Une image se fait attendre : la réponse part plus tard, sans tenir la porte.
        DemandeIa::VoirMontage { video, instants } => {
            let _ia = au_nom_de_l_ia(None);
            match voir_images(regie, video, &instants) {
                Ok(attendre) => Some(Rendu::Attente(Box::new(move |patienter| conclure(attendre(patienter))))),
                Err(refus) => conclure(Err(refus)).map(Rendu::Ligne),
            }
        }
        demande => conclure(aiguiller(regie, porte, demande)).map(Rendu::Ligne),
    }
}

fn noter(journal: &Journal, nom: &str, resultat: &Result<Value, Erreur>) {
    let detail = match resultat {
        Ok(_) => remis(),
        Err(e) => Some(format!("{:?} {:?}", e.code, detail())),
    };
    journal.noter(Ligne { op: &nouvel_id(), evenement: if resultat.is_ok() { "ia_servie" } else { "ia_refusee" }, action: Some(nom), detail });
}

/// Chaque demande vers la seule chose qu'elle permet.
fn aiguiller(regie: &Regie, porte: u64, demande: DemandeIa) -> Result<Value, Erreur> {
    let _ia = au_nom_de_l_ia(None);
    let faite = match demande {
        DemandeIa::Guide { sujet } => return Ok(guide::texte(sujet).into()),
        DemandeIa::AFaire {} => return a_faire::lire(regie),
        DemandeIa::LireVideos { etape, page } => return lectures::videos(regie, etape, page),
        DemandeIa::LireVideo { video } => return lectures::video(regie, video),
        DemandeIa::LireDossier { video } => return lectures::dossier(regie, video),
        DemandeIa::LireRetours { video } => return lectures::retours(regie, video),
        DemandeIa::LireTexte { video, chemin } => return lectures::texte(regie, video, chemin),
        DemandeIa::LireParoles { video } => return lectures::paroles(regie, video),
        DemandeIa::LireErreurs {} => return lectures::erreurs(regie),
        DemandeIa::LireIdees {} => return lectures::idees(regie),
        DemandeIa::LireAutomations {} => return lectures::automations(regie),
        DemandeIa::LireChiffres {} => return lectures::chiffres(regie),
        DemandeIa::Chercher { texte } => return lectures::chercher(regie, texte),
        DemandeIa::LireMontage { video, de_s, a_s } => return montage::lire(regie, video, de_s, a_s),
        DemandeIa::VoirMontage { .. } => return Err(refus(CodeErreur::Interne, PAS_COMPRISE)),
        DemandeIa::CreerVideo { titre, idee } => ecritures::creer(regie, titre, idee),
        DemandeIa::Agir { quoi, actions } => return lots::agir(regie, porte, &quoi, actions),
        DemandeIa::ChangerEtape { videos, etape } => ecritures::etape(regie, videos, &etape),
        DemandeIa::RepondreRetour { video, retour, reponse, fait } => ecritures::retour(regie, video, retour, reponse, fait),
        DemandeIa::PoserQuestion { texte, video, choix } => ecritures::question(regie, texte, video, choix),
        DemandeIa::NoterIdee { note } => ecritures::idee(regie, note),
        DemandeIa::EcrireScript { video, chemin: Some(chemin), contenu, empreinte } => ecritures::script(regie, video, chemin, contenu, empreinte),
        DemandeIa::EcrireScript { video, chemin: None, contenu, .. } => ecritures::premier_script(regie, video, contenu),
        DemandeIa::EcrireLegende { video, reseau, texte } => ecritures::legende(regie, video, reseau, texte),
        DemandeIa::NoterChiffres { video, reseau, le, chiffres } => ecritures::chiffres(regie, video, reseau, le, chiffres),
        DemandeIa::MontrerVersion { video, chemin } => ecritures::version(regie, video, chemin),
    };
    faite.map(|faite| ecritures::rendre(regie, faite))
}

/// Quoi demander quand la réponse ne tient pas dans une ligne.
fn a_la_place(demande: &DemandeIa) -> &'static str {
    match demande {
        DemandeIa::LireVideos { .. } => "Demande une étape à la fois.",
        DemandeIa::LireVideo { .. } => "Demande ses retours avec lire_retours, et ses textes avec lire_texte.",
        DemandeIa::LireRetours { .. } => "Demande ceux d'une seule vidéo.",
        DemandeIa::LireChiffres {} => "Demande les vidéos une par une avec lire_video.",
        DemandeIa::Chercher { .. } => "Cherche quelque chose de plus précis.",
        DemandeIa::LireMontage { .. } => "Demande une fenêtre plus courte avec de_s et a_s.",
        _ => "Cherche le passage voulu avec chercher.",
    }
}

fn tenir(donnees: Value, conseil: &str) -> Result<Value, Erreur> {
    /// Autour des données : `{"donnees":…}`.
    const ENVELOPPE: usize = 20;
    if donnees.to_string().len() + ENVELOPPE > IA_LIGNE_OCTETS {
        return Err(refus(CodeErreur::HorsLimites, &format!("Cette réponse est trop longue pour passer d'un coup. {conseil}")));
    }
    Ok(donnees)
}
