#![allow(clippy::unwrap_used)]
use regie_banc::{ecouter_sur, servir, Banc};
use regie_commandes::{Lieux, Programmes, Regie};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Le vrai programme, sur un port libre. Lâché, il perd son entrée et s'arrête ; l'essai le tue s'il traîne.
struct Lance {
    processus: Child,
    port: u16,
    dossier: tempfile::TempDir,
}

impl Drop for Lance {
    fn drop(&mut self) {
        let _ = self.processus.kill();
        let _ = self.processus.wait();
    }
}

fn lancer() -> Lance {
    let dossier = tempfile::tempdir().unwrap();
    let ecrans = dossier.path().join("ecrans");
    std::fs::create_dir(&ecrans).unwrap();
    std::fs::write(ecrans.join("index.html"), "<p>ici</p>").unwrap();
    std::fs::write(dossier.path().join("secret.txt"), "non").unwrap();
    let mut processus = Command::new(env!("CARGO_BIN_EXE_regie-banc"))
        .args(["--origine", "http://127.0.0.1:5178"])
        .arg("--donnees").arg(dossier.path().join("donnees"))
        .arg("--personnel").arg(dossier.path())
        .arg("--choix").arg(dossier.path().join("atelier"))
        .arg("--ecrans").arg(&ecrans)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut ligne = String::new();
    BufReader::new(processus.stdout.take().unwrap()).read_line(&mut ligne).unwrap();
    let port = ligne.trim().rsplit(':').next().unwrap().parse().unwrap();
    Lance { processus, port, dossier }
}

fn ouvrir(port: u16, demande: &str, entetes: &str, corps: &str) -> TcpStream {
    let mut connexion = TcpStream::connect(("127.0.0.1", port)).unwrap();
    connexion.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let hote = if entetes.contains("Host:") { String::new() } else { format!("Host: 127.0.0.1:{port}\r\n") };
    let longueur = if entetes.contains("Content-Length:") { String::new() } else { format!("Content-Length: {}\r\n", corps.len()) };
    write!(connexion, "{demande} HTTP/1.1\r\nConnection: close\r\n{hote}{entetes}{longueur}\r\n{corps}").unwrap();
    connexion
}

/// Statut, en-têtes, corps.
fn demander(port: u16, demande: &str, entetes: &str, corps: &str) -> (u16, String, String) {
    let mut reponse = String::new();
    ouvrir(port, demande, entetes, corps).read_to_string(&mut reponse).unwrap();
    let (tete, corps) = reponse.split_once("\r\n\r\n").unwrap();
    (tete.split(' ').nth(1).unwrap().parse().unwrap(), tete.to_string(), corps.to_string())
}

fn poster(port: u16, chemin: &str, corps: Value) -> (u16, Value) {
    let (statut, _, corps) = demander(port, &format!("POST {chemin}"), "", &corps.to_string());
    (statut, serde_json::from_str(&corps).unwrap())
}

fn ecoute(port: u16) -> BufReader<TcpStream> {
    let mut flux = BufReader::new(ouvrir(port, "GET /evenements", "", ""));
    let mut ligne = String::new();
    while ligne != "\r\n" {
        ligne.clear();
        assert!(flux.read_line(&mut ligne).unwrap() > 0);
    }
    flux
}

/// La prochaine annonce : son nom (vide sans nom) et ses données.
fn annonce(flux: &mut BufReader<TcpStream>) -> (String, Value) {
    let mut nom = String::new();
    loop {
        let mut ligne = String::new();
        assert!(flux.read_line(&mut ligne).unwrap() > 0);
        if let Some(n) = ligne.strip_prefix("event: ") {
            nom = n.trim().into();
        } else if let Some(d) = ligne.strip_prefix("data: ") {
            return (nom, serde_json::from_str(d.trim()).unwrap());
        }
    }
}

#[test]
fn une_action_reussit_est_annoncee_et_une_autre_est_refusee() {
    let banc = lancer();
    let (statut, erreur) = poster(banc.port, "/agir", json!({"type": "renommer", "video": "v1", "titre": "x"}));
    assert_eq!((statut, &erreur["code"]), (400, &json!("pas_d_atelier")));
    let (statut, erreur) = poster(banc.port, "/agir", json!({"type": "inconnue"}));
    assert_eq!((statut, &erreur["code"]), (400, &json!("demande_invalide")));

    let mut flux = ecoute(banc.port);
    let (statut, lieu) = poster(banc.port, "/choisir", Value::Null);
    assert_eq!(statut, 200);
    let (statut, reponse) = poster(banc.port, "/agir", json!({"type": "choisir_atelier", "lieu": lieu, "modele": "vide"}));
    assert_eq!((statut, &reponse["type"]), (200, &json!("choisir_atelier")), "{reponse}");
    assert_eq!(annonce(&mut flux), (String::new(), json!({"type": "atelier"})));
}

#[test]
fn un_depot_est_annonce_et_les_gestes_sont_notes() {
    let banc = lancer();
    let mut flux = ecoute(banc.port);
    let (statut, lieux) = poster(banc.port, "/deposer", json!([banc.dossier.path().join("secret.txt")]));
    assert_eq!(statut, 200);
    assert_eq!(annonce(&mut flux), ("depot".into(), lieux));
    let (statut, erreur) = poster(banc.port, "/deposer", json!(["relatif"]));
    assert_eq!((statut, &erreur["code"]), (400, &json!("hors_limites")));

    std::fs::create_dir_all(banc.dossier.path().join("atelier")).unwrap();
    std::fs::write(banc.dossier.path().join("atelier/air.mp3"), "son").unwrap();
    std::fs::write(banc.dossier.path().join("atelier/note.txt"), "note").unwrap();
    let (statut, choisis) = poster(banc.port, "/choisir-fichiers", json!("son"));
    let choisis: Vec<String> = serde_json::from_value(choisis).unwrap();
    assert!(statut == 200 && choisis.len() == 1 && choisis[0].ends_with("air.mp3"), "{choisis:?}");
    assert_eq!(poster(banc.port, "/choisir-fichiers", json!("autre")).1.as_array().unwrap().len(), 2);

    let geste = json!({"geste": "ouvrir_lien", "adresse": "https://exemple.org"});
    assert_eq!(poster(banc.port, "/geste", geste.clone()), (200, Value::Null));
    let (_, _, gestes) = demander(banc.port, "GET /gestes", "", "");
    assert_eq!(serde_json::from_str::<Value>(&gestes).unwrap(), json!([geste]));
}

#[test]
fn seuls_la_bonne_adresse_la_bonne_origine_et_un_corps_borne_passent() {
    let banc = lancer();
    let port = banc.port;
    let avec = |entetes: &str| demander(port, "GET /gestes", entetes, "").0;
    assert_eq!(avec(""), 200);
    assert_eq!(avec(&format!("Host: localhost:{port}\r\n")), 200);
    assert_eq!(avec(&format!("Origin: http://127.0.0.1:{port}\r\n")), 200);
    assert_eq!(avec("Origin: http://127.0.0.1:5178\r\n"), 200);
    assert_eq!(avec("Host: exemple.org\r\n"), 403);
    assert_eq!(avec(&format!("Host: 127.0.0.1:{port}.exemple.org\r\n")), 403);
    assert_eq!(avec("Origin: https://exemple.org\r\n"), 403);
    assert_eq!(avec("Origin: null\r\n"), 403);
    assert_eq!(avec(&format!("Host: 127.0.0.1:{port}\r\nHost: exemple.org\r\n")), 403);
    assert_eq!(demander(port, "POST /agir", "Content-Length: 33554433\r\n", "").0, 413);
}

#[test]
fn les_ecrans_construits_et_rien_hors_de_leur_dossier() {
    let banc = lancer();
    let (statut, tete, corps) = demander(banc.port, "GET /", "", "");
    assert_eq!((statut, corps.as_str()), (200, "<p>ici</p>"));
    assert!(tete.contains("Content-Type: text/html"), "{tete}");
    for chemin in ["/../secret.txt", "/%2e%2e/secret.txt", "/..%2Fsecret.txt", "/absent.js", "/m/invente"] {
        assert_eq!(demander(banc.port, &format!("GET {chemin}"), "", "").0, 404, "{chemin}");
    }
}

#[test]
fn une_connexion_sert_plusieurs_demandes() {
    let banc = lancer();
    let mut connexion = TcpStream::connect(("127.0.0.1", banc.port)).unwrap();
    connexion.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let hote = format!("Host: 127.0.0.1:{}", banc.port);
    write!(connexion, "GET / HTTP/1.1\r\n{hote}\r\n\r\nGET / HTTP/1.1\r\n{hote}\r\nConnection: close\r\n\r\n").unwrap();
    let mut reponses = String::new();
    connexion.read_to_string(&mut reponses).unwrap();
    assert_eq!(reponses.matches("HTTP/1.1 200").count(), 2);
}

#[test]
fn le_banc_s_arrete_quand_son_entree_se_ferme() {
    let mut banc = lancer();
    drop(banc.processus.stdin.take());
    let depart = Instant::now();
    let fin = loop {
        if let Some(fin) = banc.processus.try_wait().unwrap() {
            break fin;
        }
        assert!(depart.elapsed() < Duration::from_secs(5), "toujours en marche");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(fin.success());
}

/// `Regie::media` ne fabrique encore aucune adresse : le serveur est lancé ici avec une adresse connue.
#[test]
fn un_media_par_plage() {
    let dossier = tempfile::tempdir().unwrap();
    let fichier = dossier.path().join("a.mp4");
    std::fs::write(&fichier, "0123456789").unwrap();
    let lieux = Lieux { donnees: dossier.path().join("donnees"), personnel: dossier.path().into() };
    let regie = Arc::new(Regie::ouvrir(lieux, Programmes { ffmpeg: None, ffprobe: None }, "0").unwrap());
    let (ecoute, port) = ecouter_sur(0).unwrap();
    let banc = Banc::new(regie, Box::new(move |a| (a == "m/jeton").then(|| fichier.clone())), port, None, None, None);
    std::thread::spawn(move || servir(ecoute, Arc::new(banc)));
    let (statut, tete, corps) = demander(port, "GET /m/jeton", "Range: bytes=2-4\r\n", "");
    assert_eq!((statut, corps.as_str()), (206, "234"));
    assert!(tete.contains("Content-Range: bytes 2-4/10"), "{tete}");
    let (statut, tete, corps) = demander(port, "HEAD /m/jeton", "", "");
    assert_eq!((statut, corps.as_str()), (200, ""));
    assert!(tete.contains("Content-Length: 10"), "{tete}");
}
