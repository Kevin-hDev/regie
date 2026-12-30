//! Ce qu'une IA a le droit de faire, action par action. Chaque action nouvelle doit y être rangée : sans cela, Régie ne se compile pas.
//! Lire est toujours permis. Le reste dépend des cases que l'utilisateur coche dans les réglages, sauf quelques gestes qui restent à lui.
use crate::auteur::auteur;
use crate::erreurs::refus;
use crate::Regie;
use regie_formats::{Action, Auteur, CodeErreur, DroitIa, Erreur, Preference, Preferences};

const LA_PORTE: &str = "Seul l'utilisateur ouvre ou ferme la porte des IA, dans les réglages de Régie : fermée d'ici, elle ne se rouvrirait pas.";
const SES_CASES: &str = "Seul l'utilisateur choisit ce que son IA a le droit de faire, dans les réglages de Régie, catégorie IA. S'il te manque un droit, demande-le-lui avec poser_question, et continue sur le reste.";
const DEBRANCHER: &str = "Seul l'utilisateur débranche Claude Code, dans les réglages de Régie : débranchée d'ici, une IA ne pourrait pas se rebrancher.";
const METRICOOL: &str = "Seul l'utilisateur connecte ou déconnecte Metricool, à la page Calendrier ou à la page Chiffres : l'accord se donne dans son navigateur. Tu peux lire Metricool par ton propre connecteur, si tu en as un, et tout noter ici.";
const FEWCHAT: &str = "Seul l'utilisateur connecte ou déconnecte Fewchat, à la page Automations : sa clé ne passe pas par toi. Tu peux noter ses automations avec noter_automation.";
const REPONDRE: &str = "Seul l'utilisateur répond aux questions : une autre IA prendrait ta réponse pour la sienne. Si elle ne se pose plus, retire-la.";
const DESSINER: &str = "Seule la fenêtre de Régie dessine les images d'un export. Demande-le avec exporter_montage, puis suis son travail.";
const MICRO: &str = "Une prise de voix passe par le micro de l'utilisateur, et par lui seul. Tu peux ajouter un fichier de voix avec ajouter_au_montage.";

enum Regle {
    Permis,
    /// Selon la case de l'utilisateur.
    Case(DroitIa),
    /// Jamais par une IA, quelles que soient les cases.
    ALui(&'static str),
}

/// Appelée avant chaque action, de qui qu'elle vienne.
pub(crate) fn verifier(regie: &Regie, action: &Action) -> Result<(), Erreur> {
    if auteur() != Auteur::Ia {
        return Ok(());
    }
    match regle(regie, action) {
        Regle::Permis => Ok(()),
        Regle::Case(droit) => exiger(regie, droit),
        Regle::ALui(phrase) => Err(refus(CodeErreur::DemandeInvalide, phrase)),
    }
}

pub(super) fn exiger(regie: &Regie, droit: DroitIa) -> Result<(), Erreur> {
    if regie.etat()?.reglages.preferences.refus_ia.contains(&droit) {
        return Err(refuse(droit));
    }
    Ok(())
}

/// Vrai quand une IA agit et que l'utilisateur ne lui laisse pas défaire ses gestes à lui.
pub(crate) fn siennes_seulement(preferences: &Preferences) -> bool {
    auteur() == Auteur::Ia && preferences.refus_ia.contains(&DroitIa::Annuler)
}

pub(crate) fn refuse(droit: DroitIa) -> Erreur {
    let phrase = format!("L'utilisateur ne laisse pas son IA {}. Lui seul change ce choix, dans les réglages de Régie, catégorie IA. Dis-lui avec poser_question ce que tu voulais faire, et continue sur le reste.", nom(droit));
    refus(CodeErreur::DemandeInvalide, &phrase)
}

/// À la suite de « L'utilisateur ne laisse pas son IA ».
pub(super) fn nom(droit: DroitIa) -> &'static str {
    match droit {
        DroitIa::Videos => "créer, ranger ou renommer des vidéos",
        DroitIa::Textes => "écrire des scripts, des légendes, des retours, des idées ou des automations",
        DroitIa::Fabriquer => "toucher à la musique, aux couvertures et à la bibliothèque, ni transformer des fichiers",
        DroitIa::Sorties => "noter des dates de sortie, des liens et des chiffres",
        DroitIa::Retirer => "retirer quelque chose de Régie",
        DroitIa::Jeter => "mettre des fichiers à la corbeille",
        DroitIa::Vider => "vider l'historique, les anciennes versions ou ce que Régie garde",
        DroitIa::Annuler => "annuler ou rétablir ce qu'il a fait lui-même",
        DroitIa::Sauvegardes => "revenir à une sauvegarde ni changer combien il en garde",
        DroitIa::Envoi => "préparer ni voir un envoi vers son téléphone",
        DroitIa::Dossiers => "désigner des dossiers ou des fichiers de son ordinateur",
        DroitIa::Reglages => "changer les réglages de Régie",
    }
}

fn regle(regie: &Regie, action: &Action) -> Regle {
    use Regle::{ALui, Case, Permis};
    match action {
        // Une seule action change plusieurs réglages : le droit dépend duquel.
        Action::ChangerPreference { preference: Preference::RefusIa(_) } => ALui(SES_CASES),
        Action::ChangerPreference { preference: Preference::SauvegardesGardees(_) } => Case(DroitIa::Sauvegardes),
        Action::OuvrirPorteIa { .. } => ALui(LA_PORTE),
        Action::BrancherClaude { branche: false } => ALui(DEBRANCHER),
        Action::ConnecterMetricool {} | Action::OublierMetricool {} => ALui(METRICOOL),
        Action::ConnecterFewchat { .. } | Action::OublierFewchat {} => ALui(FEWCHAT),
        Action::RepondreQuestion { .. } => ALui(REPONDRE),
        Action::CommencerExport { .. } | Action::FinirExport { .. } => ALui(DESSINER),
        Action::CommencerPrise { .. } | Action::FinirPrise { .. } | Action::AbandonnerPrise { .. } => ALui(MICRO),

        // Ce que l'utilisateur a lancé est à lui ; une IA arrête toujours ce qu'une IA a lancé.
        Action::ArreterTravail { travail } if regie.travaux.de_l_utilisateur(travail) => Case(DroitIa::Annuler),

        Action::Demarrage {}
        | Action::Videos {}
        | Action::Video { .. }
        | Action::LireTexte { .. }
        | Action::LireVersion { .. }
        | Action::Rechercher { .. }
        | Action::Historique { .. }
        | Action::Travaux {}
        | Action::ArreterTravail { .. }
        | Action::ExaminerSource { .. }
        | Action::ExaminerDepot { .. }
        | Action::ExaminerFichier { .. }
        | Action::RelireSources {}
        | Action::PreparerLecture { .. }
        | Action::Onde { .. }
        | Action::Analyser { .. }
        | Action::Planche { .. }
        | Action::Bibliotheque {}
        | Action::SonsTrouves { .. }
        | Action::Element { .. }
        | Action::Lecons {}
        | Action::Paroles { .. }
        | Action::LireMontage { .. }
        | Action::LireBruitagesLivres {}
        | Action::LirePolices {}
        | Action::PreparerMontage { .. }
        | Action::OutilEcoute {}
        | Action::Chiffres {}
        | Action::Metricool {}
        | Action::Idees {}
        | Action::Questions {}
        | Action::Automations {}
        | Action::Transformations {}
        | Action::Menage {}
        | Action::ChercherMenage {}
        | Action::PorteIa {}
        | Action::ClaudeCode {}
        | Action::Langue {}
        | Action::Preferences {}
        | Action::Sauvegardes {}
        | Action::Sauvegarder {}
        | Action::Version {}
        // Demander quelque chose à l'utilisateur reste possible quoi qu'il ait refusé, et retirer sa question aussi.
        | Action::PoserQuestion { .. }
        | Action::RetirerQuestions { .. }
        // `siennes_seulement` : une IA annule toujours ses propres gestes.
        | Action::Annuler { .. }
        | Action::Retablir { .. }
        | Action::RevenirA { .. } => Permis,

        Action::CopierDansAtelier { .. }
        | Action::ChangerListes { .. }
        | Action::Classer { .. }
        | Action::Renommer { .. }
        | Action::Designer { .. }
        | Action::CreerVideo { .. }
        | Action::DupliquerVideo { .. }
        | Action::Monter { .. }
        | Action::RetirerMontages { .. }
        | Action::Rattacher { .. }
        | Action::Juger { .. }
        | Action::Vouloir { .. }
        | Action::Destiner { .. } => Case(DroitIa::Videos),

        Action::AjouterRetour { .. }
        | Action::ModifierRetour { .. }
        | Action::EcrireTexte { .. }
        | Action::CreerTexte { .. }
        | Action::EcrireLegende { .. }
        | Action::EcrireLecon { .. }
        | Action::EcrireIdee { .. }
        | Action::CorrigerPhrase { .. }
        | Action::NoterAutomation { .. } => Case(DroitIa::Textes),

        Action::AjouterElements { .. }
        | Action::PrendreSons { .. }
        | Action::RendreSonsTrouves { .. }
        | Action::ModifierElement { .. }
        | Action::AjouterPreuves { .. }
        | Action::ExporterPreuves { .. }
        | Action::AjouterReclamation { .. }
        | Action::ReglerReclamation { .. }
        | Action::ChoisirMusique { .. }
        | Action::ChangerMusique { .. }
        | Action::PoserMusique { .. }
        | Action::FabriquerCouverture { .. }
        | Action::Ecouter { .. }
        | Action::ExporterSousTitres { .. }
        | Action::ChangerMontage { .. }
        | Action::ReprendreMontage { .. }
        | Action::AjouterAuMontage { .. }
        | Action::EcrireSousTitres { .. }
        | Action::ExporterMontage { .. }
        | Action::Transformer { .. } => Case(DroitIa::Fabriquer),

        Action::Planifier { .. }
        | Action::Constater { .. }
        | Action::NoterChiffres { .. }
        | Action::LireMetricool {}
        | Action::RelierPublications { .. }
        | Action::RevoirPublications {}
        | Action::LireFewchat {} => Case(DroitIa::Sorties),

        Action::RetirerVideos { .. }
        | Action::RetirerRetour { .. }
        | Action::RetirerElements { .. }
        | Action::RetirerPreuve { .. }
        | Action::RetirerReclamation { .. }
        | Action::RetirerLecon { .. }
        | Action::RetirerPolice { .. }
        | Action::RetirerChiffres { .. }
        | Action::RetirerIdees { .. }
        | Action::RetirerSonsTrouves { .. }
        | Action::RetirerAutomations { .. } => Case(DroitIa::Retirer),

        Action::Jeter { .. } => Case(DroitIa::Jeter),
        Action::ViderReste { .. } | Action::EffacerModele {} => Case(DroitIa::Vider),
        Action::RevenirASauvegarde { .. } => Case(DroitIa::Sauvegardes),
        // Voir un envoi, c'est en recevoir l'adresse et son jeton.
        Action::Envoi {} | Action::OuvrirEnvoi { .. } | Action::FermerEnvoi {} => Case(DroitIa::Envoi),

        Action::ChoisirAtelier { .. }
        | Action::RetrouverAtelier { .. }
        | Action::DeplacerAtelier { .. }
        | Action::EssayerExemple { .. }
        | Action::QuitterExemple {}
        | Action::AjouterSource { .. }
        | Action::AjouterPolice { .. }
        | Action::RetrouverSource { .. }
        | Action::RetirerSource { .. }
        | Action::ChoisirDossierDesNouvelles { .. } => Case(DroitIa::Dossiers),

        Action::ChangerPreference { .. }
        | Action::ChangerComptes { .. }
        | Action::BrancherClaude { .. }
        | Action::ChangerLangue { .. }
        | Action::OuvrirAuDemarrage { .. }
        | Action::DemanderNotifications {}
        | Action::TelechargerModele { .. }
        | Action::ChoisirModele { .. }
        | Action::ChercherVersions { .. }
        | Action::DemanderVersion {}
        | Action::MettreAJour {} => Case(DroitIa::Reglages),
    }
}
