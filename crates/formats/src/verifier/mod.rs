//! Vérifie une demande à son arrivée, une seule fois : longueurs, bornes, valeurs permises. Les chemins se vérifient sur le disque.
//! Vérifie aussi ce qui est écrit dans l'atelier, à sa lecture et avant de l'écrire : des plafonds seulement. Un nom de fichier
//! peut donner un titre vide, et une liste retouchée à la main n'avoir qu'une étape : rien de cela n'encombre la mémoire.
mod automations;
mod bibliotheque;
mod controle;
mod finition;
mod idees;
mod montage;
mod montage_dessus;
mod questions;
mod outils;
mod paroles;
mod sorties;

use regie_langues::dit;
use crate::{bornes::*, lire_nom_sauvegarde, Action, CodeErreur, DemandeIa, Erreur, Fiche, FicheAtelier, ListeEtapes, Point};
use std::collections::HashSet;

fn refus(message: &str) -> Erreur {
    Erreur::new(CodeErreur::DemandeInvalide, message)
}

fn nom(texte: &str, quoi: &str) -> Result<(), Erreur> {
    if texte.trim().is_empty() {
        return Err(refus(&dit!("{quoi} ne peut pas être vide.")));
    }
    if texte.chars().count() > NOM_CARACTERES || texte.chars().any(char::is_control) {
        return Err(refus(&dit!("{quoi} : {NOM_CARACTERES} caractères au plus, sans caractère interdit.")));
    }
    Ok(())
}

fn noms_courts<'a>(mut noms: impl Iterator<Item = &'a String>) -> bool {
    noms.all(|n| n.chars().count() <= NOM_CARACTERES)
}

fn chemins_courts<'a>(mut chemins: impl Iterator<Item = &'a String>) -> bool {
    chemins.all(|c| c.len() <= CHEMIN_CARACTERES)
}

fn chemin(texte: &str) -> Result<(), Erreur> {
    if texte.is_empty() || texte.len() > CHEMIN_CARACTERES || texte.contains('\0') {
        return Err(refus(dit!("Ce fichier ne peut pas être désigné.")));
    }
    Ok(())
}

fn message(texte: &str) -> Result<(), Erreur> {
    if texte.trim().is_empty() {
        return Err(refus(dit!("Écris quelque chose avant d'enregistrer.")));
    }
    if texte.chars().count() > RETOUR_CARACTERES {
        return Err(refus(&dit!("Ce texte est trop long : {RETOUR_CARACTERES} caractères au plus.")));
    }
    Ok(())
}

fn point(point: &Option<Point>) -> Result<(), Erreur> {
    match point {
        Some(p) if !(0.0..=1.0).contains(&p.x) || !(0.0..=1.0).contains(&p.y) => Err(refus(dit!("Cet endroit est hors de l'image."))),
        _ => Ok(()),
    }
}

fn lieux(lieux: &[String]) -> Result<(), Erreur> {
    if lieux.is_empty() || lieux.len() > DEPOT_FICHIERS {
        return Err(refus(&dit!("Dépose entre 1 et {DEPOT_FICHIERS} fichiers à la fois.")));
    }
    lieux.iter().try_for_each(|lieu| chemin(lieu))
}

pub(crate) fn listes(listes: &[ListeEtapes]) -> Result<(), Erreur> {
    if listes.is_empty() || listes.len() > LISTES_MAX {
        return Err(refus(&dit!("Il faut entre 1 et {LISTES_MAX} listes d'étapes.")));
    }
    let mut vues = HashSet::new();
    for liste in listes {
        nom(&liste.nom, dit!("Le nom de la liste"))?;
        if !(ETAPES_MIN..=ETAPES_MAX).contains(&liste.etapes.len()) {
            return Err(refus(&dit!("Une liste a entre {ETAPES_MIN} et {ETAPES_MAX} étapes.")));
        }
        if !vues.insert(&liste.id) {
            return Err(refus(dit!("Deux listes portent le même identifiant.")));
        }
        let mut etapes = HashSet::new();
        for etape in &liste.etapes {
            nom(&etape.nom, dit!("Le nom de l'étape"))?;
            if !etapes.insert(&etape.id) || etape.exigences.iter().collect::<HashSet<_>>().len() != etape.exigences.len() {
                return Err(refus(dit!("Une étape ou une de ses conditions est en double.")));
            }
        }
    }
    Ok(())
}

impl Fiche {
    pub fn verifier(&self) -> Result<(), Erreur> {
        if self.retours.len() > RETOURS_MAX {
            return Err(refus(&dit!("Une vidéo a {RETOURS_MAX} retours au plus. Retire ceux qui sont clos.")));
        }
        let noms = [&self.titre, &self.creee_le, &self.modifiee_le].into_iter().chain(self.pieces.values().map(|p| &p.repere.bouts)).chain(self.retours.iter().map(|r| &r.cree_le));
        let mut textes = self.retours.iter().flat_map(|r| [Some(&r.texte), r.reponse.as_ref()]).flatten();
        let chemins = std::iter::once(&self.dossier).chain(self.pieces.values().map(|p| &p.chemin));
        if finition::tient(self) && sorties::tiennent(self) && noms_courts(noms) && chemins_courts(chemins) && textes.all(|t| t.chars().count() <= RETOUR_CARACTERES) {
            Ok(())
        } else {
            Err(refus(dit!("Un texte ou un nom de fichier de cette vidéo est trop long. Raccourcis-le, puis recommence.")))
        }
    }
}

impl FicheAtelier {
    pub fn verifier(&self) -> Result<(), Erreur> {
        let etapes = || self.listes.iter().flat_map(|l| &l.etapes);
        let noms = std::iter::once(&self.cree_le).chain(self.listes.iter().map(|l| &l.nom)).chain(etapes().map(|e| &e.nom)).chain(self.sources.iter().map(|s| &s.nom));
        let trop = self.listes.len() > LISTES_MAX || self.listes.iter().any(|l| l.etapes.len() > ETAPES_MAX) || self.sources.len() > SOURCES_MAX;
        if trop || self.sources.iter().any(|s| s.ignores.len() > IGNORES_MAX || s.sons_retires.len() > IGNORES_MAX) {
            Err(refus(dit!("Il y a trop de listes, d'étapes ou de dossiers de vidéos. Retires-en, puis recommence.")))
        } else if self.polices_retirees.len() > 2 * POLICES_MAX {
            Err(refus(dit!("Trop de polices ont déjà été retirées. Ajoute à nouveau l'une d'elles, puis recommence.")))
        } else if !controle::tiennent(&self.comptes, &self.lecons) {
            Err(refus(dit!("Il y a trop de comptes ou d'erreurs à ne plus refaire, ou l'un d'eux est trop long. Retires-en, puis recommence.")))
        } else if noms_courts(noms) && chemins_courts(self.sources.iter().flat_map(|s| s.ignores.iter().chain(&s.sons_retires))) {
            Ok(())
        } else {
            Err(refus(dit!("Un nom de liste, d'étape ou de dossier est trop long. Raccourcis-le, puis recommence.")))
        }
    }
}

impl DemandeIa {
    /// Les demandes qui ne deviennent aucune action se vérifient ici.
    pub fn verifier(&self) -> Result<(), Erreur> {
        match self {
            Self::LireMontage { de_s, a_s, .. } => montage::fenetre(*de_s, *a_s),
            Self::VoirMontage { instants, .. } => montage::instants(instants),
            _ => Ok(()),
        }
    }
}

impl Action {
    pub fn verifier(&self) -> Result<(), Erreur> {
        match self {
            Self::Demarrage {} | Self::Videos {} | Self::Historique { .. } | Self::Travaux {} | Self::RelireSources {} | Self::EssayerExemple {} | Self::QuitterExemple {} => Ok(()),
            Self::Video { .. } | Self::RetirerSource { .. } | Self::RendreSonsTrouves { .. } | Self::RetirerRetour { .. } | Self::ArreterTravail { .. } | Self::Annuler { .. } | Self::Retablir { .. } | Self::RevenirA { .. } => Ok(()),
            Self::Bibliotheque {} | Self::Element { .. } | Self::RetirerPreuve { .. } | Self::ReglerReclamation { .. } | Self::RetirerReclamation { .. } | Self::PoserMusique { .. } => Ok(()),
            Self::LireTexte { chemin: c, .. } | Self::LireVersion { chemin: c, .. } | Self::PreparerLecture { chemin: c, .. } | Self::Onde { chemin: c, .. } => chemin(c),
            Self::Rechercher { texte } | Self::SonsTrouves { recherche: texte, .. } if texte.chars().count() > RECHERCHE_CARACTERES => Err(refus(dit!("Cette recherche est trop longue."))),
            Self::Rechercher { .. } | Self::SonsTrouves { .. } => Ok(()),
            Self::ChoisirAtelier { lieu, .. } | Self::RetrouverAtelier { lieu } | Self::DeplacerAtelier { lieu } | Self::ExaminerSource { lieu, .. } | Self::RetrouverSource { lieu, .. } => chemin(lieu),
            Self::AjouterSource { ignores, .. } if ignores.len() > IGNORES_MAX || !chemins_courts(ignores.iter()) => Err(refus(dit!("Trop de dossiers sont laissés de côté. Choisis un dossier plus petit."))),
            Self::AjouterSource { ignores, .. } if ignores.iter().any(|c| c.split('/').any(|m| matches!(m, "" | "." | ".."))) => Err(refus(dit!("Un dossier laissé de côté ne peut pas être désigné."))),
            Self::AjouterSource { lieu, nom: n, .. } => chemin(lieu).and_then(|()| nom(n, dit!("Le nom de la source"))),
            Self::ExaminerDepot { lieux: l } | Self::CopierDansAtelier { lieux: l } => lieux(l),
            Self::ChangerListes { listes: l } => listes(l),
            Self::Classer { videos, .. } | Self::RetirerVideos { videos } | Self::RetirerMontages { videos } | Self::Destiner { videos, .. } if videos.is_empty() || videos.len() > VIDEOS_MAX => Err(refus(dit!("Choisis au moins une vidéo."))),
            Self::Classer { .. } | Self::RetirerVideos { .. } | Self::RetirerMontages { .. } | Self::Destiner { .. } => Ok(()),
            Self::Renommer { titre, .. } => nom(titre, dit!("Le titre")),
            Self::Designer { chemin: c, .. } => c.as_deref().map_or(Ok(()), chemin),
            Self::AjouterRetour { instant_s, texte, point: p, .. } => {
                if !(0.0..=INSTANT_MAX_S).contains(instant_s) {
                    return Err(refus(dit!("Cette seconde n'existe pas dans la vidéo.")));
                }
                message(texte).and_then(|()| point(p))
            }
            Self::ModifierRetour { texte, etat, reponse, .. } => {
                if texte.is_none() && etat.is_none() && reponse.is_none() {
                    return Err(refus(dit!("Rien à changer dans ce retour.")));
                }
                [texte, reponse].into_iter().flatten().try_for_each(|t| message(t))
            }
            Self::EcrireTexte { chemin: c, contenu, .. } => {
                if contenu.len() > TEXTE_OCTETS {
                    return Err(refus(dit!("Ce texte est trop gros : 20 Mo au plus.")));
                }
                chemin(c)
            }
            Self::CreerTexte { nom: n, .. } => nom(n, dit!("Le nom du fichier")),
            Self::AjouterElements { lieux: l, .. } | Self::AjouterPreuves { lieux: l, .. } => lieux(l),
            Self::PrendreSons { rayon, sons } => bibliotheque::sons(*rayon, sons),
            Self::RetirerSonsTrouves { sons } => bibliotheque::retraits(sons),
            Self::ChoisirDossierDesNouvelles { lieu, .. } => lieu.as_deref().map_or(Ok(()), chemin),
            Self::ModifierElement { champ, .. } => champ.verifier(),
            Self::RetirerElements { elements } => bibliotheque::elements(elements),
            Self::ExporterPreuves { lieu, .. } => chemin(lieu),
            Self::AjouterReclamation { texte, .. } => message(texte),
            Self::ChoisirMusique { choix, deja, .. } => finition::choix(*choix, deja),
            Self::ChangerMusique { pistes, .. } => finition::pistes(pistes),
            Self::FabriquerCouverture { depart, .. } => depart.verifier(),
            Self::EcrireLegende { texte, .. } => finition::legende(texte),
            Self::ChangerComptes { comptes } => controle::comptes(comptes),
            Self::Juger { sujet, verdict, raison, .. } => controle::jugement(sujet, *verdict, raison.as_deref()),
            Self::Vouloir { passage, .. } => controle::passage(passage),
            Self::EcrireLecon { consigne, .. } => controle::consigne(consigne),
            Self::CorrigerPhrase { avant, texte, .. } => paroles::correction(avant, texte),
            Self::ExporterSousTitres { lieu, .. } | Self::ChoisirModele { lieu } | Self::AjouterPolice { lieu } => chemin(lieu),
            Self::Paroles { .. } | Self::Ecouter { .. } | Self::OutilEcoute {} | Self::TelechargerModele {} | Self::EffacerModele {} => Ok(()),
            Self::Planifier { reseaux, le, .. } => sorties::planifier(reseaux, le.as_deref()),
            Self::Constater { le, liens, .. } => sorties::constater(le.as_deref(), liens),
            Self::NoterChiffres { le, chiffres, .. } => sorties::chiffres(le, chiffres),
            Self::EcrireIdee { note, .. } => idees::note(note),
            Self::RetirerIdees { idees } => idees::idees(idees),
            Self::PoserQuestion { texte, choix, .. } => questions::poser(texte, choix),
            Self::RepondreQuestion { reponse, .. } => questions::repondre(reponse),
            Self::RetirerQuestions { questions } => questions::questions(questions),
            Self::NoterAutomation { contenu, .. } => automations::contenu(contenu),
            Self::RetirerAutomations { automations } => automations::automations(automations),
            Self::ConnecterFewchat { adresse, cle } => automations::connexion(adresse, cle),
            Self::CreerVideo { titre, lieu, .. } => nom(titre, dit!("Le titre")).and_then(|()| lieu.as_deref().map_or(Ok(()), chemin)),
            Self::Automations {} | Self::LireFewchat {} | Self::OublierFewchat {} | Self::RetirerChiffres { .. } | Self::Chiffres {} | Self::Idees {} | Self::Questions {} | Self::Rattacher { .. } => Ok(()),
            Self::DupliquerVideo { .. } | Self::Monter { .. } | Self::LireMontage { .. } | Self::ReprendreMontage { .. } | Self::PreparerMontage { .. } => Ok(()),
            Self::ChangerMontage { changements, .. } => montage::changements(changements),
            Self::AjouterAuMontage { ajouts, a_s, remplace, .. } => montage::ajouts(ajouts, *a_s, remplace.is_some()),
            Self::ExporterMontage { nom: n, images_par_s, dossier, .. } => nom(n, dit!("Le nom du fichier")).and_then(|()| montage::cadence(*images_par_s)).and_then(|()| dossier.as_deref().map_or(Ok(()), chemin)),
            Self::FinirPrise { a_s, .. } if !finition::entre(*a_s, 0.0, MONTAGE_MAX_S) => Err(refus(dit!("Cette seconde n'existe pas dans la vidéo."))),
            Self::EcrireSousTitres { .. } | Self::CommencerExport { .. } | Self::CommencerPrise { .. } | Self::FinirPrise { .. } | Self::AbandonnerPrise { .. } => Ok(()),
            Self::FinirExport { panne, .. } => montage::panne(panne.as_deref()),
            Self::ExaminerFichier { fichier } => outils::cible(fichier),
            Self::Transformer { fichiers, outil } => outils::transformer(fichiers, outil),
            Self::Jeter { fichiers } => outils::jeter(fichiers),
            Self::OuvrirEnvoi { fichiers, .. } => outils::envoi(fichiers),
            Self::RelierPublications { choix } => sorties::relier(choix),
            Self::ChangerPreference { preference } => preference.verifier(),
            Self::Preferences {} | Self::OuvrirAuDemarrage { .. } | Self::DemanderNotifications {} | Self::Sauvegardes {} | Self::Sauvegarder {} => Ok(()),
            Self::RevenirASauvegarde { nom } if lire_nom_sauvegarde(nom).is_some() => Ok(()),
            Self::RevenirASauvegarde { .. } => Err(refus(dit!("Cette sauvegarde n'existe pas. Choisis-en une dans la liste."))),
            Self::Metricool {} | Self::ConnecterMetricool {} | Self::LireMetricool {} | Self::OublierMetricool {} | Self::RevoirPublications {} => Ok(()),
            Self::Transformations {} | Self::ChercherMenage {} | Self::Menage {} | Self::ViderReste { .. } | Self::Envoi {} | Self::FermerEnvoi {} | Self::PorteIa {} | Self::OuvrirPorteIa { .. } | Self::ClaudeCode {} | Self::BrancherClaude { .. } | Self::Langue {} | Self::ChangerLangue { .. } | Self::Version {} | Self::DemanderVersion {} | Self::MettreAJour {} | Self::ChercherVersions { .. } => Ok(()),
            Self::Analyser { .. } | Self::Planche { .. } | Self::Lecons {} | Self::RetirerLecon { .. } | Self::LireBruitagesLivres {} | Self::LirePolices {} | Self::RetirerPolice { .. } => Ok(()),
        }
    }
}
