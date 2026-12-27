use regie_langues::dit;
use super::bibliotheque::{jour, lien};
use super::{nom, refus};
use crate::{bornes::*, Automation, CleFewchat, ContenuAutomation, Erreur, Id};
use std::collections::HashSet;

fn texte(texte: &str) -> Result<(), Erreur> {
    if texte.chars().count() > AUTOMATION_TEXTE_CARACTERES {
        return Err(refus(&dit!("Un message de cette automation est trop long : {AUTOMATION_TEXTE_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

/// Peut rester vide, contrairement à un nom.
fn mention(texte: &str, quoi: &str) -> Result<(), Erreur> {
    if texte.is_empty() { Ok(()) } else { nom(texte, quoi) }
}

fn au_plus(nombre: usize, max: usize, quoi: &str) -> Result<(), Erreur> {
    if nombre > max { Err(refus(&dit!("Cette automation a trop de {quoi} : {max} au plus."))) } else { Ok(()) }
}

pub(super) fn contenu(c: &ContenuAutomation) -> Result<(), Erreur> {
    nom(&c.nom, dit!("Le nom de l'automation"))?;
    nom(&c.outil, dit!("Le nom de l'outil"))?;
    mention(&c.compte, dit!("Le compte"))?;
    mention(&c.publication, dit!("La publication"))?;
    lien(&c.lien)?;
    if c.declencheurs.is_empty() {
        return Err(refus(dit!("Dis ce qui fait partir cette automation : au moins un déclencheur.")));
    }
    au_plus(c.declencheurs.len(), DECLENCHEURS_MAX, dit!("déclencheurs"))?;
    for declencheur in &c.declencheurs {
        au_plus(declencheur.mots.len(), MOTS_MAX, dit!("mots"))?;
        declencheur.mots.iter().try_for_each(|mot| nom(mot, dit!("Un mot")))?;
    }
    au_plus(c.reponses.len(), REPONSES_MAX, dit!("réponses sous le commentaire"))?;
    c.reponses.iter().try_for_each(|r| texte(r))?;
    au_plus(c.messages.len(), MESSAGES_MAX, dit!("messages"))?;
    for message in &c.messages {
        texte(&message.texte)?;
        mention(&message.quand, dit!("La condition d'un message"))?;
        au_plus(message.boutons.len(), BOUTONS_MAX, dit!("boutons dans un message"))?;
        message.boutons.iter().try_for_each(|b| nom(&b.texte, dit!("Le texte d'un bouton")).and_then(|()| lien(&b.lien)))?;
    }
    if c.creee_le.as_deref().is_some_and(|le| !jour(le)) {
        return Err(refus(dit!("La date de création s'écrit année-mois-jour, comme 2026-05-14.")));
    }
    if [c.envoyes, c.clics].into_iter().flatten().any(|n| n > CHIFFRE_MAX) {
        return Err(refus(dit!("Un chiffre de cette automation est trop grand.")));
    }
    Ok(())
}

pub(super) fn automations(automations: &[Id]) -> Result<(), Erreur> {
    let uniques = automations.iter().collect::<HashSet<_>>().len();
    if (1..=AUTOMATIONS_MAX).contains(&uniques) && uniques == automations.len() { Ok(()) } else { Err(refus(dit!("Choisis au moins une automation."))) }
}

pub(super) fn connexion(adresse: &str, cle: &CleFewchat) -> Result<(), Erreur> {
    if adresse.trim().is_empty() || adresse.chars().count() > LIEN_CARACTERES || adresse.chars().any(char::is_control) {
        return Err(refus(dit!("Écris l'adresse de ton Fewchat, celle que montre ton navigateur quand tu l'ouvres.")));
    }
    match cle {
        CleFewchat::MotDePasse { secret } => {
            let secret = secret.lire();
            if secret.is_empty() || secret.chars().count() > NOM_CARACTERES || secret.chars().any(char::is_control) {
                return Err(refus(dit!("Écris le mot de passe de ton Fewchat.")));
            }
        }
        // Seulement ce qu'un cookie peut porter : le reste en ajouterait un second à la demande.
        CleFewchat::Session { secret } => {
            let secret = secret.lire();
            if secret.is_empty() || secret.len() > NOM_CARACTERES || !secret.bytes().all(|o| o.is_ascii_graphic() && !matches!(o, b';' | b',' | b'"' | b'\\')) {
                return Err(refus(dit!("Fewchat n'a pas donné une connexion que Régie sait reprendre. Connecte-toi avec le mot de passe.")));
            }
        }
    }
    Ok(())
}

impl Automation {
    pub fn verifier(&self) -> Result<(), Erreur> {
        contenu(&self.contenu)
    }
}
