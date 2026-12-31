//! Un export qui s'arrête en route, à chaque étape : ni version à moitié, ni reste, et le montage intact.
use super::export_page::{avant, dessin, rien_n_a_change};
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::{fabriquer, programmes};
#[cfg(unix)]
use super::export_page::FINI;
#[cfg(unix)]
use crate::essais::{fabrique::attendre, plateau::ffmpeg_retenu};
#[cfg(unix)]
use regie_formats::CodeErreur;
use regie_formats::EtatTravail;
use std::time::Duration;

fn echec(fin: EtatTravail) -> String {
    let EtatTravail::Echec { message } = fin else { unreachable!("{fin:?}") };
    message
}

#[test]
fn une_image_de_moins_et_la_video_est_refusee() {
    let atelier = Atelier::a_exporter(programmes());
    let avant = avant(&atelier);
    // La page croit avoir tout envoyé : c'est en comptant les images du fichier que Régie le voit.
    assert!(echec(atelier.mener("jardin", 89)).contains("il a 89 images au lieu de 90"));
    rien_n_a_change(&atelier, &avant);
    // Elle le dit elle-même : inutile d'aller plus loin.
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    atelier.tout_envoyer(&travail, &dessin(89), 89);
    atelier.finir(&travail, 89, None).unwrap();
    assert!(echec(atelier.scene.banc.fin(&travail)).starts_with("La vidéo n'a pas pu être dessinée jusqu'au bout."));
    rien_n_a_change(&atelier, &avant);
}

#[test]
fn ce_que_la_page_envoie_doit_etre_une_video() {
    let atelier = Atelier::a_exporter(programmes());
    let avant = avant(&atelier);
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    atelier.envoyer(&travail, 0, 90, b"#EXTM3U\nfile:///etc/hosts\n").unwrap();
    atelier.finir(&travail, 90, None).unwrap();
    assert_eq!(echec(atelier.scene.banc.fin(&travail)), "La vidéo n'a pas pu être assemblée avec son son. Recommence.");
    rien_n_a_change(&atelier, &avant);
    // Le bon nombre d'images, mais trop lentes, trop petites, ou d'une autre sorte.
    for (cotes, cadence, codec, phrase) in [
        ("1280x720", 15, "libx264", "l'image dure 6.00 s au lieu de 3.00 s"),
        ("640x360", 30, "libx264", "l'image fait 640 × 360 au lieu de 1280 × 720"),
        ("1280x720", 30, "mpeg4", "La vidéo n'a pas pu être assemblée avec son son."),
    ] {
        let sortie = atelier.scene.banc.chemin("autre.mp4");
        fabriquer(&sortie, &format!("-y -f lavfi -i testsrc2=s={cotes}:r={cadence} -frames:v 90 -c:v {codec} -pix_fmt yuv420p"));
        let travail = atelier.exporter("jardin").unwrap();
        atelier.a_dessiner(&travail, false);
        atelier.tout_envoyer(&travail, &fs::read(sortie).unwrap(), 90);
        atelier.finir(&travail, 90, None).unwrap();
        let message = echec(atelier.scene.banc.fin(&travail));
        assert!(message.contains(phrase), "{message}");
        rien_n_a_change(&atelier, &avant);
    }
}

/// Dessiner peut être long : c'est le silence qui arrête, pas la durée. Tout envoi compte, même vide.
#[test]
fn une_page_muette_arrete_l_export() {
    let atelier = Atelier::a_exporter(programmes());
    let avant = avant(&atelier);
    let silence = Duration::from_millis(600);
    atelier.scene.banc.regie.export.silence_max(silence);
    for (commencee, secours) in [(false, false), (true, false), (true, true)] {
        let travail = atelier.exporter("jardin").unwrap();
        if commencee {
            atelier.a_dessiner(&travail, secours);
            let debut = std::time::Instant::now();
            while debut.elapsed() < 2 * silence {
                atelier.envoyer(&travail, 0, 0, &[]).unwrap();
                std::thread::sleep(silence / 10);
            }
        }
        assert_eq!(echec(atelier.scene.banc.fin(&travail)), "L'export s'est arrêté : la fenêtre de Régie n'a plus répondu. Recommence.");
        rien_n_a_change(&atelier, &avant);
    }
}

#[cfg(unix)]
#[test]
fn arrete_a_n_importe_quelle_etape_il_n_en_reste_rien() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(outils.path());
    let lacher = || fs::remove_file(&bloque).unwrap();
    let retenir = || {
        drop(fs::remove_file(&numero));
        fs::write(&bloque, "").unwrap();
    };
    let retenu = || attendre("FFmpeg", || numero.exists().then_some(()));
    let atelier = Atelier::a_exporter(programmes);
    let avant = avant(&atelier);
    let arreter = |travail: &Id| {
        atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
        let fin = atelier.scene.banc.fin(travail);
        assert!(matches!(fin, EtatTravail::Arrete), "{fin:?}");
        rien_n_a_change(&atelier, &avant);
    };
    // Pendant que ses fichiers se préparent.
    retenir();
    let travail = atelier.exporter("jardin").unwrap();
    retenu();
    assert_eq!(atelier.commencer(&travail, false).unwrap_err().message, "Cet export n'attend pas d'images en ce moment.");
    arreter(&travail);
    lacher();
    // Avant que la page n'arrive, puis pendant qu'elle dessine.
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    arreter(&travail);
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    atelier.envoyer(&travail, 0, 45, &dessin(90)[..9_000]).unwrap();
    arreter(&travail);
    // Pendant que FFmpeg code en secours : la page qui attendait sa réponse la reçoit.
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    retenir();
    atelier.commencer(&travail, true).unwrap();
    retenu();
    let image = vec![128; 720 * 1280 * 3 / 2];
    let (rang, refus) = std::thread::scope(|fil| {
        let page = fil.spawn(|| (0..90).find_map(|rang| Some((rang, atelier.envoyer(&travail, 0, rang, &image).err()?))).unwrap());
        std::thread::sleep(Duration::from_millis(300));
        arreter(&travail);
        page.join().unwrap()
    });
    // Une image chez FFmpeg, deux en attente : la mémoire ne se remplit pas pendant qu'il code.
    assert_eq!((rang, refus.code), (3, CodeErreur::Introuvable));
    lacher();
    // Pendant que l'image et le son s'assemblent.
    let travail = atelier.exporter("jardin").unwrap();
    atelier.a_dessiner(&travail, false);
    atelier.tout_envoyer(&travail, &dessin(90), 90);
    retenir();
    atelier.finir(&travail, 90, None).unwrap();
    retenu();
    arreter(&travail);
    lacher();
    assert_eq!(atelier.mener("jardin", 90), FINI);
}
