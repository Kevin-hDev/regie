//! Point 4 : une coupure à chaque pas durable d'une écriture, puis la réouverture.
use super::*;
use crate::ecriture::coupure;

/// Tous les fichiers de l'atelier sont entiers.
fn tout_se_lit(banc: &Banc) {
    for dossier in ["Regie", "Regie/fiches", "Regie/historique"] {
        for entree in fs::read_dir(banc.chemin(dossier)).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.extension().is_some_and(|e| e == "json") {
                assert!(serde_json::from_slice::<Value>(&fs::read(&chemin).unwrap()).is_ok(), "{chemin:?}");
            }
        }
    }
}

/// Coupe au pas 0, puis 1, puis 2… jusqu'à ce que la demande passe. `etat` doit rendre l'ancien ou le neuf.
fn couper<T: PartialEq + std::fmt::Debug>(preparer: impl Fn() -> (Banc, Value), etat: impl Fn(&Banc) -> T, verifier: impl Fn(&Banc, bool)) -> u32 {
    let (temoin, demande) = preparer();
    let ancien = etat(&temoin);
    temoin.ok(demande);
    let neuf = etat(&temoin);
    assert_ne!(ancien, neuf);
    for pas in 0..200 {
        let (mut banc, demande) = preparer();
        coupure::apres(Some(pas));
        let resultat = banc.agir(demande);
        coupure::apres(None);
        banc.relancer();
        tout_se_lit(&banc);
        let lu = etat(&banc);
        assert!(lu == ancien || lu == neuf, "à moitié au pas {pas} : {lu:?}");
        verifier(&banc, lu == neuf);
        if resultat.is_ok() {
            assert_eq!(lu, neuf);
            return pas;
        }
    }
    unreachable!("la demande ne passe jamais")
}

fn titres(banc: &Banc) -> Vec<Etape> {
    let mut lues: Vec<Fiche> = crate::fiches::charger(&banc.chemin("Regie")).unwrap().par_id.into_values().collect();
    lues.sort_by(|a, b| a.titre.cmp(&b.titre));
    assert_eq!(lues.len(), 3, "une fiche perdue");
    lues.into_iter().map(|f| f.etape).collect()
}

fn entrees(banc: &Banc) -> usize {
    fs::read_dir(banc.chemin("Regie/historique")).unwrap().count()
}

#[test]
fn classer_tout_ou_rien() {
    let preparer = || {
        let banc = Banc::pret();
        let ids = banc.poser_fiches(3);
        (banc, json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } }))
    };
    // L'entrée d'historique existe si, et seulement si, le changement est fait.
    let pas = couper(preparer, titres, |banc, fait| assert_eq!(entrees(banc), if fait { 2 } else { 1 }));
    assert!(pas >= 8, "trop peu de pas coupés : {pas}");
}

#[test]
fn annuler_tout_ou_rien() {
    let preparer = || {
        let banc = Banc::pret();
        let ids = banc.poser_fiches(3);
        banc.ok(json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } }));
        (banc, json!({ "type": "annuler", "action": null }))
    };
    couper(preparer, titres, |banc, fait| assert_eq!(entrees(banc), if fait { 1 } else { 2 }));
}

#[test]
fn ecrire_un_texte_jamais_a_moitie() {
    let preparer = || {
        let banc = Banc::pret();
        let id = banc.poser_fiches(1).remove(0);
        fs::write(banc.chemin("videos/v0/s.txt"), "ancien texte").unwrap();
        let empreinte = crate::reperes::empreinte(b"ancien texte");
        (banc, json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "nouveau texte, plus long", "empreinte": empreinte }))
    };
    couper(preparer, |banc| fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), |banc, _| {
        assert_eq!(fs::read_dir(banc.chemin("videos/v0")).unwrap().count(), 1);
    });
}

#[test]
fn une_reprise_ne_recouvre_pas_ce_qu_un_autre_a_change() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    // Coupé juste après l'intention, avant la fiche.
    coupure::apres(Some(2));
    assert!(banc.agir(json!({ "type": "renommer", "video": id, "titre": "Ici" })).is_err());
    coupure::apres(None);
    banc.ailleurs(&id, |f| f.titre = "Là-bas".into());
    banc.relancer();
    assert_eq!(banc.fiche(&id).titre, "Là-bas");
}

#[test]
fn annuler_un_texte_ne_perd_aucune_des_deux_versions() {
    let versions = |banc: &Banc, id: &Id| banc.chemin(&format!("Regie/textes/{id}/{}", &crate::reperes::empreinte(b"v0/s.txt")[..32]));
    // Avec 19 plus anciennes, on est au plafond : garder la plus récente en chasse une, et aucune ne doit se perdre.
    for anciennes in [0, 19] {
        let attendus: Vec<String> = (0..anciennes).map(|i| format!("ancien {i}")).chain(["avant".into(), "après".into()]).collect();
        let preparer = || {
            let banc = Banc::pret();
            let id = banc.poser_fiches(1).remove(0);
            fs::write(banc.chemin("videos/v0/s.txt"), "avant").unwrap();
            fs::create_dir_all(versions(&banc, &id)).unwrap();
            (0..anciennes).for_each(|i| fs::write(versions(&banc, &id).join(format!("{i:04}.txt")), format!("ancien {i}")).unwrap());
            banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": crate::reperes::empreinte(b"avant") }));
            (banc, json!({ "type": "annuler", "action": null }))
        };
        couper(preparer, |banc| fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), |banc, _| {
            let gardees = fs::read_dir(versions(banc, &banc.videos()[0].id)).unwrap().map(|e| e.unwrap().path());
            let trouves: Vec<String> = gardees.chain([banc.chemin("videos/v0/s.txt")]).map(|p| fs::read_to_string(p).unwrap()).collect();
            assert!(attendus.iter().all(|a| trouves.contains(a)), "perdu : {trouves:?}");
        });
    }
}

/// Une fiche ne désigne jamais un texte qui n'est plus là.
fn designe(banc: &Banc) -> bool {
    let designe = banc.fiche(&banc.videos()[0].id).pieces.contains_key(&regie_formats::Role::Script);
    assert!(!designe || banc.chemin("videos/v0/notes.txt").is_file(), "la fiche désigne un fichier disparu");
    designe
}

#[test]
fn creer_un_texte_puis_l_annuler_ne_laisse_jamais_une_fiche_sans_son_fichier() {
    let creer = || {
        let banc = Banc::pret();
        let id = banc.poser_fiches(1).remove(0);
        (banc, json!({ "type": "creer_texte", "video": id, "nom": "notes", "role": "script" }))
    };
    let pas = couper(creer, designe, |_, _| {});
    // Au plafond, la plus ancienne action part une fois tout écrit : dire « raté » pour elle ferait effacer le fichier.
    let au_plafond = || {
        let (banc, demande) = creer();
        (0..100).for_each(|i| fs::write(banc.chemin(&format!("Regie/historique/{i:04}.json")), "{}").unwrap());
        (banc, demande)
    };
    assert_eq!(couper(au_plafond, designe, |_, _| {}), pas);
    let annuler = || {
        let (banc, demande) = creer();
        banc.ok(demande);
        (banc, json!({ "type": "annuler", "action": null }))
    };
    couper(annuler, designe, |_, _| {});
}

#[test]
fn ecrire_rend_aussi_le_nom_durable_mais_pas_dans_un_lot() {
    let dossier = tempfile::tempdir().unwrap();
    let fichier = dossier.path().join("a");
    let pas = |ecrire: &dyn Fn()| {
        coupure::apres(Some(100));
        ecrire();
        let faits = (0..100).take_while(|_| crate::ecriture::pas().is_ok()).count();
        coupure::apres(None);
        100 - faits
    };
    let seul = pas(&|| crate::ecriture::ecrire(&fichier, b"neuf").unwrap());
    let du_lot = pas(&|| drop(crate::ecriture::ecrire_du_lot(&fichier, b"neuf").unwrap()));
    assert_eq!((seul, du_lot), (if cfg!(unix) { 3 } else { 2 }, 2));
}

/// Le contenu est en place : dire « raté » ferait recommencer, ou croire perdu, ce qui est écrit.
#[test]
fn un_nom_qui_ne_se_rend_pas_durable_ne_fait_pas_dire_rate() {
    let dossier = tempfile::tempdir().unwrap();
    let fichier = dossier.path().join("a");
    fs::write(&fichier, "ancien").unwrap();
    coupure::apres(Some(2));
    let rendu = crate::ecriture::ecrire(&fichier, b"neuf");
    coupure::apres(None);
    assert!(rendu.is_ok() && fs::read(&fichier).unwrap() == b"neuf", "{rendu:?}");
}

#[test]
fn un_rangement_remis_a_plus_tard_se_lit_dans_le_journal() {
    let preparer = || {
        let banc = Banc::pret();
        let id = banc.poser_fiches(1).remove(0);
        (banc, json!({ "type": "renommer", "video": id, "titre": "neuf" }))
    };
    let rangement = couper(preparer, |banc| banc.videos()[0].titre.clone(), |_, _| {});
    let (banc, demande) = preparer();
    coupure::apres(Some(rangement));
    banc.ok(demande);
    coupure::apres(None);
    let journal = fs::read_to_string(banc.chemin("ordi/journal.jsonl")).unwrap();
    let fin = journal.lines().last().unwrap();
    assert!(fin.contains(r#""evenement":"fin","action":"Renommer""#) && fin.contains("rangement remis StorageFull"), "{fin}");
}
