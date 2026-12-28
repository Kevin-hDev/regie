//! Ce qui attend dans l'atelier, le plus pressé d'abord. Chaque ligne nomme le guide qui dit comment la faire : une IA seule sait par où continuer.
use super::droits;
use super::lectures::{imprevue, manque};
use crate::horloge::instant;
use crate::Regie;
use regie_formats::bornes::METRICOOL_RELU_S;
use regie_formats::{Action, Auteur, Erreur, Etape, EtatFichier, Exigence, GuideIa, Id, LigneChiffres, OrigineAutomation, Question, Reponse, VideoVue};
use regie_langues::LangueAppli;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, SystemTime};

/// Le compte est toujours entier ; la suite se demande une fois celles-ci faites.
const MONTREES: usize = 20;
const QUESTIONS_MONTREES: usize = 20;
const JOUR: Duration = Duration::from_secs(86_400);
/// Avant un jour, une sortie n'a rien à dire. Après un mois, ses chiffres ne bougent presque plus.
const SUIVIE: Duration = Duration::from_secs(30 * 86_400);
const RELEVE_TOUS_LES: Duration = Duration::from_secs(7 * 86_400);
/// Une automation change peu : la relire plus souvent coûterait à l'IA sans rien apprendre.
const AUTOMATION_VERIFIEE_TOUS_LES: Duration = Duration::from_secs(30 * 86_400);

/// Les manques qui se règlent, dans l'ordre où une vidéo se fait. Les retours ont leur ligne à eux.
const MANQUES: [(Exigence, GuideIa); 6] = [
    (Exigence::Script, GuideIa::Avancer),
    (Exigence::Video, GuideIa::Avancer),
    (Exigence::Musique, GuideIa::Finition),
    (Exigence::Couverture, GuideIa::Finition),
    (Exigence::Legende, GuideIa::Finition),
    (Exigence::Controle, GuideIa::Finition),
];

struct Liste<'a> {
    titres: BTreeMap<&'a Id, &'a str>,
    lignes: Vec<Value>,
}

impl<'a> Liste<'a> {
    fn ajouter(&mut self, quoi: &str, guide: GuideIa, videos: impl Iterator<Item = &'a Id>) {
        let ids: Vec<&Id> = videos.collect();
        if ids.is_empty() {
            return;
        }
        let montrees: Vec<Value> = ids.iter().take(MONTREES).map(|id| json!({ "video": id, "titre": self.titres.get(id) })).collect();
        self.lignes.push(json!({ "quoi": quoi, "guide": guide, "combien": ids.len(), "videos": montrees }));
    }

    /// Ce qui ne se rattache à aucune vidéo.
    fn compter(&mut self, quoi: &str, guide: GuideIa, combien: usize) {
        if combien > 0 {
            self.lignes.push(json!({ "quoi": quoi, "guide": guide, "combien": combien }));
        }
    }
}

fn depuis(date: &str, maintenant: SystemTime) -> Option<Duration> {
    maintenant.duration_since(instant(date)?).ok()
}

/// La règle de `sorties.ts` : l'heure est passée, et personne n'a dit si elle est en ligne.
fn a_confirmer(video: &VideoVue, maintenant: SystemTime) -> bool {
    video.sorties.iter().any(|s| s.sortie_le.is_none() && s.prevue_le.as_deref().is_some_and(|le| depuis(le, maintenant).is_some()))
}

/// L'autre règle de `sorties.ts` : tout ce qui était prévu est en ligne, et la vidéo est encore rangée ailleurs.
fn a_classer(video: &VideoVue) -> bool {
    let attend = video.sorties.iter().any(|s| s.sortie_le.is_none() && s.prevue_le.is_some());
    video.etape != Etape::Publiee && !attend && video.sorties.iter().any(|s| s.sortie_le.is_some())
}

/// `suivis` : Metricool vient d'être lu, et ce qu'il a relevé une fois, il le relève seul. Pas de nouveau relevé : les chiffres n'ont pas bougé.
fn a_relever(ligne: &LigneChiffres, suivis: bool, maintenant: SystemTime) -> bool {
    if suivis && ligne.dernier.as_ref().is_some_and(|dernier| dernier.par == Auteur::Metricool) {
        return false;
    }
    let Some(age) = depuis(&ligne.sortie_le, maintenant).filter(|age| *age >= JOUR) else { return false };
    let vieux = |le: &str| depuis(le, maintenant).is_some_and(|depuis| depuis >= RELEVE_TOUS_LES);
    ligne.dernier.as_ref().is_none_or(|dernier| age <= SUIVIE && vieux(&dernier.le))
}

fn question(q: &Question) -> Value {
    json!({ "question": q.id, "texte": q.texte, "video": q.video, "reponse": (!q.attend()).then_some(&q.reponse) })
}

/// Rien pour le français, celui des guides.
fn autre_langue(langue: LangueAppli) -> Option<&'static str> {
    match langue {
        LangueAppli::Fr => None,
        LangueAppli::En => Some("anglais"),
        LangueAppli::Es => Some("espagnol"),
        LangueAppli::It => Some("italien"),
        LangueAppli::Ru => Some("russe"),
        LangueAppli::ZhHant => Some("chinois traditionnel"),
    }
}

pub(super) fn lire(regie: &Regie) -> Result<Value, Erreur> {
    // Ce qu'une IA vient de déposer dans un dossier y est déjà.
    regie.relire_seule();
    let Reponse::Videos(videos) = regie.agir(Action::Videos {})? else { return Err(imprevue()) };
    let Reponse::Chiffres(chiffres) = regie.agir(Action::Chiffres {})? else { return Err(imprevue()) };
    let Reponse::Questions(questions) = regie.agir(Action::Questions {})? else { return Err(imprevue()) };
    let Reponse::Idees(idees) = regie.agir(Action::Idees {})? else { return Err(imprevue()) };
    let Reponse::Automations(automations) = regie.agir(Action::Automations {})? else { return Err(imprevue()) };
    let Reponse::Metricool(metricool) = regie.agir(Action::Metricool {})? else { return Err(imprevue()) };
    let maintenant = SystemTime::now();
    let mut liste = Liste { titres: videos.iter().map(|v| (&v.id, v.titre.as_str())).collect(), lignes: Vec::new() };
    // En tête : relu, il règle seul une partie de la suite, comme les sorties à confirmer.
    let vieux = metricool.lu_le.as_deref().is_none_or(|le| depuis(le, maintenant).is_some_and(|age| age.as_secs() >= METRICOOL_RELU_S));
    liste.compter("Metricool à relire", GuideIa::Chiffres, usize::from(metricool.connecte && vieux));
    // Sans proposition, la vidéo n'est sans doute pas dans Régie : le guide en parle, rien n'attend.
    liste.compter("Publications de Metricool à relier à leur vidéo", GuideIa::Chiffres, metricool.a_relier.iter().filter(|p| p.video.is_some()).count());
    liste.compter("Publications que Metricool n'a pas pu publier", GuideIa::Chiffres, metricool.pas_parties.len());
    let mut qui = |quoi: &str, guide: GuideIa, garder: &dyn Fn(&VideoVue) -> bool| liste.ajouter(quoi, guide, videos.iter().filter(|v| garder(v)).map(|v| &v.id));

    qui("Retours de l'utilisateur à traiter", GuideIa::Avancer, &|v| v.retours_ouverts > 0 && !matches!(v.etape, Etape::Publiee | Etape::Abandonnee));
    qui("Sorties dont l'heure est passée : en ligne ou pas ?", GuideIa::Sorties, &|v| a_confirmer(v, maintenant));
    qui("Vidéos sorties, à ranger dans « En ligne »", GuideIa::Sorties, &a_classer);
    qui("Vidéos à trier", GuideIa::Ranger, &|v| v.etape == Etape::ATrier);
    qui("Vidéos dont le fichier a disparu ou changé de place", GuideIa::Ranger, &|v| v.fichier == EtatFichier::Introuvable);
    for (exigence, guide) in MANQUES {
        qui(manque(exigence), guide, &|v| v.manque.iter().any(|m| m.maintenant && m.quoi == exigence));
    }
    // Une vidéo a une ligne par réseau, rangées par date de sortie.
    let mut vues = HashSet::new();
    let a_lire = chiffres.iter().filter(|l| a_relever(l, metricool.connecte && !vieux, maintenant)).map(|l| &l.video).filter(|video| vues.insert(*video));
    liste.ajouter("Chiffres à relever", GuideIa::Chiffres, a_lire);
    liste.compter("Idées et accroches encore sans vidéo", GuideIa::Idees, idees.iter().filter(|i| i.videos.is_empty()).count());
    // Celles que Régie lit elle-même se tiennent à jour sans l'IA.
    let vieilles = automations.liste.iter().filter(|a| matches!(&a.origine, OrigineAutomation::Notee { le, .. } if depuis(le, maintenant).is_some_and(|age| age >= AUTOMATION_VERIFIEE_TOUS_LES))).count();
    liste.compter("Automations à vérifier dans leur outil", GuideIa::Automations, vieilles);

    let (attendent, repondues): (Vec<&Question>, Vec<&Question>) = questions.iter().partition(|q| q.attend());
    let montrer = |questions: &[&Question]| questions.iter().take(QUESTIONS_MONTREES).map(|q| question(q)).collect::<Vec<_>>();
    let mut lu = json!({ "reponses_de_l_utilisateur": montrer(&repondues), "questions_en_attente": montrer(&attendent), "a_faire": liste.lignes });
    let refus: Vec<_> = regie.etat()?.reglages.preferences.refus_ia.iter().map(|droit| droits::nom(*droit)).collect();
    if !refus.is_empty() {
        lu["l_utilisateur_ne_te_laisse_pas"] = json!(refus);
    }
    if let Some(langue) = autre_langue(regie_langues::courante()) {
        lu["langue_de_l_utilisateur"] = json!(format!("L'utilisateur lit Régie en {langue} : écris-lui dans cette langue. Les guides nomment les pages et les boutons en français ; il les voit traduits."));
    }
    Ok(lu)
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::horloge::{date, millis};
    use regie_formats::{Chiffres, Releve, Reseau};

    #[test]
    fn metricool_releve_seul_ce_qu_il_a_deja_releve() {
        let il_y_a = |jours: u64| date(millis() - jours * 86_400_000);
        let id = Id::try_from("a1".to_owned()).unwrap();
        let ligne = |par| LigneChiffres { video: id.clone(), reseau: Reseau::Tiktok, sortie_le: il_y_a(20), dernier: Some(Releve { id: id.clone(), le: il_y_a(10), chiffres: Chiffres::default(), par }), chiffres: Chiffres::default(), releves: 1 };
        let maintenant = SystemTime::now();
        assert!(!a_relever(&ligne(Auteur::Metricool), true, maintenant));
        assert!(a_relever(&ligne(Auteur::Metricool), false, maintenant), "déconnecté, ou pas relu : c'est à l'IA");
        assert!(a_relever(&ligne(Auteur::Ia), true, maintenant), "Metricool ne lit pas tous les réseaux");
    }
}
