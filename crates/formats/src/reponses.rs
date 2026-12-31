use crate::*;
use regie_langues::LangueAppli;
use serde::Serialize;
use ts_rs::TS;

/// La réponse porte le nom de l'action. Un essai vérifie que les deux listes sont les mêmes.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", content = "donnees", rename_all = "snake_case")]
#[ts(export)]
pub enum Reponse {
    Demarrage(Demarrage),
    Videos(Vec<VideoVue>),
    Video(Box<VideoDetail>),
    LireTexte(TexteLu),
    LireVersion(String),
    Rechercher(Vec<Trouvaille>),
    Historique(Vec<ActionPassee>),
    Travaux(Vec<Travail>),

    ChoisirAtelier(AtelierVu),
    RetrouverAtelier(AtelierVu),
    DeplacerAtelier(AtelierVu),
    EssayerExemple(AtelierVu),
    QuitterExemple(Demarrage),
    ExaminerSource(Proposition),
    AjouterSource(Bilan),
    RetrouverSource(Bilan),
    RetirerSource(Fait),
    ChoisirDossierDesNouvelles(Fait),
    RelireSources(Bilan),
    ExaminerDepot(Vec<Depot>),
    CopierDansAtelier(Bilan),
    ChangerListes(Fait),

    Classer(Fait),
    Renommer(Fait),
    Designer(Fait),
    RetirerVideos(Fait),

    AjouterRetour(Fait),
    ModifierRetour(Fait),
    RetirerRetour(Fait),

    EcrireTexte(TexteEcrit),
    CreerTexte(FichierVu),

    PreparerLecture(Travail),
    /// `ONDE_BARRES` hauteurs, la plus forte valant 255 ; vide si le fichier n'a pas de son.
    Onde(Vec<u8>),

    Bibliotheque(Vec<ElementVu>),
    Element(Box<ElementDetail>),
    AjouterElements(AjoutElements),
    SonsTrouves(SonsTrouves),
    PrendreSons(AjoutElements),
    RetirerSonsTrouves(Fait),
    RendreSonsTrouves(Fait),
    ModifierElement(Fait),
    RetirerElements(Fait),
    AjouterPreuves(Fait),
    RetirerPreuve(Fait),
    ExporterPreuves(Exporte),
    AjouterReclamation(Fait),
    ReglerReclamation(Fait),
    RetirerReclamation(Fait),

    ChoisirMusique(Fait),
    ChangerMusique(Fait),
    PoserMusique(Travail),
    FabriquerCouverture(Fait),
    EcrireLegende(Fait),

    ChangerComptes(Fait),
    Destiner(Fait),
    Juger(Fait),
    Vouloir(Fait),
    Analyser(Travail),
    Planche(Vec<ImagePlanche>),

    Lecons(Vec<LeconVue>),
    EcrireLecon(Fait),
    RetirerLecon(Fait),

    Paroles(ParolesVues),
    Ecouter(Travail),
    CorrigerPhrase(Fait),
    ExporterSousTitres(Exporte),
    OutilEcoute(OutilEcoute),
    TelechargerModele(Travail),
    ChoisirModele(Travail),
    EffacerModele(Fait),

    Planifier(Fait),
    Constater(Fait),
    NoterChiffres(Fait),
    RetirerChiffres(Fait),
    Chiffres(Vec<LigneChiffres>),

    Metricool(MetricoolVu),
    ConnecterMetricool(MetricoolVu),
    LireMetricool(MetricoolLu),
    OublierMetricool(MetricoolVu),
    RelierPublications(MetricoolLu),
    RevoirPublications(MetricoolVu),

    /// La plus récente d'abord.
    Idees(Vec<IdeeVue>),
    EcrireIdee(Fait),
    RetirerIdees(Fait),
    /// La plus ancienne d'abord.
    Questions(Vec<Question>),
    PoserQuestion(Fait),
    RepondreQuestion(Fait),
    RetirerQuestions(Fait),
    Automations(AutomationsVues),
    NoterAutomation(Fait),
    RetirerAutomations(Fait),
    ConnecterFewchat(AutomationsVues),
    LireFewchat(AutomationsVues),
    OublierFewchat(AutomationsVues),
    Rattacher(Fait),
    CreerVideo(VideoCreee),
    DupliquerVideo(VideoCreee),

    Monter(Fait),
    RetirerMontages(Fait),
    LireMontage(MontageLu),
    ChangerMontage(MontageChange),
    ReprendreMontage(Fait),
    PreparerMontage(Travail),
    AjouterAuMontage(Travail),
    EcrireSousTitres(Travail),
    ExporterMontage(Travail),
    CommencerExport(Box<ExportEnCours>),
    FinirExport(Fait),
    CommencerPrise(PriseEnCours),
    FinirPrise(Travail),
    AbandonnerPrise(Fait),
    /// Rangés par famille.
    LireBruitagesLivres(Vec<BruitageLivre>),
    LirePolices(Vec<PoliceVue>),
    AjouterPolice(PoliceVue),
    RetirerPolice(Fait),

    ExaminerFichier(FichierExamine),
    /// Dans l'ordre des fichiers donnés.
    Transformer(Vec<Travail>),
    Transformations(Vec<Transformation>),

    ChercherMenage(Travail),
    Menage(MenageVu),
    Jeter(Jetes),
    ViderReste(Fait),

    OuvrirEnvoi(EnvoiVu),
    /// null : rien n'est ouvert.
    Envoi(Option<EnvoiVu>),
    FermerEnvoi(Fait),

    PorteIa(PorteIaVue),
    OuvrirPorteIa(PorteIaVue),
    ClaudeCode(ClaudeCode),
    BrancherClaude(ClaudeCode),
    Langue(LangueAppli),
    ChangerLangue(LangueAppli),
    Preferences(PreferencesVues),
    ChangerPreference(PreferencesVues),
    OuvrirAuDemarrage(PreferencesVues),
    DemanderNotifications(PreferencesVues),
    Sauvegardes(SauvegardesVues),
    Sauvegarder(SauvegardesVues),
    RevenirASauvegarde(Demarrage),
    Version(VersionVue),
    ChercherVersions(VersionVue),
    DemanderVersion(VersionVue),
    MettreAJour(Travail),

    ArreterTravail(Fait),
    /// L'action annulée.
    Annuler(ActionPassee),
    /// L'action refaite.
    Retablir(ActionPassee),
    RevenirA(Fait),
}
