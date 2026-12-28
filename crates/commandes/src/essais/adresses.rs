//! Ce qu'une adresse de média ouvre, et quand elle change.
use super::fabrique::vieillir;
use super::plateau::*;
use super::*;
#[cfg(unix)]
use regie_formats::EtatFichier;
use regie_formats::{CodeErreur, Evenement};
use std::collections::BTreeSet;

#[test]
fn une_adresse_reste_la_meme_et_n_ouvre_que_son_fichier() {
    let banc = Banc::sans_source();
    banc.poser("clips/lac/film.mp4", "film", 1);
    banc.poser("clips/lac/autre.mp4", "autre", 0);
    banc.poser("prive/secret.mp4", "secret", 1);
    banc.ajouter("clips", "dossier");
    let adresses = || banc.detail("lac").fichiers.into_iter().map(|f| f.adresse.unwrap()).collect::<Vec<_>>();
    let avant = adresses();
    assert_eq!(avant, adresses());
    assert_eq!(avant.iter().collect::<BTreeSet<_>>().len(), 2);
    let film = &avant[0];
    assert_eq!(banc.regie.media(film).unwrap(), banc.chemin("clips/lac/film.mp4"));
    let inventee = format!("m/{}", "0".repeat(32));
    for fausse in [inventee.as_str(), "", "m/", "m/../../etc/passwd", film.trim_start_matches("m/"), &film[..film.len() - 1]] {
        assert_eq!(banc.regie.media(fausse).unwrap_err().code, CodeErreur::Introuvable, "{fausse}");
    }
    // Remplacé par un lien vers l'extérieur : l'adresse déjà donnée ne le suit pas.
    let chemin = banc.chemin("clips/lac/film.mp4");
    fs::remove_file(&chemin).unwrap();
    assert!(banc.regie.media(film).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(banc.chemin("prive/secret.mp4"), &chemin).unwrap();
        assert!(banc.regie.media(film).is_err());
        assert_eq!(banc.vue("lac").fichier, EtatFichier::Introuvable);
        assert_eq!(code(banc.agir(json!({ "type": "preparer_lecture", "video": banc.vue("lac").id, "chemin": "lac/film.mp4" }))), CodeErreur::HorsLimites);
        fs::remove_file(&chemin).unwrap();
    }
    fs::write(&chemin, "revenu").unwrap();
    vieillir(&chemin, 3);
    // Tout son dossier remplacé par un lien : pareil.
    #[cfg(unix)]
    {
        banc.poser("prive/film.mp4", "secret", 1);
        fs::rename(banc.chemin("clips/lac"), banc.chemin("clips/cote")).unwrap();
        std::os::unix::fs::symlink(banc.chemin("prive"), banc.chemin("clips/lac")).unwrap();
        assert!(chemin.is_file() && banc.regie.media(film).is_err());
        fs::remove_file(banc.chemin("clips/lac")).unwrap();
        fs::rename(banc.chemin("clips/cote"), banc.chemin("clips/lac")).unwrap();
    }
    assert_eq!(banc.regie.media(film).unwrap(), chemin);
}

/// La fenêtre garde en mémoire l'image d'une adresse : le même nom ne suffit pas pour montrer la nouvelle.
#[test]
fn un_fichier_refait_sous_le_meme_nom_change_d_adresse_partout() {
    let banc = Banc::sans_source();
    banc.poser("clips/lac/film.mp4", "film", 1);
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.poser("images/fond.jpg", media("couverture.jpg"), 1);
    banc.ajouter("clips", "dossier");
    let fond = banc.ajouter_elements("image", &["images/fond.jpg"]).ajoutes.remove(0);
    let dossier = banc.chemin("Regie/Bibliothèque");
    let range = walkdir::WalkDir::new(dossier).into_iter().map(Result::unwrap).find(|e| e.path().extension().is_some_and(|x| x == "jpg")).unwrap().into_path();
    let adresses = || {
        let detail = banc.detail("lac");
        let mut toutes: Vec<String> = detail.fichiers.into_iter().map(|f| f.adresse.unwrap()).collect();
        toutes.extend([banc.vue("lac").affiche.unwrap(), banc.element(&fond).vu.adresse.unwrap()]);
        toutes
    };
    let refaire = [|banc: &Banc| banc.poser("clips/lac/couverture.jpg", "refaite", 1), |banc: &Banc| banc.poser("clips/lac/couverture.jpg", "refaite", 2)];
    for refaire in refaire {
        let avant = adresses();
        let recu = banc.ecouter();
        refaire(&banc);
        let vue = banc.vue("lac");
        // Les autres écrans ont encore l'ancienne : ils l'apprennent.
        assert!(recu.try_iter().any(|e| e == Evenement::Videos { videos: Some(vec![vue.id.clone()]) }));
        let apres = adresses();
        assert_eq!(apres.iter().zip(&avant).filter(|(a, b)| a != b).count(), 2, "la couverture, dans la vidéo et dans la liste");
        assert!(avant.iter().filter(|a| !apres.contains(a)).all(|a| banc.regie.media(a).is_err()));
        assert!(apres.iter().all(|a| banc.regie.media(a).is_ok()) && recu.try_iter().count() == 0);
    }
    let (avant, recu) = (adresses(), banc.ecouter());
    vieillir(&range, 9);
    vieillir(&banc.chemin("clips/lac/film.mp4"), 9);
    let apres = adresses();
    assert_eq!(apres.iter().zip(&avant).filter(|(a, b)| a != b).count(), 2, "le film et l'image de la bibliothèque");
    assert!(recu.try_iter().any(|e| e == Evenement::Bibliotheque));
}
