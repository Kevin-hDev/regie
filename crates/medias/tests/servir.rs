#![allow(clippy::unwrap_used)]
use regie_medias::{adresse, servir, Reponse, ENTIER_MAX, MORCEAU};
use std::path::PathBuf;

fn fichier(nom: &str, contenu: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dossier = tempfile::tempdir().unwrap();
    let chemin = dossier.path().join(nom);
    std::fs::write(&chemin, contenu).unwrap();
    (dossier, chemin)
}

fn entete<'a>(r: &'a Reponse, nom: &str) -> Option<&'a str> {
    r.entetes.iter().find(|(n, _)| *n == nom).map(|(_, v)| v.as_str())
}

#[test]
fn le_fichier_entier_et_ses_entetes() {
    let (_d, c) = fichier("a.MP4", b"0123456789");
    let r = servir("GET", None, Some(&c));
    assert_eq!((r.statut, r.corps.as_slice()), (200, &b"0123456789"[..]));
    assert_eq!(entete(&r, "Content-Type"), Some("video/mp4"));
    assert_eq!(entete(&r, "Content-Length"), Some("10"));
    assert_eq!(entete(&r, "Accept-Ranges"), Some("bytes"));
    assert_eq!(entete(&r, "X-Content-Type-Options"), Some("nosniff"));
    assert_eq!(entete(&r, "Cache-Control"), Some("private, max-age=0"));
}

#[test]
fn les_plages() {
    let (_d, c) = fichier("a.wav", b"0123456789");
    for (plage, corps, annonce) in [
        ("bytes=0-", "0123456789", "bytes 0-9/10"),
        ("bytes=3-5", "345", "bytes 3-5/10"),
        ("bytes=7-", "789", "bytes 7-9/10"),
        ("bytes=8-99", "89", "bytes 8-9/10"),
        ("bytes=-3", "789", "bytes 7-9/10"),
        ("bytes=-99", "0123456789", "bytes 0-9/10"),
    ] {
        let r = servir("GET", Some(plage), Some(&c));
        assert_eq!((r.statut, r.corps.as_slice()), (206, corps.as_bytes()), "{plage}");
        assert_eq!(entete(&r, "Content-Range"), Some(annonce), "{plage}");
    }
}

#[test]
fn hors_limites_ou_mal_ecrite() {
    let (_d, c) = fichier("a.bin", b"0123456789");
    for plage in ["bytes=10-", "bytes=6-5", "bytes=a-b", "bytes=-", "bytes=-0", "bytes=+1-2", "octets=1-2", "bytes=0-1,4-5", "bytes=99999999999999999999-"] {
        let r = servir("GET", Some(plage), Some(&c));
        assert_eq!((r.statut, r.corps.len()), (416, 0), "{plage}");
        assert_eq!(entete(&r, "Content-Range"), Some("bytes */10"), "{plage}");
    }
}

#[test]
fn un_morceau_au_plus_et_un_entier_borne() {
    let (_d, c) = fichier("gros.mov", &vec![7; MORCEAU as usize + 100]);
    let r = servir("GET", Some("bytes=0-"), Some(&c));
    assert_eq!((r.statut, r.corps.len() as u64), (206, MORCEAU));
    assert_eq!(servir("GET", None, Some(&c)).corps.len() as u64, MORCEAU + 100);
    std::fs::File::options().write(true).open(&c).unwrap().set_len(ENTIER_MAX + 1).unwrap();
    assert_eq!(servir("GET", None, Some(&c)).statut, 413);
    assert_eq!(servir("GET", Some("bytes=-5"), Some(&c)).statut, 206);
}

#[test]
fn fichier_vide_disparu_dossier_ou_adresse_inventee() {
    let (d, c) = fichier("vide.png", b"");
    assert_eq!(servir("GET", None, Some(&c)).statut, 200);
    assert_eq!(servir("GET", Some("bytes=0-"), Some(&c)).statut, 416);
    std::fs::remove_file(&c).unwrap();
    assert_eq!(servir("GET", None, Some(&c)).statut, 404);
    assert_eq!(servir("GET", Some("bytes=0-"), Some(&c)).statut, 404);
    assert_eq!(servir("GET", None, Some(d.path())).statut, 404);
    assert_eq!(servir("GET", None, None).statut, 404);
}

#[test]
fn head_sans_corps_et_les_autres_methodes_refusees() {
    let (_d, c) = fichier("a.html", b"<p>");
    let r = servir("HEAD", None, Some(&c));
    assert_eq!((r.statut, r.corps.len(), entete(&r, "Content-Length")), (200, 0, Some("3")));
    assert_eq!(entete(&r, "Content-Type"), Some("application/octet-stream"));
    for methode in ["POST", "PUT", "DELETE", "OPTIONS"] {
        assert_eq!(servir(methode, None, Some(&c)).statut, 405, "{methode}");
    }
}

#[test]
fn l_adresse_de_la_fenetre_et_celle_du_banc_sont_la_meme() {
    assert_eq!(adresse("/m%2Fabc").as_deref(), Some("m/abc"));
    assert_eq!(adresse("/m/abc").as_deref(), Some("m/abc"));
    assert_eq!(adresse("/%ff"), None);
}
