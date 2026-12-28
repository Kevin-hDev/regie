//! Les bornes, sur des faits inventés : rien ne se lit ni ne se mesure ici.
use super::faits::{Commune, Couverture, Morceau, Vu};
use super::image_et_son::le_meme;
use super::*;
use crate::medias::analyse::{Analyse, Son};
use regie_formats::{Alerte, Compte, CompteType, EtatPose, Fiche, Mesures, Modele, Passage};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

fn id(nom: &str) -> Id {
    Id::try_from(nom.to_owned()).unwrap()
}

fn fiche() -> Fiche {
    let moment = "2026-01-01T00:00:00Z";
    serde_json::from_value(json!({ "version": 1, "id": "v", "revision": 1, "titre": "V", "source": "s", "dossier": "v", "etape": { "type": "a_trier" }, "musique": { "choix": "sans" }, "creee_le": moment, "modifiee_le": moment })).unwrap()
}

fn compte(nom: &str) -> Compte {
    let CompteType { reseaux, son, fige_s, .. } = CompteType::de(Modele::VideoCourte);
    Compte { id: id(nom), nom: nom.into(), reseaux: reseaux.into_iter().filter(|(r, _)| matches!(r, Reseau::Tiktok | Reseau::Instagram)).collect(), autre: String::new(), son, fige_s, heure: None }
}

fn regles(comptes: Vec<Compte>, lecons: Value) -> Regles {
    Regles { comptes, lecons: serde_json::from_value(lecons).unwrap(), elements: BTreeMap::new(), racine: Default::default() }
}

fn lecon(nom: &str, verification: Value) -> Value {
    json!({ "id": nom, "consigne": { "phrase": nom, "verification": verification }, "creee_le": "2026-01-01T00:00:00Z" })
}

fn analyse() -> Analyse {
    let mesures = Mesures { duree_s: 20.0, largeur: Some(1080), hauteur: Some(1920), images_par_s: Some(30.0), codec_video: Some("h264".into()), codec_son: Some("aac".into()) };
    let repere = serde_json::from_value(json!({ "octets": 1, "bouts": "0".repeat(64) })).unwrap();
    Analyse { mesures, repere, son: Some(Son { lufs: -14.0, crete_db: -2.0 }), figes: Vec::new() }
}

/// Une vidéo où tout va, sauf les zones, encore à regarder.
fn faits<'a>(fiche: &'a Fiche, regles: &'a Regles, analyse: Analyse) -> Faits<'a> {
    Faits { fiche, regles, pose: EtatPose::Jamais, vu: Vu::mesure(Arc::new(analyse)), couverture: Couverture::Taille(108, 192), commune: Commune::Texte("Bonjour".into()), morceaux: Vec::new() }
}

/// Les sujets qui restent quand la mesure donne ceci.
fn restent(change: impl FnOnce(&mut Analyse)) -> Vec<Sujet> {
    let mut analyse = analyse();
    change(&mut analyse);
    let (fiche, regles) = (fiche(), regles(vec![compte("a")], json!([])));
    let controle = controler(&faits(&fiche, &regles, analyse));
    controle.points.into_iter().filter(|p| p.etat != EtatPoint::Bon && p.sujet != Sujet::Zones).map(|p| p.sujet).collect()
}

#[test]
fn les_bornes_du_volume_sont_comprises_et_se_comparent_au_dixieme() {
    let son = |lufs, crete_db| restent(|a| a.son = Some(Son { lufs, crete_db }));
    for (lufs, crete_db) in [(-15.0, -1.0), (-15.04, -0.96), (-13.0, -1.04), (-12.96, -60.0)] {
        assert_eq!(son(lufs, crete_db), [], "{lufs} {crete_db}");
    }
    for (lufs, crete_db) in [(-15.06, -2.0), (-12.94, -2.0), (-14.0, -0.94), (-14.0, 0.3)] {
        assert_eq!(son(lufs, crete_db), [Sujet::Volume], "{lufs} {crete_db}");
    }
}

#[test]
fn la_duree_se_compare_a_cinq_centiemes_pres() {
    for (duree_s, attendu) in [(3.0, vec![]), (2.95, vec![]), (2.94, vec![Sujet::Duree]), (600.05, vec![]), (600.06, vec![Sujet::Duree])] {
        assert_eq!(restent(|a| a.mesures.duree_s = duree_s), attendu, "{duree_s}");
    }
}

/// Plus grande, elle sera réduite par le réseau ; plus petite ou d'une autre forme, elle se verra. La couverture suit la vidéo.
#[test]
fn la_forme_se_compare_a_un_centieme_pres() {
    for (largeur, hauteur, attendu) in [
        (2160, 3840, vec![]),
        (1088, 1920, vec![]),
        (1079, 1919, vec![Sujet::Format]),
        (1100, 1920, vec![Sujet::Format, Sujet::Couverture]),
        (1920, 1080, vec![Sujet::Format, Sujet::Couverture]),
    ] {
        assert_eq!(restent(|a| (a.mesures.largeur, a.mesures.hauteur) = (Some(largeur), Some(hauteur))), attendu, "{largeur} × {hauteur}");
    }
    // Les boutons des réseaux ne se posent que sur une vidéo debout.
    let (fiche, regles) = (fiche(), regles(vec![compte("a")], json!([])));
    let couchee = Mesures { largeur: Some(1920), hauteur: Some(1080), ..analyse().mesures };
    assert!(controler(&faits(&fiche, &regles, Analyse { mesures: couchee, ..analyse() })).points.iter().all(|p| p.sujet != Sujet::Zones));
    // Une image dont la taille ne se lit pas ne passe pas pour bonne.
    assert_eq!(restent(|a| (a.mesures.largeur, a.mesures.hauteur) = (None, None)), [Sujet::Format, Sujet::Couverture]);
}

#[test]
fn la_plus_exigeante_des_erreurs_decide_des_passages_figes() {
    let passage = |debut_s, fin_s| Passage { debut_s, fin_s };
    assert!(le_meme(&passage(1.0, 2.0), &passage(1.24, 1.76)) && !le_meme(&passage(1.0, 2.0), &passage(1.25, 2.0)) && !le_meme(&passage(1.0, 2.0), &passage(1.0, 2.25)));
    let regles = regles(vec![compte("a"), compte("b")], json!([lecon("longue", json!({ "type": "fige", "des_s": 2.0 })), lecon("courte", json!({ "type": "fige", "des_s": 1.0 }))]));
    let mut fiche = fiche();
    fiche.controle.compte = Some(id("b"));
    let vus = |fiche: &Fiche, figes: &[Passage]| {
        let faits = faits(fiche, &regles, Analyse { figes: figes.to_vec(), ..analyse() });
        let point = controler(&faits).points.into_iter().find(|p| p.sujet == Sujet::Figes).unwrap();
        (point.constats.len(), point.lecons.len(), revenues(&faits))
    };
    assert_eq!(vus(&fiche, &[passage(0.0, 0.5)]), (0, 2, vec![]));
    // Pile au seuil de l'une : elle seule est revenue.
    assert_eq!(vus(&fiche, &[passage(0.0, 0.5), passage(3.0, 4.0)]), (1, 2, vec![id("courte")]));
    assert_eq!(vus(&fiche, &[passage(3.0, 4.5), passage(6.0, 9.0)]), (2, 2, vec![id("longue"), id("courte")]));
    fiche.controle.voulus = vec![passage(6.1, 9.1)];
    assert_eq!(vus(&fiche, &[passage(3.0, 4.5), passage(6.0, 9.0)]), (1, 2, vec![id("courte")]));
}

#[test]
fn seul_ce_qui_empeche_de_publier_compte_dans_la_musique() {
    let le = String::from("2026-01-01");
    let bloquent = [Alerte::LicenceACompleter, Alerte::Expiree { le: le.clone() }, Alerte::SansPreuve, Alerte::CreditIncomplet, Alerte::NonCommercial, Alerte::ModificationInterdite, Alerte::ReclamationOuverte, Alerte::FichierAbsent];
    let alertes = [vec![Alerte::ExpireBientot { le, jours: 3 }, Alerte::ContentId], bloquent.to_vec()].concat();
    let (mut fiche, regles) = (fiche(), regles(vec![compte("a")], json!([])));
    fiche.musique.choix = regie_formats::ChoixMusique::DejaDedans;
    let calme = id("calme");
    let morceaux = vec![(&calme, Some(Morceau { titre: "Calme".into(), alertes, credit: None }))];
    let controle = controler(&Faits { morceaux, ..faits(&fiche, &regles, analyse()) });
    let trouves: Vec<Constat> = controle.points.into_iter().find(|p| p.sujet == Sujet::Musique).unwrap().constats;
    assert_eq!(trouves, bloquent.map(|alerte| Constat::Morceau { element: id("calme"), titre: "Calme".into(), alerte }));
}

/// La légende d'un réseau remplace la commune, crédits compris ; une commune illisible ne passe pas pour bonne.
#[test]
fn chaque_reseau_lit_sa_legende() {
    let (mut fiche, regles) = (fiche(), regles(vec![compte("a")], json!([])));
    fiche.legendes = [(Reseau::Tiktok, "Le lac\nCalme, par Alba".to_owned()), (Reseau::Instagram, "  ".to_owned())].into();
    let calme = id("calme");
    let points = |commune| {
        let morceaux = vec![(&calme, Some(Morceau { titre: "Calme".into(), alertes: Vec::new(), credit: Some("Calme, par Alba".into()) }))];
        let points = controler(&Faits { commune, morceaux, ..faits(&fiche, &regles, analyse()) }).points;
        [Sujet::Legende, Sujet::Credits].map(|sujet| points.iter().find(|p| p.sujet == sujet).unwrap().constats.clone())
    };
    let sans_credit = Constat::SansCredit { reseau: Reseau::Instagram, credit: "Calme, par Alba".into() };
    assert_eq!(points(Commune::Texte("Bonjour".into())), [vec![], vec![sans_credit.clone()]]);
    assert_eq!(points(Commune::Absente), [vec![Constat::SansLegende { reseau: Reseau::Instagram }], vec![sans_credit]]);
    assert_eq!(points(Commune::Illisible), [vec![Constat::PasMesure], vec![Constat::PasMesure]]);
}
