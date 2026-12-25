//! Ce que l'atelier d'exemple montre du contrôle.
use super::*;
use crate::essais::fabrique::attendre;

/// Le contrôle a de quoi montrer : un compte, une erreur à regarder, des points à régler, et une vidéo prête.
#[test]
fn l_exemple_montre_un_controle_a_finir_et_une_video_prete() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir_avec(banc.dossier.path(), "ordi", programmes()), dossier: banc.dossier };
    banc.demarrage();
    let mesuree = |titre: &str| attendre("la mesure", || banc.detail(titre).controle.filter(|c| c.analyse != EtatAnalyse::EnCours));
    let controle = mesuree("Tomates cerises en pot");
    let a_finir: Vec<Sujet> = restent(&controle).into_iter().map(|(sujet, _)| sujet).collect();
    let Reponse::Lecons(lecons) = banc.ok(json!({ "type": "lecons" })) else { unreachable!() };
    assert_eq!((lecons.len(), lecons[0].exemple.as_deref(), lecons[0].revenue_dans.len()), (1, Some("Tomates cerises en pot"), 0));
    // Sa musique est déjà dedans, sans qu'on sache laquelle.
    assert_eq!(a_finir, [Sujet::Volume, Sujet::Musique, Sujet::Zones, Sujet::Retours, Sujet::Lecon { lecon: lecons[0].lecon.id.clone() }]);
    assert!(controle.analyse == EtatAnalyse::Faite && controle.reseaux.len() == 2 && banc.historique().is_empty());

    let prete = mesuree("Radis en 25 jours");
    compte_juste(&prete);
    assert_eq!(restent(&prete), []);
    // Son texte du bas est bien sous les boutons : il est laissé tel quel, et la raison se lit.
    let zones = prete.points.iter().find(|p| p.sujet == Sujet::Zones).unwrap();
    assert!(zones.etat == EtatPoint::Ecarte && zones.decision.as_ref().is_some_and(|d| d.raison.is_some()), "{zones:?}");
}
