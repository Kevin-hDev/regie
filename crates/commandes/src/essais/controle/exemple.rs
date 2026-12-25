//! Ce que l'atelier d'exemple montre du contrôle.
use super::*;
use crate::essais::fabrique::attendre;

/// Le contrôle a de quoi montrer : un compte, une erreur à regarder, et des points à régler.
#[test]
fn l_exemple_montre_un_controle_a_finir() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir_avec(banc.dossier.path(), "ordi", programmes()), dossier: banc.dossier };
    banc.demarrage();
    let controle = attendre("la mesure", || banc.detail("Tomates cerises en pot").controle.filter(|c| c.analyse != EtatAnalyse::EnCours));
    let restent: Vec<Sujet> = controle.points.iter().filter(|p| !matches!(p.etat, EtatPoint::Bon | EtatPoint::Ecarte)).map(|p| p.sujet.clone()).collect();
    let Reponse::Lecons(lecons) = banc.ok(json!({ "type": "lecons" })) else { unreachable!() };
    assert_eq!((lecons.len(), lecons[0].exemple.as_deref(), lecons[0].revenue_dans.len()), (1, Some("Tomates cerises en pot"), 0));
    // Sa musique est déjà dedans, sans qu'on sache laquelle.
    assert_eq!(restent, [Sujet::Volume, Sujet::Musique, Sujet::Zones, Sujet::Retours, Sujet::Lecon { lecon: lecons[0].lecon.id.clone() }]);
    assert!(controle.analyse == EtatAnalyse::Faite && controle.reseaux.len() == 2 && banc.historique().is_empty());
}
