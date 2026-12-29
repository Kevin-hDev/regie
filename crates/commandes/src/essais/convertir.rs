//! Un atelier d'avant le 26 décembre 2026, ouvert par la Régie d'aujourd'hui : rien ne se perd, rien ne s'écrase, même coupé.
use super::*;
use crate::atelier::{DONNEES, MES_VIDEOS};
use crate::ecriture::coupure;
use regie_formats::{CodeErreur, Demarrage};

const NEUF: [&str; 3] = ["Bibliothèque", "Données de Régie", "Mes vidéos"];

/// Deux musiques, une image, trois vidéos, un script modifié et un historique, rangés comme avant.
pub(super) fn ancien() -> (Banc, Vec<Id>) {
    let banc = Banc::pret();
    banc.poser("sons/air 3.wav", collection::son(3), 1);
    let elements = vec![banc.musique(1), banc.musique(2), banc.ajouter_elements("bruitage", &["sons/air 3.wav"]).ajoutes.remove(0)];
    banc.poser_fiches(3);
    banc.regie.fermer();
    let regie = banc.chemin("Regie");
    for (id, element) in banc.elements() {
        let rayon = if element.rayon == regie_formats::Rayon::Bruitage { "Bruitages" } else { "Musiques" };
        let dossier = regie.join(DONNEES).join("bibliotheque").join(id.as_str());
        fs::create_dir_all(&dossier).unwrap();
        fs::rename(regie.join("Bibliothèque").join(rayon).join(&element.fichier), dossier.join(&element.fichier)).unwrap();
    }
    for entree in fs::read_dir(regie.join(DONNEES)).unwrap().map(Result::unwrap) {
        fs::rename(entree.path(), regie.join(entree.file_name())).unwrap();
    }
    fs::remove_dir(regie.join(DONNEES)).unwrap();
    fs::remove_dir(regie.join(MES_VIDEOS)).unwrap();
    fs::remove_dir_all(regie.join("Bibliothèque")).unwrap();
    // Ce que l'ancienne Régie copiait, et ce que l'utilisateur a pu poser là.
    banc.poser("Regie/Videos/film.mp4", "film", 1);
    banc.poser("Regie/Projets/Le lac/script.txt", "script", 1);
    banc.poser("Regie/à moi.txt", "à moi", 1);
    (banc, elements)
}

fn noms(dossier: &Path) -> Vec<String> {
    let mut noms: Vec<String> = fs::read_dir(dossier).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    noms.sort();
    noms
}

/// Chaque contenu du dossier, sans son emplacement, sauf ce qu'une ouverture réécrit elle-même.
fn contenus(banc: &Banc) -> Vec<String> {
    let mut contenus: Vec<String> = banc.photo("Regie").into_iter().filter(|(c, _)| !c.ends_with(".verrou")).map(|(_, contenu)| contenu).collect();
    contenus.sort();
    contenus
}

fn tout_est_la(banc: &Banc, elements: &[Id], pas: u32) {
    assert_eq!((banc.videos().len(), banc.historique().len()), (3, 4), "pas {pas}");
    let vus = banc.bibliotheque();
    assert!(vus.len() == 3 && vus.iter().all(|v| v.adresse.is_some()), "un son introuvable au pas {pas}");
    assert!(elements.iter().all(|id| banc.elements().contains_key(id)), "pas {pas}");
}

#[test]
fn l_ancien_rangement_devient_le_nouveau_sans_rien_perdre() {
    let (mut banc, elements) = ancien();
    let avant = contenus(&banc);
    banc.relancer();
    tout_est_la(&banc, &elements, 0);
    assert_eq!(contenus(&banc), avant);
    let regie = banc.chemin("Regie");
    assert_eq!(noms(&regie), ["Bibliothèque", "Données de Régie", "Mes vidéos", "Projets", "Videos", "à moi.txt"]);
    assert_eq!(noms(&regie.join("Bibliothèque")), ["Bruitages", "Images", "Musiques", "Voix"]);
    assert_eq!((noms(&regie.join("Bibliothèque/Musiques")), noms(&regie.join("Bibliothèque/Bruitages"))), (vec!["air 1.wav".into(), "air 2.wav".into()], vec!["air 3.wav".into()]));
    assert_eq!(banc.dossiers_d_elements(), 0);
    // Une seconde ouverture ne déplace plus rien.
    let place = banc.photo("Regie");
    banc.relancer();
    assert_eq!(banc.photo("Regie"), place);
}

/// Coupée n'importe où, l'ouverture suivante finit ; et tant qu'elle n'a pas fini, `atelier.json` dit toujours où en est le dossier.
#[test]
fn coupee_a_chaque_pas_la_conversion_se_finit_a_l_ouverture_suivante() {
    let mut coupes = 0;
    for pas in 0..200 {
        let (mut banc, elements) = ancien();
        let avant = contenus(&banc);
        coupure::apres(Some(pas));
        let coupee = ouvrir(banc.dossier.path(), "ordi").agir(action(json!({ "type": "demarrage" })));
        coupure::apres(None);
        let ou = [banc.chemin("Regie/atelier.json"), banc.chemin("Regie/Données de Régie/atelier.json")];
        assert_eq!(ou.iter().filter(|c| c.is_file()).count(), 1, "pas {pas}");
        banc.relancer();
        tout_est_la(&banc, &elements, pas);
        assert_eq!((contenus(&banc), ou[0].exists()), (avant, false), "pas {pas}");
        assert!(NEUF.iter().all(|nom| banc.chemin("Regie").join(nom).is_dir()), "pas {pas}");
        if matches!(coupee, Ok(Reponse::Demarrage(Demarrage { atelier: Some(_), .. }))) {
            break;
        }
        coupes += 1;
    }
    assert!((10..200).contains(&coupes), "{coupes} coupures");
}

/// Des fichiers de l'utilisateur portent déjà les noms voulus : ils restent, et chaque son garde le sien.
#[test]
fn un_nom_deja_pris_n_est_jamais_ecrase() {
    let (mut banc, elements) = ancien();
    banc.poser("Regie/Bibliothèque/Musiques/air 1.wav", "à moi", 1);
    let avant = contenus(&banc);
    banc.relancer();
    tout_est_la(&banc, &elements, 0);
    assert_eq!(contenus(&banc), avant);
    assert_eq!(fs::read_to_string(banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav")).unwrap(), "à moi");
}

/// L'ancien rangement laissait deux sons porter le même nom, chacun dans son dossier. Même taille : seul leur contenu les distingue.
#[test]
fn deux_sons_du_meme_nom_et_de_la_meme_taille_ne_se_confondent_pas() {
    let (mut banc, elements) = ancien();
    let ancienne = |id: &Id| banc.chemin("Regie/bibliotheque").join(id.as_str());
    fs::rename(ancienne(&elements[1]).join("air 2.wav"), ancienne(&elements[1]).join("air 1.wav")).unwrap();
    let fiche = banc.chemin("Regie/bibliotheque").join(format!("{}.json", elements[1]));
    fs::write(&fiche, fs::read_to_string(&fiche).unwrap().replace("air 2.wav", "air 1.wav")).unwrap();
    banc.relancer();
    tout_est_la(&banc, &elements, 0);
    let etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier.as_ref().unwrap();
    for (id, numero) in elements.iter().zip(1..) {
        let place = crate::bibliotheque::fichier(&atelier.racine, &atelier.elements.par_id[id]).unwrap();
        assert!(fs::read(place).unwrap() == collection::son(numero), "le son {numero} en donne un autre");
    }
}

/// Un dossier copié à moitié depuis un autre ordinateur : Régie s'arrête avec une phrase, et ne choisit pas entre les deux.
#[test]
fn des_notes_en_double_arretent_tout_sans_rien_deplacer() {
    let (mut banc, elements) = ancien();
    banc.poser("Regie/Données de Régie/fiches/autre.json", "{}", 1);
    let avant = banc.photo("Regie");
    banc.regie = ouvrir(banc.dossier.path(), "ordi");
    let refus = banc.agir(json!({ "type": "choisir_atelier", "lieu": banc.autoriser("Regie"), "modele": "video_courte" })).map(|_| ()).unwrap_err();
    assert_eq!(refus.code, CodeErreur::ChangeAilleurs);
    assert!(refus.message.contains("fiches"), "{}", refus.message);
    let apres = banc.photo("Regie").into_iter().filter(|(c, _)| !c.ends_with(".verrou"));
    assert!(apres.eq(avant.into_iter().filter(|(c, _)| !c.ends_with(".verrou"))));
    fs::remove_dir_all(banc.chemin("Regie/Données de Régie/fiches")).unwrap();
    banc.relancer();
    tout_est_la(&banc, &elements, 0);
}

/// Un lien posé à la place d'un dossier attendu : la conversion ne le suit pas et n'emporte rien dehors.
#[cfg(unix)]
#[test]
fn un_lien_n_emmene_pas_la_conversion_dehors() {
    for morceau in ["Données de Régie", "Bibliothèque", "Mes vidéos", "historique"] {
        let (banc, _) = ancien();
        let place = banc.chemin("Regie").join(morceau);
        if place.is_dir() {
            fs::rename(&place, banc.chemin("range")).unwrap();
        }
        fs::create_dir(banc.chemin("dehors")).unwrap();
        std::os::unix::fs::symlink(banc.chemin("dehors"), &place).unwrap();
        let neuve = ouvrir(banc.dossier.path(), "ordi");
        let lieu = neuve.autoriser(&[banc.chemin("Regie")]).unwrap().remove(0);
        let refus = neuve.agir(action(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" })));
        assert_eq!(refus.map(|_| ()).unwrap_err().code, CodeErreur::HorsLimites, "{morceau}");
        assert!(noms(&banc.chemin("dehors")).is_empty(), "{morceau}");
    }
}

/// Ouvrir le dossier depuis un autre ordinateur, qui n'a rien en mémoire.
fn refus_a_l_ouverture(banc: &Banc) -> regie_formats::Erreur {
    let neuve = ouvrir(banc.dossier.path(), "ordi");
    let lieu = neuve.autoriser(&[banc.chemin("Regie")]).unwrap().remove(0);
    neuve.agir(action(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }))).map(drop).unwrap_err()
}

/// Un `atelier.json` abîmé, ou celui d'un autre logiciel : rien n'a bougé, et la sauvegarde remise en place suffit.
#[test]
fn un_fichier_principal_abime_se_refuse_avant_de_rien_deplacer() {
    let (mut banc, elements) = ancien();
    let principal = banc.chemin("Regie/atelier.json");
    let sauvegarde = fs::read(&principal).unwrap();
    for abime in ["{ tronqué", r#"{ "name": "un autre logiciel" }"#] {
        fs::write(&principal, abime).unwrap();
        let avant = banc.photo("Regie");
        assert_eq!(refus_a_l_ouverture(&banc).code, CodeErreur::FichierIllisible, "{abime}");
        assert_eq!(banc.photo("Regie"), avant, "{abime}");
        assert!(!banc.chemin("Regie").join(DONNEES).exists(), "{abime}");
    }
    fs::write(&principal, sauvegarde).unwrap();
    banc.relancer();
    tout_est_la(&banc, &elements, 0);
}

/// Une sauvegarde remise en haut d'un dossier déjà converti : Régie le dit, au lieu de l'ignorer.
#[test]
fn une_sauvegarde_remise_en_haut_ne_passe_pas_inapercue() {
    let banc = Banc::pret();
    banc.poser_fiches(1);
    banc.regie.fermer();
    fs::copy(banc.chemin("Regie/Données de Régie/atelier.json"), banc.chemin("Regie/atelier.json")).unwrap();
    let refus = refus_a_l_ouverture(&banc);
    assert!(refus.code == CodeErreur::ChangeAilleurs && refus.message.contains("« atelier.json » y est déjà en double"), "{refus:?}");
}

/// Une place prise par un fichier de l'utilisateur : elle est nommée, et rien n'a encore bougé.
#[test]
fn une_place_deja_prise_se_nomme_avant_de_rien_deplacer() {
    for (pris, nom) in [("Mes vidéos", "Mes vidéos"), ("Bibliothèque", "Bibliothèque"), ("Bibliothèque/Images", "Images")] {
        let (mut banc, elements) = ancien();
        banc.poser(&format!("Regie/{pris}"), "à moi", 1);
        let refus = refus_a_l_ouverture(&banc);
        assert!(refus.code == CodeErreur::HorsLimites && refus.message.contains(&format!("« {nom} »")), "{refus:?}");
        assert!(banc.chemin("Regie/atelier.json").is_file() && banc.chemin("Regie/fiches").is_dir(), "{pris}");
        fs::remove_file(banc.chemin(&format!("Regie/{pris}"))).unwrap();
        banc.relancer();
        tout_est_la(&banc, &elements, 0);
    }
}

/// « Données de Régie » choisi par erreur : c'est le dossier qui le contient qui s'ouvre.
#[test]
fn choisir_le_dossier_des_notes_ouvre_l_atelier_qui_le_contient() {
    let banc = Banc::pret();
    banc.poser_fiches(2);
    banc.ok(json!({ "type": "choisir_atelier", "lieu": banc.autoriser("Regie/Données de Régie"), "modele": "video_courte" }));
    assert_eq!(banc.videos().len(), 2);
    assert_eq!(noms(&banc.chemin("Regie")), NEUF);
    assert!(!banc.chemin("Regie/Données de Régie/Données de Régie").exists());
}

/// Un atelier neuf montre tout de suite où ranger quoi.
#[test]
fn un_atelier_neuf_a_tout_son_rangement() {
    let banc = Banc::pret();
    assert_eq!(noms(&banc.chemin("Regie")), NEUF);
    assert_eq!(noms(&banc.chemin("Regie/Bibliothèque")), ["Bruitages", "Images", "Musiques", "Voix"]);
    assert!(noms(&banc.chemin("Regie/Mes vidéos")).is_empty());
}
