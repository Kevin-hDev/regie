//! Ce que Régie accepte de la page pendant un export, et ce qu'on lui refuse pendant ce temps.
use super::export_page::{dessin, FINI};
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::programmes;
use crate::montages::export::statut_de_l_envoi;
use regie_formats::bornes::{ENVOI_OCTETS, PANNE_CARACTERES};
use regie_formats::{CodeErreur, EtatTravail};

/// Un export qui attend ses images.
fn commence(secours: bool) -> (Atelier, Id) {
    let atelier = Atelier::a_exporter(programmes());
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, secours);
    (atelier, travail)
}

fn statut(atelier: &Atelier, travail: &str, place: u64, image: u32, octets: &[u8]) -> u16 {
    statut_de_l_envoi(&atelier.scene.banc.regie.recevoir_export(travail, place, image, octets))
}

fn arreter(atelier: &Atelier, travail: &Id) {
    atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
    assert!(matches!(atelier.scene.banc.fin(travail), EtatTravail::Arrete));
}

#[test]
fn un_morceau_ne_va_qu_a_sa_place_dans_le_bon_export() {
    let (atelier, travail) = commence(false);
    let envoyer = |place: u64, image: u32, octets: &[u8]| statut(&atelier, travail.as_str(), place, image, octets);
    let recu = || fs::read(atelier.scene.banc.chemin(&format!("ordi/exports/{travail}/image-1.mp4"))).unwrap();
    assert_eq!((envoyer(0, 1, b"semis"), envoyer(5, 2, b" et pots"), recu()), (204, 204, b"semis et pots".to_vec()));
    // Le début se réécrit quand la page a fini ; un morceau peut en recouvrir un autre.
    assert_eq!((envoyer(0, 3, b"SEMIS"), recu()), (204, b"SEMIS et pots".to_vec()));
    // Un trou, un rang après la dernière image, un morceau trop gros, une place au bout des nombres ou du fichier : rien ne s'écrit.
    let gros = vec![0; ENVOI_OCTETS + 1];
    for refuse in [envoyer(14, 3, b"x"), envoyer(0, 91, b"x"), envoyer(0, 91, b""), envoyer(0, 3, &gros), envoyer(u64::MAX, 3, b"x"), envoyer(5 << 30, 3, b"x")] {
        assert_eq!(refuse, 413);
    }
    // Jamais un chemin, ni un autre travail que celui-ci.
    for inconnu in ["", "..", "../../film", "image-1.mp4", "inconnu", &format!("{travail}/")] {
        assert_eq!(statut(&atelier, inconnu, 0, 1, b"x"), 404, "{inconnu}");
    }
    assert_eq!(recu(), b"SEMIS et pots");
    // Vide, il dit que la page est là, et n'écrit rien.
    assert_eq!((envoyer(13, 90, b""), recu().len()), (204, 13));

    arreter(&atelier, &travail);
    assert_eq!(envoyer(0, 1, b"x"), 404);
    for refus in [atelier.commencer(&travail, false).map(drop), atelier.finir(&travail, 90, None).map(drop)] {
        assert_eq!(refus.unwrap_err().code, CodeErreur::Introuvable);
    }
}

/// Le fichier reçu ne grossit pas sans fin, même morceau après morceau.
#[test]
fn la_page_ne_peut_pas_remplir_le_disque() {
    let (atelier, travail) = commence(false);
    let morceau = vec![0; ENVOI_OCTETS];
    let recus = (0..64).take_while(|i| statut(&atelier, travail.as_str(), i * ENVOI_OCTETS as u64, 1, &morceau) == 204).count();
    // 4 Mbit/s pendant trois secondes, un cinquième de plus, et la marge.
    assert_eq!(recus, (1_800_000 + (64 << 20)) / ENVOI_OCTETS);
    arreter(&atelier, &travail);
    assert_eq!(atelier.restes(), Vec::<String>::new());
}

#[test]
fn en_secours_les_images_arrivent_entieres_et_dans_l_ordre() {
    let (atelier, travail) = commence(true);
    let entiere = vec![128; 720 * 1280 * 3 / 2];
    let envoyer = |image: u32, octets: &[u8]| statut(&atelier, travail.as_str(), 0, image, octets);
    assert_eq!([envoyer(1, &entiere), envoyer(0, &entiere[1..]), envoyer(0, &[&entiere[..], b"x"].concat())], [413; 3]);
    assert_eq!([envoyer(0, &entiere), envoyer(0, &entiere), envoyer(2, &entiere), envoyer(1, &entiere)], [204, 413, 413, 204]);
    // Deux images ne font pas une vidéo de quatre-vingt-dix.
    atelier.finir(&travail, 90, None).unwrap();
    assert!(matches!(atelier.scene.banc.fin(&travail), EtatTravail::Echec { message } if message.starts_with("La vidéo n'a pas pu être dessinée")));
    assert_eq!(atelier.restes(), Vec::<String>::new());
}

/// Un fichier sain, une page rechargée en route : tout repart, et rien du premier essai n'entre dans le second.
#[test]
fn une_page_rechargee_repart_de_la_premiere_image() {
    let (atelier, travail) = commence(false);
    atelier.envoyer(&travail, 0, 60, &vec![7; 900_000]).unwrap();
    atelier.a_dessiner(&travail, false);
    let recus: Vec<_> = fs::read_dir(atelier.scene.banc.chemin(&format!("ordi/exports/{travail}"))).unwrap().map(|e| e.unwrap()).map(|e| (e.file_name(), e.metadata().unwrap().len())).collect();
    assert_eq!(recus, [("image-2.mp4".into(), 0)]);
    atelier.tout_envoyer(&travail, &dessin(90), 90);
    atelier.finir(&travail, 90, None).unwrap();
    assert_eq!(atelier.scene.banc.fin(&travail), FINI);
    assert_eq!(atelier.restes(), ["jardin-finale.mp4"]);
}

#[test]
fn pendant_un_export_ce_qui_le_casserait_attend() {
    let atelier = Atelier::a_exporter(programmes());
    let banc = &atelier.scene.banc;
    let langue = |code: &str| banc.agir(json!({ "type": "changer_langue", "langue": code })).map(drop);
    let vider = || banc.agir(json!({ "type": "vider_reste", "reste": "copies" })).map(drop);
    let refuse = |resultat: Result<(), Erreur>, code: CodeErreur, phrase: &str| {
        let refus = resultat.unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (code, phrase));
    };
    let travail = atelier.exporter("jardin").unwrap();
    refuse(atelier.exporter("jardin").map(drop), CodeErreur::Occupe, "Un export est déjà en cours. Attends la fin, ou arrête-le.");
    atelier.a_dessiner(&travail, false);
    refuse(atelier.exporter("verger").map(drop), CodeErreur::Occupe, "Un export est déjà en cours. Attends la fin, ou arrête-le.");
    refuse(langue("en"), CodeErreur::Occupe, "Un export est en cours. Change la langue quand il sera fini.");
    refuse(vider(), CodeErreur::ChangeAilleurs, "Un export ou une préparation est en cours. Attends la fin, puis recommence.");
    let lieu = banc.autoriser("perso");
    refuse(banc.agir(json!({ "type": "deplacer_atelier", "lieu": lieu })).map(drop), CodeErreur::Occupe, "Un travail est en cours dans le dossier de Régie. Attends qu'il finisse, ou arrête-le, puis recommence.");
    arreter(&atelier, &travail);
    // Arrêté, il ne retient plus rien. La même langue : aucun écran ne se recharge, rien à refuser.
    vider().unwrap();
    langue("fr").unwrap();
    assert_eq!(atelier.mener("jardin", 90), FINI);
}

#[test]
fn ce_qui_ne_peut_pas_s_exporter_se_dit_avant_de_lancer() {
    let scene = Scene::nue();
    let demande = |video: &Id, nom: &str, images: u32| json!({ "type": "exporter_montage", "video": video, "nom": nom, "taille": "720p", "images_par_s": images, "qualite": "legere" });
    let refus = |banc: &Banc, demande: Value| banc.agir(demande).map(drop).unwrap_err();
    assert_eq!(refus(&scene.banc, demande(&scene.id, "jardin", 30)).code, CodeErreur::ProgrammeAbsent);

    let atelier = Atelier::a_exporter(programmes());
    let (banc, id) = (&atelier.scene.banc, &atelier.scene.id);
    for (nom, images) in [("jardin", 29), ("", 30)] {
        assert_eq!(refus(banc, demande(id, nom, images)).code, CodeErreur::DemandeInvalide, "{nom} {images}");
    }
    let montage = atelier.scene.montage();
    let tout = montage.plans.iter().map(|p| json!({ "quoi": "retirer_plan", "id": p.id })).chain(montage.sons().map(|s| json!({ "quoi": "retirer_son", "id": s.id })));
    let tout: Vec<Value> = tout.chain(montage.dessus.iter().map(|d| json!({ "quoi": "retirer_dessus", "id": d.id }))).collect();
    fs::rename(atelier.place("film.mp4"), banc.chemin("ailleurs.mp4")).unwrap();
    assert_eq!(refus(banc, demande(id, "jardin", 30)).message, "Il manque « film.mp4 ». Retrouve-le dans le montage, puis exporte.");
    fs::rename(banc.chemin("ailleurs.mp4"), atelier.place("film.mp4")).unwrap();
    atelier.scene.changer("retirer", json!(tout)).unwrap();
    assert_eq!(refus(banc, demande(id, "jardin", 30)).message, "Ajoute une image, une vidéo ou un son avant d'exporter.");
    assert_eq!((banc.travaux().iter().filter(|t| t.genre == regie_formats::GenreTravail::Export).count(), atelier.restes().len()), (0, 0));
}

/// Ce que la page dit de sa panne va dans les traces, et nulle part ailleurs.
#[test]
fn la_panne_de_la_page_se_note_sans_se_montrer() {
    let (atelier, travail) = commence(false);
    let trop = "x".repeat(PANNE_CARACTERES + 1);
    assert_eq!(atelier.finir(&travail, 3, Some(&trop)).unwrap_err().code, CodeErreur::DemandeInvalide);
    atelier.tout_envoyer(&travail, &dessin(90), 90);
    atelier.finir(&travail, 90, Some("EncodingError: arrosoir")).unwrap();
    let EtatTravail::Echec { message } = atelier.scene.banc.fin(&travail) else { unreachable!() };
    assert_eq!(message, "La vidéo n'a pas pu être dessinée jusqu'au bout. Recommence, ou choisis une taille plus petite.");
    let traces = atelier.scene.banc.photo("ordi").into_keys().filter(|p| p.extension().is_some_and(|e| e == "jsonl")).any(|p| fs::read_to_string(p).unwrap().contains("EncodingError: arrosoir"));
    assert!(traces);
    assert_eq!(atelier.restes(), Vec::<String>::new());
}
