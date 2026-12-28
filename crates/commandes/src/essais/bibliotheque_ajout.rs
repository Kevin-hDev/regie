//! Ajouter des sons et des images : ce qui entre, ce qui y était déjà, ce qui reste dehors sans gêner le reste.
use super::collection::{image, son};
use super::historique::basculer;
use super::plateau::programmes;
use super::*;
use regie_formats::{CodeErreur, Rayon};

/// Critère 1.
#[test]
fn dix_fichiers_d_un_coup_sept_entrent_et_une_annulation_les_retire() {
    let banc = Banc::avec(programmes());
    let deja = banc.musique(1);
    for numero in 2..=8 {
        banc.poser(&format!("sons/Air n°{numero}.wav"), son(numero), 1);
    }
    banc.poser("sons/faux.mp3", "Ce n'est que du texte.", 1);
    fs::create_dir(banc.chemin("sons/dossier.mp3")).unwrap();
    let noms: Vec<String> = (2..=8).map(|n| format!("sons/Air n°{n}.wav")).chain(["sons/air 1.wav".into(), "sons/faux.mp3".into(), "sons/dossier.mp3".into()]).collect();
    let recu = banc.ecouter();
    let ajout = banc.ajouter_elements("musique", &noms.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!((ajout.ajoutes.len(), &ajout.deja_la[..], ajout.refuses.len()), (7, &[deja][..], 2));
    let refuses: Vec<&str> = ajout.refuses.iter().map(|r| r.nom.as_str()).collect();
    assert!(refuses.contains(&"faux.mp3") && refuses.contains(&"dossier.mp3"), "{refuses:?}");
    assert!(ajout.refuses.iter().all(|r| r.message.ends_with('.') && !r.message.contains('/')));
    // Un seul événement pour tout le lot.
    assert_eq!(recu.try_iter().filter(|e| matches!(e, regie_formats::Evenement::Bibliotheque)).count(), 1);

    let entres = banc.elements();
    let un = &entres[&ajout.ajoutes[0]];
    assert_eq!((entres.len(), un.titre.as_str(), un.fichier.as_str(), un.rayon), (8, "Air n°2", "Air n°2.wav", Rayon::Musique));
    let son_du_disque = fs::read(banc.chemin(&format!("Regie/Bibliothèque/Musiques/{}", un.fichier))).unwrap();
    assert!(son_du_disque == son(2) && un.octets == son_du_disque.len() as u64 && un.empreinte == crate::reperes::empreinte(&son_du_disque) && un.empreinte.starts_with(un.id.as_str()));
    assert!(un.mesures.as_ref().is_some_and(|m| (m.duree_s - 0.1).abs() < 0.01 && m.codec_son.is_some()));

    assert_eq!(banc.historique()[0], "7 musiques ajoutées");
    basculer(&banc, "annuler");
    assert_eq!((banc.elements().len(), banc.bibliotheque().len()), (1, 1));
    basculer(&banc, "retablir");
    assert_eq!(banc.elements().len(), 8);
    assert!(banc.bibliotheque().iter().all(|v| v.adresse.is_some()));
}

/// Critère 2.
#[test]
fn le_meme_fichier_sous_deux_noms_ne_fait_qu_un_element_et_revient_sans_etre_recopie() {
    let banc = Banc::sans_source();
    banc.poser("sons/un.wav", son(1), 1);
    banc.poser("sons/deux.wav", son(1), 1);
    let ajout = banc.ajouter_elements("bruitage", &["sons/un.wav", "sons/deux.wav", "sons/un.wav"]);
    assert_eq!((ajout.ajoutes.len(), &ajout.deja_la, ajout.refuses.len()), (1, &ajout.ajoutes, 0));
    let id = &ajout.ajoutes[0];
    assert_eq!(banc.ranges(), ["Bruitages/un.wav"]);
    assert_eq!(banc.historique()[0], "Bruitage ajouté");

    // Plus rien de neuf : rien à annuler.
    let encore = banc.ajouter_elements("bruitage", &["sons/deux.wav"]);
    assert_eq!((encore.action, encore.ajoutes.len(), encore.deja_la), (None, 0, vec![id.clone()]));

    banc.geste(json!({ "type": "retirer_elements", "elements": [id] })).unwrap();
    assert!(banc.elements().is_empty() && banc.ranges() == ["Bruitages/un.wav"]);
    let place = banc.chemin("Regie/Bibliothèque/Bruitages/un.wav");
    let avant = numero_du_fichier(&place);
    let retour = banc.ajouter_elements("bruitage", &["sons/deux.wav"]);
    assert_eq!((&retour.ajoutes[0], banc.elements()[id].fichier.as_str(), banc.elements()[id].titre.as_str()), (id, "un.wav", "deux"));
    assert!(numero_du_fichier(&place) == avant && banc.ranges().len() == 1);
}

/// Resté là et changé depuis : jamais repris pour l'original.
#[test]
fn un_fichier_reste_mais_abime_n_est_pas_repris() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.geste(json!({ "type": "retirer_elements", "elements": [id] })).unwrap();
    let place = banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav");
    let mut abime = son(1);
    abime[100] ^= 1;
    fs::write(&place, &abime).unwrap();
    banc.ajouter_elements("musique", &["sons/air 1.wav"]);
    let element = &banc.elements()[&id];
    assert_eq!(fs::read(banc.chemin(&format!("Regie/Bibliothèque/Musiques/{}", element.fichier))).unwrap(), son(1));
}

#[test]
fn un_element_dont_le_fichier_a_disparu_le_retrouve_quand_on_l_ajoute_encore() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    let place = banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav");
    let perdu = || assert_eq!((banc.alertes(&id)[0].clone(), banc.bibliotheque()[0].adresse.clone()), (regie_formats::Alerte::FichierAbsent, None));
    fs::remove_file(&place).unwrap();
    perdu();
    let ajout = banc.ajouter_elements("musique", &["sons/air 1.wav"]);
    assert_eq!((ajout.action, ajout.deja_la), (None, vec![id.clone()]));
    assert!(fs::read(&place).unwrap() == son(1) && banc.ranges().len() == 1 && banc.bibliotheque()[0].adresse.is_some());

    // Retouché dans son dossier : le sien reste, et l'original revient à côté.
    fs::write(&place, "retouché").unwrap();
    perdu();
    let ajout = banc.ajouter_elements("musique", &["sons/air 1.wav"]);
    assert!(ajout.action.is_some() && ajout.ajoutes.is_empty() && ajout.deja_la == [id.clone()]);
    assert_eq!((fs::read(&place).unwrap(), banc.elements()[&id].fichier.as_str()), (b"retouch\xc3\xa9".to_vec(), "air 1 2.wav"));
    assert!(fs::read(place.with_file_name("air 1 2.wav")).unwrap() == son(1) && banc.bibliotheque()[0].adresse.is_some());
    assert_eq!(banc.historique()[0], "Fichier retrouvé");
}

/// L'utilisateur ouvre ce dossier : ce qu'il y range lui-même s'ajoute sans seconde copie, et ce qui n'est pas ajouté n'est pas touché.
#[test]
fn un_son_range_a_la_main_dans_le_dossier_des_musiques_s_ajoute_sans_etre_recopie() {
    let banc = Banc::sans_source();
    let place = "Regie/Bibliothèque/Musiques/à moi.wav";
    banc.poser(place, son(1), 1);
    banc.poser("Regie/Bibliothèque/Musiques/autre.wav", son(2), 1);
    let avant = numero_du_fichier(&banc.chemin(place));
    let id = banc.ajouter_elements("musique", &[place]).ajoutes.remove(0);
    assert_eq!((banc.elements()[&id].fichier.as_str(), numero_du_fichier(&banc.chemin(place)), banc.ranges().len()), ("à moi.wav", avant, 2));
}

/// Les deux rayons de sons se partagent les noms : passer de l'un à l'autre ne perd ni ne confond aucun fichier.
#[test]
fn un_element_qui_change_de_rayon_garde_son_fichier() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.geste(json!({ "type": "modifier_element", "element": id, "champ": { "type": "rayon", "rayon": "bruitage" } })).unwrap();
    assert!(banc.bibliotheque()[0].adresse.is_some() && banc.alertes(&id).iter().all(|a| *a != regie_formats::Alerte::FichierAbsent));
    banc.poser("sons/autre/air 1.wav", son(2), 1);
    let second = banc.ajouter_elements("bruitage", &["sons/autre/air 1.wav"]).ajoutes.remove(0);
    assert_eq!(banc.elements()[&second].fichier, "air 1 2.wav");
    assert!(banc.bibliotheque().iter().all(|v| v.adresse.is_some()));
}

#[cfg(unix)]
fn numero_du_fichier(chemin: &Path) -> u64 {
    std::os::unix::fs::MetadataExt::ino(&chemin.metadata().unwrap())
}

#[cfg(not(unix))]
fn numero_du_fichier(chemin: &Path) -> std::time::SystemTime {
    chemin.metadata().unwrap().created().unwrap()
}

#[test]
fn chaque_refus_dit_pourquoi_et_le_reste_entre() {
    let banc = Banc::avec(programmes());
    banc.poser("vrac/bon.jpg", image(1), 1);
    banc.poser("vrac/vide.png", "", 1);
    banc.poser("vrac/faux.png", "du texte", 1);
    banc.poser("vrac/son.wav", son(1), 1);
    banc.poser("vrac/note.txt", "texte", 1);
    banc.poser("vrac/enorme.png", "", 1);
    fs::File::options().write(true).open(banc.chemin("vrac/enorme.png")).unwrap().set_len(3 * 1024 * 1024 * 1024).unwrap();
    let ajout = banc.ajouter_elements("image", &["vrac/vide.png", "vrac/faux.png", "vrac/son.wav", "vrac/note.txt", "vrac/enorme.png", "vrac/bon.jpg"]);
    let refuses: Vec<(&str, &str)> = ajout.refuses.iter().map(|r| (r.nom.as_str(), r.message.as_str())).collect();
    let attendus = [("vide.png", "Le fichier est vide."), ("son.wav", "Ce n'est pas une image."), ("note.txt", "Ce n'est pas une image."), ("enorme.png", "Le fichier dépasse 2 Go.")];
    assert!(attendus.iter().all(|a| refuses.contains(a)) && refuses.len() == 5, "{refuses:?}");
    assert_eq!((ajout.ajoutes.len(), banc.elements()[&ajout.ajoutes[0]].mesures.clone()), (1, None));
    // Un lieu jamais choisi n'est pas un fichier refusé : la demande entière l'est.
    assert_eq!(code(banc.agir(json!({ "type": "ajouter_elements", "rayon": "image", "lieux": [banc.chemin("perso/x.png")] }))), CodeErreur::HorsLimites);
}

#[test]
fn un_fichier_reste_en_ligne_n_est_ni_lu_ni_telecharge() {
    let banc = Banc::sans_source();
    banc.poser("sons/loin.wav", son(1), 1);
    super::fabrique::en_ligne(&banc.chemin("sons/loin.wav"), true);
    let ajout = banc.ajouter_elements("musique", &["sons/loin.wav"]);
    assert!(ajout.ajoutes.is_empty() && ajout.refuses[0].message.contains("en ligne"), "{ajout:?}");
}

/// Gardé depuis un retrait, puis rangé en ligne : vérifier que c'est bien lui le téléchargerait, alors qu'on l'a sous la main.
#[test]
fn un_fichier_garde_puis_range_en_ligne_n_est_pas_relu() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.geste(json!({ "type": "retirer_elements", "elements": [id] })).unwrap();
    let place = banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav");
    super::fabrique::en_ligne(&place, true);
    assert_eq!(banc.musique(1), id);
    assert_eq!((banc.elements()[&id].fichier.as_str(), place.is_file()), ("air 1 2.wav", true));
}

/// Sans FFmpeg ni FFprobe, l'extension suffit, et rien n'est mesuré.
#[test]
fn sans_programme_l_extension_decide() {
    let banc = Banc::sans_source();
    banc.poser("vrac/faux.mp3", "du texte", 1);
    let id = banc.ajouter_elements("musique", &["vrac/faux.mp3"]).ajoutes.remove(0);
    assert_eq!(banc.elements()[&id].mesures, None);
}

/// Un nom que Windows refuse, ou que FFmpeg lirait comme une suite d'images. Windows ne laisse pas créer ces fichiers.
#[cfg(unix)]
#[test]
fn le_nom_range_marche_partout_et_le_titre_reste_le_sien() {
    let banc = Banc::avec(programmes());
    banc.poser("vrac/AUX.jpg", image(1), 1);
    banc.poser("vrac/Vue %03d : soir?.jpg", image(2), 1);
    let ajout = banc.ajouter_elements("image", &["vrac/AUX.jpg", "vrac/Vue %03d : soir?.jpg"]);
    let elements = banc.elements();
    assert_eq!((elements[&ajout.ajoutes[0]].fichier.as_str(), elements[&ajout.ajoutes[1]].fichier.as_str()), ("_AUX.jpg", "Vue _03d _ soir_.jpg"));
    assert_eq!(elements[&ajout.ajoutes[1]].titre, "Vue %03d : soir?");
}

/// Même taille, autre contenu : ce n'est pas lui. L'original se garde.
#[test]
fn un_fichier_range_change_sans_changer_de_taille_n_est_pas_dit_deja_la() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    let place = banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav");
    let mut abime = son(1);
    abime[100] ^= 1;
    fs::write(&place, &abime).unwrap();
    banc.ajouter_elements("musique", &["sons/air 1.wav"]);
    let element = &banc.elements()[&id];
    assert_eq!(fs::read(banc.chemin(&format!("Regie/Bibliothèque/Musiques/{}", element.fichier))).unwrap(), son(1));
    assert_eq!(fs::read(&place).unwrap(), abime);
}
