//! La page, les fichiers entiers et par plages : ce qu'un téléphone demande pour lire et prendre une vidéo.
use super::*;

fn film() -> Vec<u8> {
    (0..200_000u32).map(|i| (i % 251) as u8).collect()
}

#[test]
fn la_page_s_ouvre_protegee_et_previent_une_seule_fois() {
    let mut essai = Essai::avec(&[("film.mp4", &film())]);
    // Un aperçu demandé par une messagerie ne compte pas : personne n'a ouvert la page.
    let tete = essai.demander("HEAD", "", "");
    assert_eq!((tete.statut, tete.corps.len(), essai.vues.load(Ordering::Relaxed)), (200, 0, 0));
    let page = essai.prendre("");
    assert_eq!((page.statut, page.entete("content-type")), (200, "text/html; charset=utf-8"));
    assert_eq!(tete.entete("content-length"), page.corps.len().to_string());
    assert_eq!([page.entete("cache-control"), page.entete("referrer-policy"), page.entete("x-content-type-options")], ["no-store", "no-referrer", "nosniff"]);
    assert!(page.entete("content-security-policy").starts_with("default-src 'none'; "));
    assert!(page.texte().contains("src=\"f/0#t=0.001\"") && page.texte().contains("data-le=\"2026-12-25T17:42:00Z\""));
    essai.prendre("");
    assert_eq!(essai.fermer().0, 0);
    assert_eq!(essai.vues.load(Ordering::Relaxed), 1);
}

#[test]
fn un_fichier_part_entier_ou_par_plages() {
    let film = film();
    let mut essai = Essai::avec(&[("film.mp4", &film), ("vide.txt", b""), ("page.html", b"<script>1</script>")]);
    for (plage, debut, fin) in [("0-1", 0, 1), ("0-", 0, 199_999), ("70000-140000", 70_000, 140_000), ("-500", 199_500, 199_999), ("199999-999999", 199_999, 199_999)] {
        let recu = essai.demander("GET", "f/0", &format!("Range: bytes={plage}\r\n"));
        assert_eq!((recu.statut, recu.entete("content-range")), (206, format!("bytes {debut}-{fin}/200000").as_str()));
        assert!(recu.corps == film[debut..=fin], "{plage}");
    }
    for plage in ["200000-", "5-2", "x", "0-1,5-6"] {
        let recu = essai.demander("GET", "f/0", &format!("Range: bytes={plage}\r\n"));
        assert_eq!((recu.statut, recu.entete("content-range"), recu.corps.len()), (416, "bytes */200000", 0), "{plage}");
    }
    let tete = essai.demander("HEAD", "f/0", "");
    assert_eq!((tete.statut, tete.entete("content-length"), tete.entete("accept-ranges"), tete.corps.len()), (200, "200000", "bytes", 0));
    let entier = essai.prendre("f/0");
    assert_eq!((entier.statut, entier.entete("content-type"), entier.entete("cache-control")), (200, "video/mp4", "no-store"));
    assert!(entier.corps == film);
    assert_eq!((essai.prendre("f/1").statut, essai.prendre("f/1").corps.len()), (200, 0));
    // Un fichier choisi ne devient jamais une page de cette adresse.
    let page = essai.prendre("f/2");
    assert_eq!((page.entete("content-type"), page.entete("content-disposition")), ("application/octet-stream", "attachment; filename*=UTF-8''page%2Ehtml"));
    assert_eq!(essai.fermer().0, 2);
}
