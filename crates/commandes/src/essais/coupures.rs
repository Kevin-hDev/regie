//! Point 4 : une coupure à chaque pas durable d'une écriture, puis la réouverture.
use super::*;
use crate::ecriture::coupure;

/// Tous les fichiers de l'atelier sont entiers.
fn tout_se_lit(banc: &Banc) {
    for entree in walkdir::WalkDir::new(banc.chemin("Regie")) {
        let chemin = entree.unwrap().into_path();
        if chemin.extension().is_some_and(|e| e == "json") {
            assert!(serde_json::from_slice::<Value>(&fs::read(&chemin).unwrap()).is_ok(), "{chemin:?}");
        }
    }
}

/// Coupe au pas 0, puis 1, puis 2… jusqu'à ce que la demande passe. `etat` doit rendre l'ancien ou le neuf.
pub(super) fn couper<T: PartialEq + std::fmt::Debug>(preparer: impl Fn() -> (Banc, Value), etat: impl Fn(&Banc) -> T, verifier: impl Fn(&Banc, bool)) -> u32 {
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
    let mut lues: Vec<Fiche> = crate::fiches::charger(&banc.chemin("Regie/Données de Régie")).unwrap().par_id.into_values().collect();
    lues.sort_by(|a, b| a.titre.cmp(&b.titre));
    assert_eq!(lues.len(), 3, "une fiche perdue");
    lues.into_iter().map(|f| f.etape).collect()
}

fn entrees(banc: &Banc) -> usize {
    fs::read_dir(banc.chemin("Regie/Données de Régie/historique")).unwrap().count()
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
    couper(preparer, titres, |banc, fait| assert_eq!((entrees(banc), super::historique::dernier(banc).annulee), (2, fait)));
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

fn intentions(banc: &Banc) -> Vec<PathBuf> {
    fs::read_dir(banc.chemin("ordi")).unwrap().map(|e| e.unwrap().path()).filter(|p| crate::historique::est_une_intention(&p.file_name().unwrap().to_string_lossy())).collect()
}

/// Le disque refuse un instant, puis répond de nouveau : Régie n'a pas été relancée entre-temps.
#[test]
fn une_action_coupee_se_finit_avant_que_la_suivante_compte_dessus() {
    let mut finies_apres = 0;
    for pas in 0..30 {
        let banc = Banc::pret();
        let ids = banc.poser_fiches(2);
        coupure::apres(Some(pas));
        let premiere = banc.agir(json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } }));
        coupure::apres(None);
        let en_suspens = !intentions(&banc).is_empty();
        finies_apres += u32::from(en_suspens);
        banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": "Neuf" }));
        let (a, b) = (banc.fiche(&ids[0]), banc.fiche(&ids[1]));
        let voulue = if premiere.is_ok() || en_suspens { Etape::Publiee } else { Etape::ATrier };
        assert_eq!((&a.etape, &b.etape, a.titre.as_str()), (&voulue, &voulue, "Neuf"), "coupée au pas {pas}");
        assert!(intentions(&banc).is_empty());
    }
    assert!(finies_apres > 5, "trop peu de coupures en route : {finies_apres}");
}

/// Windows ne laisse pas renommer un dossier dont un fichier est ouvert : l'essai ne peut pas y débrancher le sien.
#[cfg(unix)]
#[test]
fn un_dossier_debranche_ne_perd_pas_l_action_en_suspens() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    // Coupée juste après l'intention, avant les fiches.
    coupure::apres(Some(2));
    assert!(banc.agir(json!({ "type": "classer", "videos": ids, "etape": { "type": "publiee" } })).is_err());
    coupure::apres(None);
    fs::rename(banc.chemin("Regie"), banc.chemin("debranche")).unwrap();
    for demande in [json!({ "type": "renommer", "video": ids[0], "titre": "Neuf" }), json!({ "type": "videos" })] {
        assert_eq!(code(banc.agir(demande)), regie_formats::CodeErreur::Disque);
    }
    assert!(!banc.chemin("Regie").exists(), "un dossier de Régie fantôme");
    fs::rename(banc.chemin("debranche"), banc.chemin("Regie")).unwrap();
    let annonces = banc.ecouter();
    let etapes: Vec<Etape> = banc.videos().into_iter().map(|v| v.etape).collect();
    assert_eq!(etapes, [Etape::Publiee, Etape::Publiee]);
    // Personne n'a rien demandé à cet instant : sans annonce, les autres écrans garderaient l'ancienne étape.
    assert_eq!(annonces.try_recv(), Ok(regie_formats::Evenement::Videos { videos: None }));
}

/// L'intention d'une action déjà faite, restée là parce que son effacement a raté, ne doit pas ramener l'ancienne entrée.
#[test]
fn une_suite_de_frappes_reste_annulable_quand_un_menage_a_rate() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/s.txt"), "avant").unwrap();
    let ecrire = |banc: &Banc, ancien: &[u8], contenu: &str| banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": contenu, "empreinte": crate::reperes::empreinte(ancien) }));
    ecrire(&banc, b"avant", "a");
    let entree = fs::read_dir(banc.chemin(&format!("Regie/Données de Régie/historique/{id}"))).unwrap().map(|e| e.unwrap().path()).max().unwrap();
    let atelier: Value = serde_json::from_slice(&fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap()).unwrap();
    let relatif = format!("historique/{id}/{}", entree.file_name().unwrap().to_str().unwrap());
    let intention = json!({ "version": 1, "ecritures": [{ "fichier": relatif, "avant": null, "apres": fs::read_to_string(&entree).unwrap() }] });
    fs::write(banc.chemin(&format!("ordi/intention-{}.json", atelier["id"].as_str().unwrap())), intention.to_string()).unwrap();
    assert_eq!(intentions(&banc).len(), 1);
    ecrire(&banc, b"a", "ab");
    banc.relancer();
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "avant");
}

#[test]
fn annuler_un_texte_ne_perd_aucune_des_deux_versions() {
    let versions = |banc: &Banc, id: &Id| banc.chemin(&format!("Regie/Données de Régie/textes/{id}/{}", &crate::reperes::empreinte(b"v0/s.txt")[..32]));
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
        let dossier = banc.chemin("Regie/Données de Régie/historique").join(demande["video"].as_str().unwrap());
        fs::create_dir(&dossier).unwrap();
        (0..100).for_each(|i| fs::write(dossier.join(format!("{i:04}.json")), "{}").unwrap());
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
