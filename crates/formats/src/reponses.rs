use crate::*;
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
    EssayerExemple(AtelierVu),
    QuitterExemple(Demarrage),
    ExaminerSource(Proposition),
    AjouterSource(Bilan),
    RetrouverSource(Bilan),
    RetirerSource(Fait),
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

    Bibliotheque(Vec<ElementVu>),
    Element(Box<ElementDetail>),
    AjouterElements(AjoutElements),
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

    ArreterTravail(Fait),
    /// L'action annulée.
    Annuler(ActionPassee),
    /// L'action refaite.
    Retablir(ActionPassee),
    RevenirA(Fait),
}
