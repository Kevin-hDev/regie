//! Le dossier de preuve, ouvert par de vrais programmes.
use super::historique::basculer;
use super::*;
use crate::ecriture::coupure;
use regie_formats::CodeErreur;
use std::process::Command;

fn exporter(banc: &Banc, id: &Id, dossier: &str) -> Result<String, Erreur> {
    let lieu = banc.autoriser(dossier);
    match banc.agir(json!({ "type": "exporter_preuves", "element": id, "lieu": lieu }))? {
        Reponse::ExporterPreuves(e) => Ok(e.nom),
        autre => unreachable!("{autre:?}"),
    }
}

/// Le contenu du `.zip`, extrait par `ditto`, celui dont le Finder se sert.
fn ouvrir_zip(banc: &Banc, zip: &str, vers: &str) -> std::collections::BTreeMap<String, String> {
    let (zip, vers) = (banc.chemin(zip), banc.chemin(vers));
    if cfg!(target_os = "macos") {
        let verifie = Command::new("/usr/bin/unzip").arg("-t").arg(&zip).output().unwrap();
        assert!(verifie.status.success(), "{}", String::from_utf8_lossy(&verifie.stdout));
        assert!(Command::new("/usr/bin/ditto").args(["-x", "-k"]).args([&zip, &vers]).status().unwrap().success());
    } else {
        assert!(Command::new("tar").arg("-xf").arg(&zip).arg("-C").arg(&vers).status().unwrap().success());
    }
    let relatif = |c: PathBuf| crate::reconnaitre::compose(&c.strip_prefix(&vers).unwrap().to_str().unwrap().replace('\\', "/")).into_owned();
    walkdir::WalkDir::new(&vers).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file()).map(|e| (relatif(e.path().to_owned()), fs::read_to_string(e.path()).unwrap())).collect()
}

fn complet() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.musique(1);
    for (nom, contenu) in [("achats/Facture été.pdf", "la facture"), ("autre/facture ÉTÉ.pdf", "une autre"), ("achats/capture.png", "l'image")] {
        banc.poser(nom, contenu, 1);
    }
    banc.preuves(&id, &["achats/Facture été.pdf", "autre/facture ÉTÉ.pdf", "achats/capture.png"]).unwrap();
    for champ in [
        json!({ "type": "titre", "texte": "Été / nuit" }),
        json!({ "type": "auteur", "texte": "Une autrice" }),
        json!({ "type": "lien", "texte": "https://exemple.test/lac" }),
        json!({ "type": "licence", "licence": { "licence": "cc_by_sa", "version_cc": "3.0", "precision": "", "fin": "2027-01-31" } }),
    ] {
        banc.champ(&id, champ).unwrap();
    }
    fs::create_dir(banc.chemin("Envois")).unwrap();
    (banc, id)
}

/// Critère 9.
#[test]
fn le_zip_s_ouvre_partout_sans_jamais_ecraser_ni_sortir_de_son_dossier() {
    let (mut banc, id) = complet();
    let video = banc.poser_fiches(1).remove(0);
    banc.geste(json!({ "type": "ajouter_reclamation", "element": id, "texte": "Son coupé", "video": video, "reseau": "youtube" })).unwrap();
    banc.forger(&id, |e| e.preuves[2].nom = "../../x".into());
    banc.relancer();
    let deja = banc.chemin("Envois/Preuves - Été _ nuit.zip");
    fs::write(&deja, "à moi").unwrap();
    let nom = exporter(&banc, &id, "Envois").unwrap();
    assert_eq!((nom.as_str(), fs::read_to_string(&deja).unwrap().as_str()), ("Preuves - Été _ nuit 2.zip", "à moi"));
    assert_eq!(fs::read_dir(banc.chemin("Envois")).unwrap().count(), 2);

    fs::create_dir(banc.chemin("ouvert")).unwrap();
    let contenu = ouvrir_zip(&banc, &format!("Envois/{nom}"), "ouvert");
    let noms: Vec<&str> = contenu.keys().map(String::as_str).collect();
    assert_eq!(noms, ["Dossier de preuve.txt", "preuves/Facture été.pdf", "preuves/_._x", "preuves/facture ÉTÉ 2.pdf"]);
    assert_eq!((contenu["preuves/Facture été.pdf"].as_str(), contenu["preuves/facture ÉTÉ 2.pdf"].as_str(), contenu["preuves/_._x"].as_str()), ("la facture", "une autre", "l'image"));
    let texte = &contenu["Dossier de preuve.txt"];
    let element = &banc.elements()[&id];
    for attendu in [
        "Titre : Été / nuit", "Auteur : Une autrice", "Source : https://exemple.test/lac", "Creative Commons BY-SA 3.0", "https://creativecommons.org/licenses/by-sa/3.0/deed.fr", "Dernier jour : 31/01/2027",
        "« Été / nuit » de Une autrice", &element.empreinte, &element.preuves[0].empreinte, "Jointe et inchangée : preuves/facture ÉTÉ 2.pdf", "YouTube, vidéo « Vidéo 0 », ouverte : Son coupé", "RÉCLAMATIONS",
    ] {
        assert!(texte.contains(attendu), "il manque « {attendu} » dans :\n{texte}");
    }
    assert!(!texte.contains("ABÎMÉE") && !texte.contains(banc.chemin("").to_str().unwrap()));
}

#[test]
fn une_preuve_abimee_ou_disparue_est_dite_dans_le_texte() {
    let (banc, id) = complet();
    let preuves = banc.elements().remove(&id).unwrap().preuves;
    let place = |rang: usize| banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}/preuves/{}", preuves[rang].fichier));
    let rang = |nom: &str| preuves.iter().position(|p| p.nom == nom).unwrap();
    fs::write(place(rang("capture.png")), "changée").unwrap();
    fs::remove_file(place(rang("Facture été.pdf"))).unwrap();
    let nom = exporter(&banc, &id, "Envois").unwrap();
    fs::create_dir(banc.chemin("ouvert")).unwrap();
    let contenu = ouvrir_zip(&banc, &format!("Envois/{nom}"), "ouvert");
    let texte = &contenu["Dossier de preuve.txt"];
    assert!(contenu.len() == 3 && texte.matches("ABÎMÉE").count() == 2 && texte.contains("n'est plus celui qui avait été ajouté : preuves/capture.png") && texte.contains("Il n'est pas joint."), "{texte}");
}

/// Un titre, un nom de vidéo, un crédit ou une réclamation à la ligne n'ajoutent aucune ligne qui passe pour une rubrique ou une preuve.
#[test]
fn aucun_texte_n_ecrit_de_fausses_lignes() {
    let (mut banc, id) = complet();
    let fausses = ["PREUVES", "1. contrat.pdf", "Jointe et inchangée : preuves/contrat.pdf"];
    let piege = format!("Lac\r\n\n\u{202e}\u{2028}{}", fausses.join("\n"));
    let video = banc.poser_fiches(1).remove(0);
    banc.geste(json!({ "type": "ajouter_reclamation", "element": id, "texte": piege, "video": video, "reseau": "youtube" })).unwrap();
    let mut sans_piege = 0;
    for forge in [false, true] {
        if forge {
            banc.forger(&id, |e| {
                (e.titre, e.auteur, e.credit) = (piege.clone(), piege.clone(), piege.clone());
                e.preuves[0].nom = piege.clone();
            });
            banc.relancer();
        }
        let nom = exporter(&banc, &id, "Envois").unwrap();
        let vers = format!("ouvert {forge}");
        fs::create_dir(banc.chemin(&vers)).unwrap();
        let texte = ouvrir_zip(&banc, &format!("Envois/{nom}"), &vers).remove("Dossier de preuve.txt").unwrap();
        let rubriques = texte.lines().filter(|l| fausses.contains(l)).count();
        if forge { assert_eq!(rubriques, sans_piege, "{texte}") } else { sans_piege = rubriques }
        assert!(!texte.contains(['\r', '\u{2028}', '\u{2029}', '\u{202e}']) && texte.contains("\n  1. contrat.pdf"), "{texte}");
    }
    // Le seul « PREUVES » est le vrai.
    assert_eq!(sans_piege, 1);
}

/// Sans rien de noté, et coupé n'importe où : jamais un `.zip` à moitié écrit.
#[test]
fn coupe_n_importe_ou_aucun_reste_dans_le_dossier_choisi() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "un", 1);
    banc.preuves(&id, &["achats/a.pdf"]).unwrap();
    fs::create_dir(banc.chemin("Envois")).unwrap();
    for pas in 0..20 {
        coupure::apres(Some(pas));
        let resultat = exporter(&banc, &id, "Envois");
        coupure::apres(None);
        let nombre = fs::read_dir(banc.chemin("Envois")).unwrap().count();
        assert_eq!(nombre, usize::from(resultat.is_ok()), "au pas {pas}");
        if resultat.is_ok() {
            fs::create_dir(banc.chemin("ouvert")).unwrap();
            let texte = &ouvrir_zip(&banc, "Envois/Preuves - air 1.zip", "ouvert")["Dossier de preuve.txt"];
            assert!(["Auteur : pas noté\n", "Source : pas notée\n", "Pas encore notée."].iter().all(|a| texte.contains(a)), "{texte}");
            return;
        }
    }
    unreachable!("l'export ne passe jamais")
}

#[test]
fn seul_un_dossier_choisi_recoit_les_preuves_et_un_element_retire_n_en_a_plus() {
    let (banc, id) = complet();
    assert_eq!(code(banc.agir(json!({ "type": "exporter_preuves", "element": id, "lieu": banc.chemin("achats") }))), CodeErreur::HorsLimites);
    assert_eq!(exporter(&banc, &id, "achats/capture.png").unwrap_err().code, CodeErreur::DemandeInvalide);
    banc.geste(json!({ "type": "retirer_elements", "elements": [id] })).unwrap();
    assert_eq!(exporter(&banc, &id, "Envois").unwrap_err().code, CodeErreur::Introuvable);
    basculer(&banc, "annuler");
    exporter(&banc, &id, "Envois").unwrap();
}
