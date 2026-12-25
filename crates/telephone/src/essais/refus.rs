//! Ce que reçoit quelqu'un du même réseau qui n'a pas l'adresse, ou qui essaie autre chose qu'elle.
use super::*;

#[test]
fn tout_ce_qui_n_est_pas_de_l_envoi_recoit_la_meme_reponse_vide() {
    let essai = Essai::avec(&[("film.mp4", b"film")]);
    std::fs::write(essai.chemin("secret.txt"), "secret").unwrap();
    let hote = essai.hote;
    let absent = essai.brut(&format!("GET /favicon.ico HTTP/1.1\r\nHost: {hote}\r\n\r\n"));
    assert_eq!(absent, Recu { statut: 404, entetes: vec!["connection: close".into(), "content-length: 0".into()], corps: Vec::new() });
    let autre = JETON.replace('f', "e");
    for chemin in ["/", "//", "*", &format!("/{JETON}"), &format!("/{autre}/"), &format!("/{autre}/f/0"), &format!("/{}/", &JETON[..31]), &format!("/{JETON}0/"), &format!("/{}/", JETON.to_uppercase())] {
        assert_eq!(essai.brut(&format!("GET {chemin} HTTP/1.1\r\nHost: {hote}\r\n\r\n")), absent, "{chemin}");
    }
    for suite in ["f/1", "f/", "f/00", "f/+0", "f/-1", "f/0/", "f/18446744073709551616", "f/film.mp4", "f/../secret.txt", "../secret.txt", "f/%2e%2e%2fsecret.txt", "f%2f0", "f/0?a", "?a", "/etc/passwd", "f/0%00"] {
        assert_eq!(essai.prendre(suite), absent, "{suite}");
    }
    for methode in ["POST", "PUT", "DELETE", "OPTIONS", "PATCH", "TRACE", "AUTRE"] {
        assert_eq!(essai.demander(methode, "", ""), absent, "{methode}");
        assert_eq!(essai.demander(methode, "f/0", ""), absent, "{methode}");
    }
    // Une page d'ailleurs qui ferait pointer son nom vers cet ordinateur.
    for autre in ["exemple.org", &format!("exemple.org:{}", hote.port()), "127.0.0.1", &format!("localhost:{}", hote.port()), ""] {
        assert_eq!(essai.brut(&format!("GET /{JETON}/ HTTP/1.1\r\nHost: {autre}\r\n\r\n")), absent, "{autre}");
    }
    assert_eq!(essai.brut(&format!("GET /{JETON}/ HTTP/1.0\r\n\r\n")).statut, 404);
    assert_eq!((essai.vues.load(Ordering::Relaxed), essai.prendre("f/0").corps), (0, b"film".to_vec()));
}

#[test]
fn des_entetes_sans_fin_sont_refuses() {
    let essai = Essai::avec(&[("film.mp4", b"film")]);
    let nombreux = essai.demander("GET", "", &"X-Un: 1\r\n".repeat(70));
    assert_eq!((nombreux.statut, nombreux.corps.len()), (431, 0));
    // Trop longs, le serveur coupe sans les lire jusqu'au bout : la réponse peut se perdre en route, jamais la page arriver.
    let mut flux = essai.relier();
    let _coupe = write!(flux, "GET /{JETON}/ HTTP/1.1\r\nHost: {}\r\nX-Long: {}\r\n\r\n", essai.hote, "a".repeat(1_000_000));
    let mut recu = Vec::new();
    let _coupe = flux.read_to_end(&mut recu);
    assert!(recu.is_empty() || recu.starts_with(b"HTTP/1.1 431 "), "{}", recu.len());
}

#[test]
fn une_demande_jamais_finie_est_coupee() {
    let delais = Delais { demande: Duration::from_millis(400), ..DELAIS };
    let essai = Essai::ouvrir(delais, &[("film.mp4", b"film")], Vec::new());
    let (muet, mut lent) = (essai.relier(), essai.relier());
    let debut = Instant::now();
    // Un octet de temps en temps ne prolonge rien.
    let coupe = (0..60).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        lent.write_all(b"G").is_err()
    });
    assert!(coupe && debut.elapsed() < Duration::from_secs(2), "{:?}", debut.elapsed());
    let mut reste = Vec::new();
    let _coupee = { muet }.read_to_end(&mut reste);
    assert!(reste.is_empty() && debut.elapsed() < Duration::from_secs(2));
}

#[test]
fn un_corps_annonce_et_jamais_envoye_ne_garde_pas_la_place() {
    let essai = Essai::avec(&[("film.mp4", b"film")]);
    let debut = Instant::now();
    for (methode, chemin) in [("GET", "f/0"), ("POST", ""), ("GET", "absent")] {
        for annonce in ["Content-Length: 1000\r\n", "Transfer-Encoding: chunked\r\n", "Content-Length: 1000\r\nExpect: 100-continue\r\n"] {
            // `demander` lit jusqu'à la coupure par le serveur.
            let recu = essai.demander(methode, chemin, annonce);
            assert_eq!(recu.statut, if chemin == "f/0" { 200 } else { 404 }, "{annonce}");
        }
    }
    assert!(debut.elapsed() < Duration::from_secs(2), "{:?}", debut.elapsed());
}
