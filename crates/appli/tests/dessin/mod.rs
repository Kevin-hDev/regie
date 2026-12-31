//! L'export que la page mène elle-même, du début à la fin, fenêtre cachée.
mod habille;
mod tour;

use super::cachee::{attendre, demander};
use super::{agir, fini};
use regie_commandes::Regie;
use regie_formats::{EtatTravail, Id, Reponse, SousTitres};
use serde_json::json;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::WebviewWindow;

const IMAGES: u32 = 600;

/// Un film déjà à la taille de l'export : chaque image de la vidéo finie doit être la sienne.
struct Film {
    video: Id,
    depart: PathBuf,
    finale: PathBuf,
}

/// Passées par le rouge, le vert et le bleu, puis adoucies : une mire brute porte des couleurs qu'aucun écran ne montre.
const COULEURS: &str = "format=gbrp,gblur=6,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709";

/// Un film seul dans son dossier, et son montage. `recette` : les entrées de FFmpeg, jusqu'au filtre que `COULEURS` finit.
fn filmer(regie: &Regie, dossier: &Path, nom: &str, recette: &str) -> Film {
    let depart = dossier.join(format!("{nom}/{nom}/{nom}.mp4"));
    std::fs::create_dir_all(depart.parent().unwrap()).unwrap();
    let recette = format!("-v error {recette}{COULEURS} -c:v libx264 -preset ultrafast -crf 16");
    assert!(Command::new("ffmpeg").args(recette.split(' ')).arg(&depart).status().unwrap().success());
    let lieux = regie.autoriser(&[dossier.join(nom)]).unwrap();
    agir(regie, json!({ "type": "ajouter_source", "lieu": lieux[0], "nom": nom, "decoupe": "dossier", "ignores": [] }));
    let Reponse::Videos(vues) = agir(regie, json!({ "type": "videos" })) else { panic!() };
    let video = vues.iter().find(|v| v.titre.to_lowercase().contains(nom)).unwrap().id.clone();
    agir(regie, json!({ "type": "monter", "video": video }));
    Film { video, finale: depart.with_file_name(format!("{nom}-finale.mp4")), depart }
}

fn lancer(regie: &Regie, film: &Film, taille: &str) -> Id {
    let nom = film.depart.file_stem().unwrap().to_str().unwrap();
    let Reponse::ExporterMontage(travail) = agir(regie, json!({ "type": "exporter_montage", "video": film.video, "nom": nom, "taille": taille, "images_par_s": 30, "qualite": "conseillee" })) else { panic!() };
    travail.id
}

/// Le pire écart entre une image de la vidéo finie et la même du film, en décibels.
fn pire_ecart(film: &Film) -> f64 {
    let rendu = Command::new("ffmpeg").arg("-i").arg(&film.finale).arg("-i").arg(&film.depart).args(["-lavfi", "[0:v][1:v]psnr", "-f", "null", "-"]).output().unwrap();
    let dit = String::from_utf8(rendu.stderr).unwrap();
    assert!(dit.contains(&format!("frame={IMAGES:5}")) || dit.contains(&format!("frame= {IMAGES} ")), "{dit}");
    dit.rsplit_once(" min:").and_then(|(_, suite)| suite.split(' ').next()?.parse().ok()).unwrap_or_else(|| panic!("{dit}"))
}

fn reussir(nom: &str, regie: &Regie, film: &Film, travail: &Id, depart: Instant) {
    let etat = fini(regie, travail);
    let duree = depart.elapsed();
    assert!(matches!(etat, EtatTravail::Fini { .. }), "{nom} : {etat:?}");
    let ecart = pire_ecart(film);
    println!("{nom} : {IMAGES} images en {duree:.1?}, soit {:.0} par seconde ; la pire à {ecart:.1} dB", f64::from(IMAGES) / duree.as_secs_f64());
    assert!(ecart >= 35.0);
    // Ce que le fichier dit de ses couleurs, et que l'écart ne voit pas : BT.709, plage limitée. En plage complète, il se lit délavé.
    let fichier = std::fs::read(&film.finale).unwrap();
    let place = fichier.windows(8).position(|o| o == b"colrnclx").unwrap() + 8;
    assert_eq!(fichier[place..place + 7], [0, 1, 0, 1, 0, 1, 0], "{nom} : l'étiquette des couleurs");
    std::fs::remove_file(&film.finale).unwrap();
}

pub fn scenes(fenetre: &WebviewWindow, regie: &Regie, dossier: &Path, ouverte: Instant) {
    let film = filmer(regie, dossier, "semis", &format!("-f lavfi -i testsrc2=s=1080x1920:r=30:d={} -vf ", IMAGES / 30));
    // Sous Windows, une page que personne ne voit se dit visible : elle ne s'endort pas.
    assert_eq!(demander(fenetre, "document.visibilityState").as_deref(), Some(if cfg!(windows) { "\"visible\"" } else { "\"hidden\"" }));
    // Avant l'attente, qui compte depuis l'ouverture : elle ne l'allonge pas.
    demander(fenetre, "globalThis.recus = []; globalThis.dire0 = Worker.prototype.postMessage; Worker.prototype.postMessage = function (m) { this.addEventListener('message', ({ data }) => recus.push(data)); return dire0.call(this, m); }; globalThis.dits = []; (async () => { const g = new OffscreenCanvas(8, 8).getContext('webgl2'); const d = g.getExtension('WEBGL_debug_renderer_info'); dits.push(g.getParameter(d ? d.UNMASKED_RENDERER_WEBGL : g.RENDERER)); for (const h of ['prefer-hardware', 'no-preference', 'prefer-software']) for (const codec of ['avc1.64001f', 'avc1.42001f']) { let r; try { r = (await VideoEncoder.isConfigSupported({ codec, width: 720, height: 1280, bitrate: 6e6, framerate: 30, hardwareAcceleration: h })).supported; } catch (e) { r = String(e); } dits.push(h + ' ' + codec + ' ' + r); } })(); 0");
    let t0 = Instant::now();
    habille::scene(fenetre, regie, dossier);
    println!("DIAG {:.1?} {:?}", t0.elapsed(), demander(fenetre, "dits"));
    println!("DIAG {:?}", demander(fenetre, "recus"));
    if std::env::var_os("JAMAIS").is_none() { panic!("fin du diagnostic") }
    tour::scene(regie, dossier);
    // macOS endort une page cachée depuis longtemps, sauf si on l'en empêche.
    std::thread::sleep(Duration::from_secs(90).saturating_sub(ouverte.elapsed()));
    let depart = Instant::now();
    reussir("cachée depuis 90 s", regie, &film, &lancer(regie, &film, "1080p"), depart);

    // Ce que la page demande à son fil, et un codec que nul ne connaît : il passe au secours.
    demander(fenetre, "globalThis.vus = []; globalThis.dire = Worker.prototype.postMessage; Worker.prototype.postMessage = function (m) { vus.push(m.secours); if (m.export) m.export.codec = 'avc1.inconnu'; dire.call(this, m); }; 0").unwrap();
    let depart = Instant::now();
    reussir("par le secours", regie, &film, &lancer(regie, &film, "1080p"), depart);
    assert_eq!(demander(fenetre, "vus").as_deref(), Some("[false,true]"));

    // Rechargée en plein secours, la page reprend l'export depuis le début, par la voie normale.
    let travail = lancer(regie, &film, "1080p");
    attendre("le premier morceau", || std::fs::metadata(dossier.join(format!("donnees/exports/{travail}/image-2.mp4"))).ok().filter(|m| m.len() > 0));
    fenetre.eval("location.reload()").unwrap();
    reussir("page rechargée", regie, &film, &travail, Instant::now());
    ne_joint_que_regie(fenetre);
}

/// Le fil d'export lit ce qu'on lui dit de lire : une adresse d'ailleurs, il ne l'atteint pas.
fn ne_joint_que_regie(fenetre: &WebviewWindow) {
    let ailleurs = TcpListener::bind("127.0.0.1:0").unwrap();
    ailleurs.set_nonblocking(true).unwrap();
    let fil = std::fs::read_dir("../../dist/assets").unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).find(|nom| nom.starts_with("travail-")).unwrap();
    let vide = json!({ "montage": { "format": { "fond": "noir", "images_par_s": 30 }, "plans": [], "medias": [], "pistes": [], "dessus": [], "sous_titres": SousTitres::default() }, "largeur": 64, "hauteur": 64, "images_par_s": 30, "images": 1, "debit": 1_000_000, "codec": "avc1.640028" });
    let ordre = json!({ "quoi": "commencer", "export": vide, "medias": {}, "adresse": format!("http://{}/export/semis", ailleurs.local_addr().unwrap()), "secours": true });
    demander(fenetre, &format!("globalThis.dit = null; globalThis.fil = new Worker('/assets/{fil}', {{ type: 'module' }}); fil.onmessage = ({{ data }}) => {{ globalThis.dit = data.quoi + ' ' + data.raison; }}; fil.postMessage({ordre}); 0")).unwrap();
    let dit = attendre("la réponse du fil", || demander(fenetre, "globalThis.dit").filter(|dit| dit != "null"));
    assert!(ailleurs.accept().is_err(), "le fil a joint une autre adresse");
    // L'image 1 est dessinée, et seul son envoi échoue : un champ oublié dans ce montage l'arrêterait à l'image 0, sans rien prouver.
    assert!(dit.starts_with("\"panne image 1 : "), "{dit}");
    println!("le fil ne joint que Régie");
}
