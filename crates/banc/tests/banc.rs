#![allow(clippy::unwrap_used)]
use regie_banc::{ecouter_sur, servir, Banc};
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::VERSION_PORTE_IA;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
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
    lancer_avec(|_, _| {})
}

/// `regler` : la commande, et le dossier de l'essai.
fn lancer_avec(regler: impl FnOnce(&mut Command, &Path)) -> Lance {
    let dossier = tempfile::tempdir().unwrap();
    let ecrans = dossier.path().join("ecrans");
    std::fs::create_dir(&ecrans).unwrap();
    std::fs::write(ecrans.join("index.html"), "<p>ici</p>").unwrap();
    std::fs::write(dossier.path().join("secret.txt"), "non").unwrap();
    let mut commande = Command::new(env!("CARGO_BIN_EXE_regie-banc"));
    commande
        .args(["--origine", "http://127.0.0.1:5178"])
        .arg("--donnees").arg(dossier.path().join("donnees"))
        .arg("--personnel").arg(dossier.path())
        .arg("--choix").arg(dossier.path().join("atelier"))
        .arg("--ecrans").arg(&ecrans)
        .stdin(Stdio::piped()).stdout(Stdio::piped());
    regler(&mut commande, dossier.path());
    let mut processus = commande.spawn().unwrap();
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

/// Ce qui reste écrit d'un envoi ne permet à personne de le retrouver, même quand il se passe mal.
#[test]
fn ni_les_traces_ni_le_journal_d_un_envoi_ne_disent_son_adresse_ou_ses_fichiers() {
    let banc = lancer_avec(|commande, dossier| {
        commande.args(["--telephone", "127.0.0.1"]).stderr(std::fs::File::create(dossier.join("traces.txt")).unwrap());
    });
    let atelier = poster(banc.port, "/choisir", Value::Null).1;
    poster(banc.port, "/agir", json!({"type": "choisir_atelier", "lieu": atelier, "modele": "vide"}));
    let film = banc.dossier.path().join("atelier/film-secret.mp4");
    std::fs::File::create(&film).unwrap().set_len(50_000_000).unwrap();
    let lieux = poster(banc.port, "/choisir-fichiers", json!("video")).1;
    let (statut, reponse) = poster(banc.port, "/agir", json!({"type": "ouvrir_envoi", "fichiers": [{"type": "lieu", "lieu": lieux[0]}], "legende_de": null}));
    assert_eq!(statut, 200, "{reponse}");
    let adresse = reponse["donnees"]["adresse"].as_str().unwrap().strip_prefix("http://127.0.0.1:").unwrap();
    let (port, jeton) = adresse.trim_end_matches('/').split_once('/').unwrap();
    let telephone: u16 = port.parse().unwrap();
    assert_eq!(demander(telephone, &format!("GET /{jeton}/"), "", "").0, 200);
    assert_eq!(demander(telephone, &format!("GET /{jeton}/f/9"), "", "").0, 404);
    // Raccrocher au nez du serveur n'est pas une panne : un inconnu en remplirait les traces.
    for _ in 0..3 {
        ouvrir(telephone, &format!("GET /{jeton}/f/0"), "", "").read_exact(&mut [0; 100]).unwrap();
    }
    // Raccourci pendant qu'il part, puis demandé encore : une trace sort, sans dire lequel.
    let mut en_route = ouvrir(telephone, &format!("GET /{jeton}/f/0"), "", "");
    en_route.read_exact(&mut [0; 100]).unwrap();
    std::fs::File::options().write(true).open(&film).unwrap().set_len(30_000_000).unwrap();
    en_route.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let _coupe = en_route.read_to_end(&mut Vec::new());
    assert_eq!(demander(telephone, &format!("GET /{jeton}/f/0"), "", "").0, 404);
    assert_eq!(poster(banc.port, "/agir", json!({"type": "fermer_envoi"})).0, 200);
    assert!(TcpStream::connect(("127.0.0.1", telephone)).is_err());

    let traces = std::fs::read_to_string(banc.dossier.path().join("traces.txt")).unwrap();
    let journal = std::fs::read_to_string(banc.dossier.path().join("donnees/journal.jsonl")).unwrap();
    assert!(traces.contains("envoi interrompu") && journal.contains("envoi_ouvert") && journal.contains("pris 0 sur 1"), "{traces}{journal}");
    assert_eq!(traces.lines().count(), 1, "{traces}");
    for secret in [jeton, port, "127.0.0.1", "film-secret"] {
        assert!(!traces.contains(secret) && !journal.contains(secret), "{secret}\n{traces}{journal}");
    }
}

#[test]
fn le_banc_refuse_d_ouvrir_un_envoi_sur_le_vrai_reseau() {
    let dossier = tempfile::tempdir().unwrap();
    for adresse in ["10.0.0.1", "0.0.0.0", "localhost"] {
        let sortie = Command::new(env!("CARGO_BIN_EXE_regie-banc")).arg("--donnees").arg(dossier.path()).arg("--personnel").arg(dossier.path()).args(["--telephone", adresse]).stdin(Stdio::null()).output().unwrap();
        assert!(!sortie.status.success() && String::from_utf8_lossy(&sortie.stderr).contains("127.0.0.1"), "{adresse}");
    }
}

/// Les écrans s'essaient devant une vraie porte : le programme annoncé est celui qu'on donne au banc.
#[test]
fn la_porte_des_ia_s_ouvre_annonce_une_ecriture_et_disparait_avec_le_banc() {
    let mut banc = lancer_avec(|commande, dossier| {
        commande.args(["--programme-ia", "/un dossier/regie"]).stderr(std::fs::File::create(dossier.join("traces.txt")).unwrap());
    });
    let porte = banc.dossier.path().join("donnees/porte.json");
    let atelier = poster(banc.port, "/choisir", Value::Null).1;
    poster(banc.port, "/agir", json!({"type": "choisir_atelier", "lieu": atelier, "modele": "vide"}));
    assert!(!porte.exists(), "fermée par défaut");
    let (statut, reponse) = poster(banc.port, "/agir", json!({"type": "ouvrir_porte_ia", "ouverte": true}));
    let reglage: Value = serde_json::from_str(reponse["donnees"]["branchement"]["reglage"].as_str().unwrap()).unwrap();
    assert!(statut == 200 && reglage["mcpServers"]["regie"]["command"] == json!(std::path::absolute("/un dossier/regie").unwrap()), "{reponse}");

    let mut flux = ecoute(banc.port);
    let adresse: Value = serde_json::from_slice(&std::fs::read(&porte).unwrap()).unwrap();
    let frapper = || TcpStream::connect(("127.0.0.1", u16::try_from(adresse["port"].as_u64().unwrap()).unwrap())).unwrap();
    let saluer = || {
        let mut flux = frapper();
        flux.write_all(b"{\"hasard\":\"h\"}\n").unwrap();
        BufReader::new(&flux).read_line(&mut String::new()).unwrap();
        flux
    };
    // Trois inconnus : raccroché aussitôt, jeton faux, et muet jusqu'à ce que Régie raccroche. Aucun ne laisse de trace : ils les rempliraient.
    drop(frapper());
    for (mut inconnu, debut) in [(saluer(), format!("{}\n", json!({"version": VERSION_PORTE_IA, "jeton": "faux", "demande": {}}))), (frapper(), "{\"has".into())] {
        inconnu.write_all(debut.as_bytes()).unwrap();
        assert_eq!(inconnu.read_to_end(&mut Vec::new()).unwrap(), 0);
    }
    let mut ia = saluer();
    let demande = json!({"type": "noter_idee", "note": {"genre": "idee", "phrase": "Le lac en hiver"}});
    writeln!(ia, "{}", json!({"version": VERSION_PORTE_IA, "jeton": adresse["jeton"], "demande": demande})).unwrap();
    let mut recue = String::new();
    BufReader::new(ia).read_line(&mut recue).unwrap();
    assert!(recue.starts_with("{\"donnees\""), "{recue}");
    let annoncee = std::iter::repeat_with(|| annonce(&mut flux).1).take(5).find(|a| a["type"] == "par_ia").unwrap();
    assert!(annoncee["action"].is_string(), "{annoncee}");

    drop(banc.processus.stdin.take());
    assert!(banc.processus.wait().unwrap().success() && !porte.exists());
    assert_eq!(std::fs::read_to_string(banc.dossier.path().join("traces.txt")).unwrap(), "");
}

/// `Regie::media` ne fabrique encore aucune adresse : le serveur est lancé ici avec une adresse connue.
#[test]
fn un_media_par_plage() {
    let dossier = tempfile::tempdir().unwrap();
    let fichier = dossier.path().join("a.mp4");
    std::fs::write(&fichier, "0123456789").unwrap();
    let lieux = Lieux { donnees: dossier.path().join("donnees"), personnel: dossier.path().into() };
    let regie = Arc::new(Regie::ouvrir(lieux, Programmes::default(), "0").unwrap());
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

/// Tout refus d'un morceau d'export, jusque dans la réponse HTTP ; puis un morceau juste, à sa place.
#[test]
fn un_morceau_d_export_n_entre_que_dans_l_export_en_cours() {
    let banc = lancer();
    let port = banc.port;
    let film = banc.dossier.path().join("videos/jardin/jardin.mp4");
    std::fs::create_dir_all(film.parent().unwrap()).unwrap();
    let recette = "-v error -f lavfi -i color=gray:s=320x180:r=30:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p";
    assert!(Command::new("ffmpeg").args(recette.split(' ')).arg(&film).status().unwrap().success());
    let agir = |action: Value| {
        let (statut, rendu) = poster(port, "/agir", action);
        assert_eq!(statut, 200, "{rendu}");
        rendu["donnees"].clone()
    };
    let autoriser = |lieu: &Path| poster(port, "/deposer", json!([lieu])).1[0].clone();
    agir(json!({ "type": "choisir_atelier", "lieu": poster(port, "/choisir", Value::Null).1, "modele": "vide" }));
    agir(json!({ "type": "ajouter_source", "lieu": autoriser(&banc.dossier.path().join("videos")), "nom": "Jardin", "decoupe": "dossier", "ignores": [] }));
    let video = agir(json!({ "type": "videos" }))[0]["id"].clone();
    agir(json!({ "type": "monter", "video": video }));
    let travail = agir(json!({ "type": "exporter_montage", "video": video, "nom": "jardin", "taille": "720p", "images_par_s": 30, "qualite": "legere" }))["id"].as_str().unwrap().to_owned();

    let envoyer = |chemin: &str, entetes: &str, corps: &str| demander(port, &format!("POST {chemin}"), entetes, corps).0;
    let depart = Instant::now();
    while poster(port, "/agir", json!({ "type": "commencer_export", "travail": travail, "secours": false })).0 != 200 {
        // Tant que la page n'a pas commencé, rien n'entre.
        assert_eq!(envoyer(&format!("/export/{travail}?p=0&i=1"), "", "semis"), 404);
        assert!(depart.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
    }
    let ici = format!("/export/{travail}?p=0&i=1");
    assert_eq!(envoyer(&ici, "Origin: https://exemple.org\r\n", "semis"), 403);
    for perdu in ["/export/..%2F..?p=0&i=1", "/export/../../secret.txt?p=0&i=1", "/export/inconnu?p=0&i=1", &format!("/export/{travail}"), &format!("/export/{travail}?p=-1&i=1")] {
        assert_eq!(envoyer(perdu, "", "semis"), 404, "{perdu}");
    }
    for borne in ["p=1&i=1", "p=0&i=31"] {
        assert_eq!(envoyer(&format!("/export/{travail}?{borne}"), "", "semis"), 413, "{borne}");
    }
    assert_eq!(envoyer(&ici, "", &"x".repeat((4 << 20) + 1)), 413);
    let recu = banc.dossier.path().join(format!("donnees/exports/{travail}/image-1.mp4"));
    assert_eq!(std::fs::read(&recu).unwrap(), b"");
    assert_eq!((envoyer(&ici, "Origin: http://127.0.0.1:5178\r\n", "semis"), std::fs::read(&recu).unwrap()), (204, b"semis".to_vec()));
    agir(json!({ "type": "arreter_travail", "travail": travail }));
    let depart = Instant::now();
    while recu.exists() {
        assert!(depart.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(envoyer(&ici, "", "semis"), 404);
}
