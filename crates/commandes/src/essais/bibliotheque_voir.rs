//! Ce que la bibliothèque montre : adresses, vignettes, et ce qu'elle annonce.
use super::collection::{image, son};
use super::plateau::programmes;
use super::*;
use regie_formats::{Alerte, CodeErreur, EtatTravail, Evenement};

fn vignettes(banc: &Banc) -> Vec<PathBuf> {
    banc.bibliotheque().iter().filter_map(|v| v.vignette.as_deref()).map(|a| banc.regie.media(a).unwrap()).collect()
}

/// Largeur et hauteur, lues dans l'en-tête du PNG.
fn taille(png: &Path) -> (u32, u32) {
    let octets = fs::read(png).unwrap();
    let nombre = |de: usize| u32::from_be_bytes(octets[de..de + 4].try_into().unwrap());
    (nombre(16), nombre(20))
}

/// Un rectangle transparent, par le vrai FFmpeg.
fn transparente(banc: &Banc, relatif: &str) {
    let chemin = banc.chemin(relatif);
    fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    let mut commande = programmes().ffmpeg().unwrap();
    commande.args(["-v", "error", "-f", "lavfi", "-i", "color=c=red@0.0:s=1200x600,format=rgba", "-frames:v", "1"]).arg(chemin);
    assert!(commande.status().unwrap().success());
}

#[test]
fn une_vignette_est_prete_des_l_ajout_garde_sa_transparence_et_se_refait() {
    let banc = Banc::avec(programmes());
    transparente(&banc, "images/logo.png");
    let id = banc.ajouter_elements("image", &["images/logo.png"]).ajoutes.remove(0);
    let prete = vignettes(&banc).remove(0);
    assert_eq!(taille(&prete), (480, 240));
    let mut commande = programmes().ffmpeg().unwrap();
    let point = commande.args(["-v", "error", "-i"]).arg(&prete).args(["-vf", "crop=1:1:0:0,format=rgba", "-f", "rawvideo", "-"]).output().unwrap().stdout;
    assert_eq!((point.len(), point[3]), (4, 0));
    assert!(banc.travaux().iter().all(|t| matches!(t.etat, EtatTravail::Fini { .. })));

    // Cache vidé : la liste arrive sans attendre, puis une seule annonce quand tout est prêt.
    banc.poser("images/photo.jpg", image(1), 1);
    banc.ajouter_elements("image", &["images/photo.jpg"]);
    fs::remove_file(&prete).unwrap();
    vignettes(&banc).iter().for_each(|v| fs::remove_file(v).unwrap());
    banc.au_calme();
    vignettes(&banc).iter().for_each(|v| fs::remove_file(v).unwrap());
    let recu = banc.ecouter();
    assert!(vignettes(&banc).is_empty() && banc.bibliotheque().iter().all(|v| v.adresse.is_some()));
    while !matches!(recu.recv_timeout(std::time::Duration::from_secs(20)).unwrap(), Evenement::Bibliotheque) {}
    banc.au_calme();
    assert_eq!((vignettes(&banc).len(), recu.try_iter().filter(|e| matches!(e, Evenement::Bibliotheque)).count()), (2, 0));
    assert!(banc.element(&id).vu.vignette.is_some());
}

/// Entrée sans FFmpeg, l'image ne se lit pas : la redemander à chaque annonce tournerait sans fin.
#[test]
fn une_image_que_ffmpeg_refuse_n_est_essayee_qu_une_fois() {
    let mut banc = Banc::sans_source();
    banc.poser("images/faux.png", "du texte", 1);
    banc.ajouter_elements("image", &["images/faux.png"]);
    banc.regie.fermer();
    banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", programmes());
    banc.bibliotheque();
    banc.au_calme();
    let recu = banc.ecouter();
    assert!(banc.bibliotheque()[0].vignette.is_none());
    banc.au_calme();
    assert_eq!(recu.try_iter().count(), 0);
}

#[test]
fn un_format_que_la_fenetre_ne_montre_pas_a_une_vignette_mais_pas_d_adresse() {
    let banc = Banc::avec(programmes());
    transparente(&banc, "images/logo.png");
    let mut commande = programmes().ffmpeg().unwrap();
    assert!(commande.args(["-v", "error", "-i"]).arg(banc.chemin("images/logo.png")).arg(banc.chemin("images/logo.tiff")).status().unwrap().success());
    banc.ajouter_elements("image", &["images/logo.tiff"]);
    let vu = banc.bibliotheque().remove(0);
    assert!(vu.adresse.is_none() && vu.vignette.is_some() && !vu.alertes.contains(&Alerte::FichierAbsent));
}

/// Une photo d'iPhone est découpée en carreaux : la vignette doit montrer l'image entière.
#[cfg(target_os = "macos")]
#[test]
fn une_photo_heic_se_voit_en_entier() {
    let banc = Banc::avec(programmes());
    let mut commande = programmes().ffmpeg().unwrap();
    fs::create_dir(banc.chemin("images")).unwrap();
    assert!(commande.args(["-v", "error", "-f", "lavfi", "-i", "testsrc2=s=1600x1200", "-frames:v", "1"]).arg(banc.chemin("images/p.png")).status().unwrap().success());
    let sips = std::process::Command::new("/usr/bin/sips").args(["-s", "format", "heic"]).arg(banc.chemin("images/p.png")).arg("--out").arg(banc.chemin("images/p.heic")).output().unwrap();
    assert!(sips.status.success());
    banc.ajouter_elements("image", &["images/p.heic"]);
    assert_eq!(taille(&vignettes(&banc)[0]), (480, 360));
}

#[test]
fn chaque_changement_s_annonce_une_fois_et_une_annulation_aussi() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "un", 1);
    let annonces = |geste: &dyn Fn()| {
        let recu = banc.ecouter();
        geste();
        recu.try_iter().filter(|e| matches!(e, Evenement::Bibliotheque)).count()
    };
    assert_eq!(annonces(&|| drop(banc.musique(2))), 1);
    assert_eq!(annonces(&|| drop(banc.champ(&id, json!({ "type": "titre", "texte": "Autre" })).unwrap())), 1);
    assert_eq!(annonces(&|| drop(banc.preuves(&id, &["achats/a.pdf"]).unwrap())), 1);
    assert_eq!(annonces(&|| drop(banc.geste(json!({ "type": "retirer_elements", "elements": [id] })).unwrap())), 1);
    assert_eq!(annonces(&|| drop(super::historique::basculer(&banc, "annuler"))), 1);
    assert_eq!(annonces(&|| drop(banc.ajouter_elements("musique", &["sons/air 1.wav"]))), 0);
}

/// Le relevé d'un fichier resté en ligne : ni perdu, ni lu.
#[cfg(target_os = "macos")]
#[test]
fn un_fichier_de_la_bibliotheque_reste_en_ligne_n_est_ni_absent_ni_lu() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "un", 1);
    banc.preuves(&id, &["achats/a.pdf"]).unwrap();
    for chemin in banc.photo("Regie/bibliotheque").into_keys().filter(|c| c.extension().is_some_and(|e| e != "json")) {
        assert!(std::process::Command::new("/usr/bin/chflags").arg("nodump").arg(chemin).status().unwrap().success());
    }
    let recu = banc.ecouter();
    let detail = banc.element(&id);
    assert!(detail.vu.adresse.is_none() && !detail.vu.alertes.contains(&Alerte::FichierAbsent) && detail.preuves_abimees.is_empty() && recu.try_iter().count() == 0);
    fs::create_dir(banc.chemin("Envois")).unwrap();
    let export = banc.agir(json!({ "type": "exporter_preuves", "element": id, "lieu": banc.autoriser("Envois") })).unwrap_err();
    assert!(export.code == CodeErreur::FichierIllisible && export.message.contains("en ligne") && fs::read_dir(banc.chemin("Envois")).unwrap().count() == 0);
    assert!(fs::read(banc.chemin("sons/air 1.wav")).unwrap() == son(1));
}
