//! `agir` : les actions de l'appli elles-mêmes, plusieurs à la fois. Ce que l'utilisateur fait dans Régie, son IA le fait par ici.
//! Une action refusée n'arrête pas les suivantes : personne n'est peut-être là pour relancer.
use super::metricool;
use crate::auteur::{au_nom_de_l_ia, Lot};
use crate::erreurs::refus;
use crate::historique;
use crate::horloge::nouvel_id;
use crate::noms::raccourcir;
use crate::Regie;
use regie_formats::bornes::{IA_ACTIONS_LOT, IA_LIGNE_OCTETS, NOM_CARACTERES};
use regie_formats::{Action, CodeErreur, Erreur, Evenement};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::PathBuf;

/// La liste des actions possibles tient dans ce qu'en dit le lecteur de JSON.
const EXPLICATION_CARACTERES: usize = 2_500;

fn demande_invalide(phrase: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, phrase)
}

/// `quoi` : ce que l'historique en dira, en quelques mots.
pub(super) fn agir(regie: &Regie, quoi: &str, actions: Vec<Value>) -> Result<Value, Erreur> {
    let quoi = quoi.trim();
    if quoi.is_empty() || quoi.contains(char::is_control) || quoi.chars().count() > NOM_CARACTERES {
        return Err(demande_invalide("Dis dans « quoi » ce que fait ce lot, en quelques mots : c'est ce que l'utilisateur lira."));
    }
    if actions.is_empty() || actions.len() > IA_ACTIONS_LOT {
        return Err(demande_invalide(&format!("Un lot a de 1 à {IA_ACTIONS_LOT} actions. Coupe-le en plusieurs.")));
    }
    let lot = Lot { id: nouvel_id(), nom: quoi.into() };
    let _ia = au_nom_de_l_ia(Some(lot.clone()));
    // Ce qui est fait est fait : une réponse trop longue pour la ligne ne doit pas passer pour un échec.
    let mut place = IA_LIGNE_OCTETS / 2;
    let mut noms = HashSet::new();
    let rendus: Vec<Value> = actions.into_iter().map(|action| {
        let fait = encore_ouverte(regie).and_then(|()| nommee_une_fois(&action, &mut noms)).and_then(|()| une(regie, action));
        rendre(fait, &mut place)
    }).collect();
    let faites = rendus.iter().filter(|r| r["fait"] == true).count();
    // Rendue en refus, une annonce manquée ferait croire à l'IA que rien n'est fait, et elle recommencerait.
    match regie.etat().and_then(|mut etat| historique::lot_en_une_ligne(etat.atelier(&regie.lieux.donnees)?, &lot)) {
        Ok(Some(ligne)) => regie.annonces.dire(Evenement::ParIa { quoi: ligne.quoi, video: ligne.video, action: ligne.id }),
        Ok(None) => {}
        Err(panne) => super::noter(regie, "porte_ia_lot_sans_annonce", Some(format!("{:?}", panne.code))),
    }
    // Toujours le numéro : un travail encore en cours s'arrête avec, même quand rien d'autre ne s'annule.
    Ok(json!({ "faites": faites, "refusees": rendus.len() - faites, "lot": lot.id, "actions": rendus, "suite": "a_faire dit ce qui reste, et quel guide ouvrir." }))
}

/// L'utilisateur qui ferme la porte arrête aussi le lot en route.
fn encore_ouverte(regie: &Regie) -> Result<(), Erreur> {
    if regie.etat()?.reglages.porte_ia { Ok(()) } else { Err(refus(CodeErreur::Arrete, "L'utilisateur a fermé la porte des IA pendant ce lot : cette action n'est pas faite.")) }
}

/// Notée sans identifiant, une automation remplace celle du même nom : deux pareilles dans un lot n'en laisseraient qu'une, sans le dire.
fn nommee_une_fois(action: &Value, noms: &mut HashSet<String>) -> Result<(), Erreur> {
    if action["type"] != "noter_automation" || !action["automation"].is_null() {
        return Ok(());
    }
    let nom = ["outil", "compte", "nom"].map(|quoi| action["contenu"][quoi].as_str().unwrap_or_default().trim().to_lowercase()).join("\n");
    if noms.insert(nom) { Ok(()) } else { Err(demande_invalide("Une autre automation de ce lot porte déjà ce nom, et celle-ci la remplacerait. Ajoute à son nom ce qui la distingue, comme le mot attendu.")) }
}

fn rendre(resultat: Result<Value, Erreur>, place: &mut usize) -> Value {
    match resultat {
        Err(refus) => json!({ "fait": false, "refus": refus.message }),
        Ok(donnees) => {
            let octets = donnees.to_string().len();
            if octets > *place {
                return json!({ "fait": true, "trop_long": "Fait, mais la réponse ne tient pas ici. Demande-la seule, ou plus précise." });
            }
            *place -= octets;
            json!({ "fait": true, "donnees": donnees })
        }
    }
}

fn une(regie: &Regie, mut valeur: Value) -> Result<Value, Erreur> {
    permettre(regie, &mut valeur)?;
    let action: Action = serde_json::from_value(valeur).map_err(|e| {
        let entiere = e.to_string();
        let pourquoi = raccourcir(&entiere, EXPLICATION_CARACTERES);
        demande_invalide(&format!("Régie ne comprend pas cette action : {pourquoi}. L'outil guide donne leurs formes."))
    })?;
    if matches!(action, Action::OuvrirPorteIa { .. }) {
        return Err(demande_invalide("Seul l'utilisateur ouvre ou ferme la porte des IA, dans les réglages de Régie : fermée d'ici, elle ne se rouvrirait pas."));
    }
    if matches!(action, Action::BrancherClaude { branche: false }) {
        return Err(demande_invalide("Seul l'utilisateur débranche Claude Code, dans les réglages de Régie : débranchée d'ici, une IA ne pourrait pas se rebrancher."));
    }
    if matches!(action, Action::ConnecterMetricool {} | Action::OublierMetricool {}) {
        return Err(demande_invalide("Seul l'utilisateur connecte ou déconnecte Metricool, à la page Calendrier ou à la page Chiffres : l'accord se donne dans son navigateur. Tu peux lire Metricool par ton propre connecteur, si tu en as un, et tout noter ici."));
    }
    if matches!(action, Action::ConnecterFewchat { .. } | Action::OublierFewchat {}) {
        return Err(demande_invalide("Seul l'utilisateur connecte ou déconnecte Fewchat, à la page Automations : sa clé ne passe pas par toi. Tu peux noter ses automations avec noter_automation."));
    }
    if matches!(action, Action::RepondreQuestion { .. }) {
        return Err(demande_invalide("Seul l'utilisateur répond aux questions : une autre IA prendrait ta réponse pour la sienne. Si elle ne se pose plus, retire-la."));
    }
    if matches!(action, Action::RevenirASauvegarde { .. }) {
        return Err(demande_invalide("Seul l'utilisateur revient à une sauvegarde, dans les réglages de Régie : tout ce qui a été fait depuis serait défait. Tu peux en faire une avec sauvegarder, et annuler tes propres actions avec annuler."));
    }
    let reponse = regie.agir(action)?;
    if let Some(courte) = metricool::abreger(&reponse) {
        return Ok(courte);
    }
    let mut reponse = serde_json::to_value(reponse).map_err(|_| super::lectures::imprevue())?;
    Ok(reponse["donnees"].take())
}

/// En ouvrant la porte, l'utilisateur laisse son IA désigner des dossiers et des fichiers : ils entrent comme ceux qu'il dépose lui-même.
fn permettre(regie: &Regie, valeur: &mut Value) -> Result<(), Erreur> {
    let un = |lieu: &mut String| -> Result<(), Erreur> {
        *lieu = regie.autoriser(&[PathBuf::from(&*lieu)])?.pop().ok_or_else(super::lectures::imprevue)?;
        Ok(())
    };
    match valeur {
        Value::Object(champs) => champs.iter_mut().try_for_each(|(nom, valeur)| match (nom.as_str(), valeur) {
            ("lieu", Value::String(lieu)) => un(lieu),
            ("lieux", Value::Array(lieux)) => lieux.iter_mut().try_for_each(|l| if let Value::String(lieu) = l { un(lieu) } else { Ok(()) }),
            (_, dedans) => permettre(regie, dedans),
        }),
        Value::Array(valeurs) => valeurs.iter_mut().try_for_each(|v| permettre(regie, v)),
        _ => Ok(()),
    }
}
