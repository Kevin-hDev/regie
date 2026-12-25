//! La bibliothèque de l'exemple : trois éléments à essayer, et rien de ce que l'utilisateur y met n'est perdu.
use super::collection::{image, son};
use super::plateau::programmes;
use super::*;
use regie_formats::{Alerte, Cible, ElementVu, Evenement, Rayon};
use walkdir::WalkDir;

fn vu(banc: &Banc, titre: &str) -> ElementVu {
    banc.bibliotheque().into_iter().find(|v| v.titre == titre).unwrap()
}

#[test]
fn deux_sons_et_une_image_dont_un_a_crediter_et_une_a_completer() {
    let banc = Banc::avec(programmes());
    banc.essayer().unwrap();
    let vus = banc.bibliotheque();
    let mut attendus = vec![("Matin au balcon", Rayon::Musique, vec![]), ("Goutte après goutte", Rayon::Bruitage, vec![]), ("L'arrosoir jaune", Rayon::Image, vec![Alerte::LicenceACompleter])];
    attendus.sort_by_key(|a| a.0);
    let mut montres: Vec<_> = vus.iter().map(|v| (v.titre.as_str(), v.rayon, v.alertes.clone())).collect();
    montres.sort_by_key(|m| m.0);
    assert_eq!(montres, attendus);
    let mut poids = 0;
    for v in &vus {
        let place = banc.regie.media(v.adresse.as_deref().unwrap()).unwrap();
        assert_eq!(place, banc.regie.montrable(&Cible::Element { element: v.id.clone() }).unwrap());
        // Les mesures écrites avec l'exemple sont celles du fichier.
        let element = banc.element(&v.id).element;
        assert_eq!(element.mesures, Some(crate::medias::mesurer(&programmes(), &place, &Default::default()).unwrap()), "{}", v.titre);
        poids += element.octets;
    }
    assert!(poids <= 300 * 1024, "{poids} octets");
    let credit = banc.element(&vu(&banc, "Goutte après goutte").id).credit.unwrap();
    assert_eq!(credit, "« Goutte après goutte » de Les Arrosoirs (https://example.com/goutte-apres-goutte), licence CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/deed.fr)");
    assert!(banc.historique().is_empty());
}

/// Critère 12.
#[test]
fn ecouter_completer_ajouter_puis_sortir_sans_rien_perdre_de_l_utilisateur() {
    let banc = Banc::sans_source();
    let a_lui = banc.musique(1);
    banc.poser("achats/a.pdf", "ma facture", 1);
    banc.preuves(&a_lui, &["achats/a.pdf"]).unwrap();
    let avant = banc.photo("Regie");
    let originaux = (banc.photo("sons"), banc.photo("achats"));

    banc.essayer().unwrap();
    assert!(banc.bibliotheque().iter().all(|v| v.id != a_lui) && banc.bibliotheque().len() == 3);
    let musique = vu(&banc, "Matin au balcon");
    assert!(fs::read(banc.regie.media(musique.adresse.as_deref().unwrap()).unwrap()).unwrap().len() as u64 == banc.element(&musique.id).element.octets);
    let arrosoir = vu(&banc, "L'arrosoir jaune").id;
    banc.champ(&arrosoir, json!({ "type": "licence", "licence": { "licence": "creee_par_moi", "version_cc": "4.0", "precision": "", "fin": null } })).unwrap();
    assert!(vu(&banc, "L'arrosoir jaune").alertes.is_empty());
    // Son propre son, et une preuve à lui sur un élément de l'exemple : copiés là, l'original a pu partir depuis.
    let siens = banc.musique(2);
    banc.preuves(&arrosoir, &["achats/a.pdf"]).unwrap();
    banc.geste(json!({ "type": "retirer_elements", "elements": [vu(&banc, "Goutte après goutte").id] })).unwrap();

    let garde = banc.quitter().exemple_garde.unwrap();
    assert!(!banc.chemin("ordi/exemple").exists());
    let mut gardes: Vec<Vec<u8>> = WalkDir::new(garde).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file()).map(|e| fs::read(e.path()).unwrap()).collect();
    gardes.sort_by_key(Vec::len);
    assert!(gardes == [b"ma facture".to_vec(), son(2)], "{} fichiers gardés", gardes.len());
    assert!(banc.photo("Regie") == avant);
    assert!(originaux.0.iter().all(|f| banc.photo("sons").contains_key(f.0)) && banc.photo("achats") == originaux.1);
    assert!(banc.bibliotheque().iter().map(|v| &v.id).eq([&a_lui]) && siens != a_lui);
}

/// Un fichier de l'exemple remplacé par le sien, sous le même nom : la marque ne le reconnaît plus.
#[test]
fn un_fichier_de_l_exemple_remplace_par_le_sien_est_garde() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    let place = banc.regie.montrable(&Cible::Element { element: vu(&banc, "Matin au balcon").id }).unwrap();
    fs::write(place, "à moi").unwrap();
    let garde = banc.quitter().exemple_garde.unwrap();
    assert_eq!(WalkDir::new(garde).into_iter().filter(|e| e.as_ref().unwrap().file_type().is_file()).count(), 1);
}

/// Quitter arrête tous les travaux : ceux de l'atelier retrouvé ne doivent pas rester en pause.
#[test]
fn les_vignettes_repartent_apres_l_exemple() {
    let banc = Banc::avec(programmes());
    banc.poser("images/a.png", image(1), 1);
    banc.ajouter_elements("image", &["images/a.png"]);
    fs::remove_dir_all(banc.chemin("ordi/cache")).unwrap();
    banc.regie.medias.vignettes_en_pause();
    assert!(banc.bibliotheque()[0].vignette.is_none() && banc.travaux().iter().all(|t| !matches!(t.etat, regie_formats::EtatTravail::EnCours { .. })));
    banc.essayer().unwrap();
    let recu = banc.ecouter();
    banc.quitter();
    banc.bibliotheque();
    while !matches!(recu.recv_timeout(std::time::Duration::from_secs(20)).unwrap(), Evenement::Bibliotheque) {}
    assert!(banc.bibliotheque()[0].vignette.is_some());
}
