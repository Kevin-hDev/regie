//! Un export depuis la vraie page, cachée : ce qu'elle envoie, ce qu'on lui refuse, et Régie quittée avant la fin.
#![allow(clippy::unwrap_used, clippy::panic)]
mod cachee;
mod dessin;

use cachee::{attendre, demander, jouer, BRANCHEE};
use regie_appli::{demarrage, quitter};
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{CodeErreur, EtatTravail, Id, Reponse};
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const ADRESSE: &str = if cfg!(windows) { "http://regie.localhost" } else { "regie://localhost" };

fn agir(regie: &Regie, demande: Value) -> Reponse {
    regie.agir(serde_json::from_value(demande).unwrap()).unwrap()
}

/// Un film d'une seconde, monté ; et le même dessiné en 720p, comme la page le fera.
fn preparer(regie: &Regie, dossier: &Path) -> (Id, Vec<u8>) {
    let gris = |cotes: &str, sortie: &Path| {
        let recette = format!("-v error -f lavfi -i color=gray:s={cotes}:r=30:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
        assert!(Command::new("ffmpeg").args(recette.split(' ')).arg(sortie).status().unwrap().success());
    };
    let (videos, dessin) = (dossier.join("videos"), dossier.join("dessin.mp4"));
    std::fs::create_dir_all(videos.join("jardin")).unwrap();
    gris("320x180", &videos.join("jardin/jardin.mp4"));
    gris("1280x720", &dessin);
    let lieux = regie.autoriser(&[dossier.join("atelier"), videos]).unwrap();
    agir(regie, json!({ "type": "choisir_atelier", "lieu": lieux[0], "modele": "vide" }));
    agir(regie, json!({ "type": "ajouter_source", "lieu": lieux[1], "nom": "Jardin", "decoupe": "dossier", "ignores": [] }));
    let Reponse::Videos(vues) = agir(regie, json!({ "type": "videos" })) else { panic!() };
    agir(regie, json!({ "type": "monter", "video": vues[0].id }));
    (vues[0].id.clone(), std::fs::read(dessin).unwrap())
}

/// Un export qui attend ses images.
fn exporter(regie: &Regie, video: &Id) -> Id {
    let Reponse::ExporterMontage(travail) = agir(regie, json!({ "type": "exporter_montage", "video": video, "nom": "jardin", "taille": "720p", "images_par_s": 30, "qualite": "legere" })) else { panic!() };
    let commencer = serde_json::from_value::<regie_formats::Action>(json!({ "type": "commencer_export", "travail": travail.id, "secours": false })).unwrap();
    attendre("le tour de la page", || match regie.agir(commencer.clone()) {
        Err(e) if e.code == CodeErreur::Occupe => None,
        rendu => Some(rendu.unwrap()),
    });
    travail.id
}

/// Ce que la page obtient : le statut, ou « refus » quand elle n'a pas le droit de le lire. `corps` : du JavaScript.
fn envoyer(fenetre: &WebviewWindow, chemin: &str, corps: &str) -> String {
    let demande = format!("globalThis.recu = null; fetch('{ADRESSE}/{chemin}', {{ method: 'POST', body: {corps} }}).then((r) => {{ globalThis.recu = String(r.status); }}, () => {{ globalThis.recu = 'refus'; }}); 0");
    demander(fenetre, &demande).unwrap();
    attendre("la réponse à la page", || serde_json::from_str::<Option<String>>(&demander(fenetre, "globalThis.recu")?).ok()?)
}

fn octets(octets: &[u8]) -> String {
    format!("Uint8Array.from({})", serde_json::to_string(octets).unwrap())
}

/// Le reste de la vidéo, puis la fin.
fn finir(fenetre: &WebviewWindow, regie: &Regie, travail: &Id, dessin: &[u8]) {
    let mut place = 0;
    for morceau in dessin.chunks(4096) {
        assert_eq!(envoyer(fenetre, &format!("export/{travail}?p={place}&i=30"), &octets(morceau)), "204");
        place += morceau.len();
    }
    agir(regie, json!({ "type": "finir_export", "travail": travail, "images": 30, "panne": null }));
}

/// Cmd+Q, tel que macOS le donne au menu de l'appli devant.
#[cfg(target_os = "macos")]
fn quitter_au_clavier(fenetre: &WebviewWindow) {
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_foundation::{MainThreadMarker, NSPoint, NSString};
    let (dire, entendre) = channel();
    fenetre.run_on_main_thread(move || {
        let menu = NSApplication::sharedApplication(MainThreadMarker::new().unwrap()).mainMenu().unwrap();
        let q = NSString::from_str("q");
        let touche = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            NSEventType::KeyDown, NSPoint::new(0.0, 0.0), NSEventModifierFlags::Command, 0.0, 0, None, &q, &q, false, 12,
        ).unwrap();
        dire.send(menu.performKeyEquivalent(&touche)).unwrap();
    }).unwrap();
    assert!(entendre.recv_timeout(cachee::PATIENCE).unwrap(), "aucun menu ne répond à Cmd+Q");
    // Le choix fait dans un menu attend son tour derrière ce qui se passe : quand ceci passe, il est passé.
    let (dire, entendre) = channel();
    fenetre.run_on_main_thread(move || dire.send(()).unwrap()).unwrap();
    entendre.recv_timeout(cachee::PATIENCE).unwrap();
}

#[cfg(not(target_os = "macos"))]
fn quitter_au_clavier(fenetre: &WebviewWindow) {
    assert!(demarrage::congedier(fenetre.app_handle()));
}

/// Ce que devient un travail, une fois terminé.
fn fini(regie: &Regie, travail: &Id) -> EtatTravail {
    attendre("la fin de l'export", || {
        let Reponse::Travaux(travaux) = agir(regie, json!({ "type": "travaux" })) else { panic!() };
        travaux.into_iter().find(|t| t.id == *travail && !matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. })).map(|t| t.etat)
    })
}

fn scenes(fenetre: &WebviewWindow, regie: &Regie, dossier: &Path, sorti: &Receiver<()>) {
    let ouverte = Instant::now();
    let (video, dessinee) = preparer(regie, dossier);
    attendre("la page", || demander(fenetre, "document.readyState").filter(|etat| etat.contains("complete")));
    let finale = dossier.join("videos/jardin/jardin-finale.mp4");
    dessin::scenes(fenetre, regie, dossier, ouverte);
    // La suite envoie elle-même ses images : la page, qui le ferait aussi, ne trouve plus Régie.
    BRANCHEE.store(false, Ordering::Release);
    fenetre.eval("location.reload()").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    attendre("la page rechargée", || demander(fenetre, "document.readyState").filter(|etat| etat.contains("complete")));

    let travail = exporter(regie, &video);
    let recu = dossier.join(format!("donnees/exports/{travail}/image-1.mp4"));
    for (chemin, corps, statut) in [
        ("export/..%2F..?p=0&i=1".to_owned(), "new Uint8Array(9)", "404"),
        ("export/inconnu?p=0&i=1".into(), "new Uint8Array(9)", "404"),
        (format!("export/{travail}"), "new Uint8Array(9)", "404"),
        (format!("export/{travail}?p=0&i=31"), "new Uint8Array(9)", "413"),
        (format!("export/{travail}?p=9&i=1"), "new Uint8Array(9)", "413"),
        (format!("export/{travail}?p=0&i=1"), "new Uint8Array(4 * 1024 * 1024 + 1)", "413"),
        (format!("export/{travail}?p=0&i=1"), "new Uint8Array(0)", "204"),
    ] {
        assert_eq!(envoyer(fenetre, &chemin, corps), statut, "{chemin} {corps}");
    }
    // Une autre fenêtre, sur la même page.
    let autre = WebviewWindowBuilder::new(fenetre.app_handle(), "autre", WebviewUrl::default()).visible(false).build().unwrap();
    attendre("l'autre page", || demander(&autre, "document.readyState").filter(|etat| etat.contains("complete")));
    assert_eq!(envoyer(&autre, &format!("export/{travail}?p=0&i=1"), "new Uint8Array(9)"), "refus");
    autre.destroy().unwrap();
    assert_eq!(std::fs::metadata(&recu).unwrap().len(), 0);
    // Un morceau entier, d'un coup.
    assert_eq!(envoyer(fenetre, &format!("export/{travail}?p=0&i=1"), "new Uint8Array(4 * 1024 * 1024).fill(7)"), "204");
    assert!(std::fs::read(&recu).unwrap().iter().all(|o| *o == 7) && std::fs::metadata(&recu).unwrap().len() == 4 << 20);
    println!("la page n'écrit que dans l'export en cours");
    agir(regie, json!({ "type": "arreter_travail", "travail": travail }));
    assert!(matches!(fini(regie, &travail), EtatTravail::Arrete));

    // Quitter pendant l'export n'arrête rien ; revenir annule la demande.
    let travail = exporter(regie, &video);
    quitter_au_clavier(fenetre);
    quitter::oublier(fenetre.app_handle());
    finir(fenetre, regie, &travail, &dessinee);
    assert!(matches!(fini(regie, &travail), EtatTravail::Fini { .. }) && finale.exists());
    assert!(sorti.recv_timeout(Duration::from_millis(500)).is_err(), "fermée alors que l'utilisateur est revenu");
    println!("revenu avant la fin : Régie reste ouverte");

    let travail = exporter(regie, &video);
    quitter_au_clavier(fenetre);
    finir(fenetre, regie, &travail, &dessinee);
    sorti.recv_timeout(cachee::PATIENCE).unwrap();
    assert!(finale.exists() && std::fs::read_dir(dossier.join("donnees/exports")).unwrap().next().is_none());
    println!("quittée pendant l'export : il finit, puis Régie se ferme");
}

fn main() {
    BRANCHEE.store(true, Ordering::Release);
    let dossier = tempfile::tempdir().unwrap();
    let racine = dunce::canonicalize(dossier.path()).unwrap();
    let lieux = Lieux { donnees: racine.join("donnees"), personnel: racine.join("personnel") };
    std::fs::create_dir(&lieux.personnel).unwrap();
    let programmes = Programmes { ffmpeg: regie_medias::trouver("ffmpeg"), ffprobe: regie_medias::trouver("ffprobe"), ..Programmes::default() };
    let regie = Regie::ouvrir(lieux, programmes, "0.0.0").unwrap();
    let (dire, sorti) = channel();
    let (donner, recevoir) = channel::<Arc<Regie>>();
    jouer(
        move |appli| {
            #[cfg(target_os = "macos")]
            regie_appli::menu_mac::poser(appli.handle()).unwrap();
            let forcer = || { eprintln!("fermeture forcée"); std::process::exit(1) };
            donner.send(demarrage::installer(appli.handle(), regie, move || dire.send(()).unwrap(), forcer).unwrap()).unwrap();
        },
        move |fenetre| {
            scenes(fenetre, &recevoir.recv().unwrap(), &racine, &sorti);
            // Le dossier d'essai ne s'efface qu'ici : la sortie n'attend personne.
            dossier.close().unwrap_or_default();
        },
    );
}
