//! L'envoi s'arrête quand on le lui dit, quoi que fassent les téléphones.
use super::*;

const COURTS: Delais = Delais { demande: Duration::from_secs(5), blocage: Duration::from_millis(400) };

/// Un téléphone qui demande un gros fichier et n'en lit que le début.
fn commencer(essai: &Essai) -> TcpStream {
    let mut flux = essai.relier();
    write!(flux, "GET /{JETON}/f/0 HTTP/1.1\r\nHost: {}\r\n\r\n", essai.hote).unwrap();
    flux.read_exact(&mut [0; 1000]).unwrap();
    flux
}

fn gros() -> Vec<u8> {
    vec![7; 30_000_000]
}

#[test]
fn fermer_coupe_un_telechargement_et_rend_le_port_tout_de_suite() {
    let mut essai = Essai::avec(&[("film.mp4", &gros())]);
    let mut telephone = commencer(&essai);
    let (pris, duree) = essai.fermer();
    assert!(pris == 0 && duree < Duration::from_millis(500), "{pris} {duree:?}");
    assert!(TcpStream::connect(essai.hote).is_err());
    TcpListener::bind(essai.hote).unwrap();
    // Coupé net : ce que le système gardait en réserve ne part plus.
    let mut reste = Vec::new();
    let coupe = telephone.read_to_end(&mut reste);
    assert!(coupe.is_err() && reste.len() < 29_000_000, "{coupe:?} {}", reste.len());
}

#[test]
fn un_fichier_change_remplace_ou_retire_n_est_plus_servi_et_les_autres_le_sont() {
    let noms = ["change.mp4", "rempli.mp4", "lien.mp4", "parti.mp4", "dossier.mp4", "reste.mp4"];
    let essai = Essai::avec(&noms.map(|nom| (nom, b"avant".as_slice())));
    let ouverts = |essai: &Essai| (0..noms.len()).map(|rang| essai.prendre(&format!("f/{rang}")).statut).collect::<Vec<_>>();
    assert_eq!(ouverts(&essai), [200; 6]);
    let date = |chemin: &PathBuf| chemin.metadata().unwrap().modified().unwrap();
    // Même taille, autre date ; puis même date, autre taille.
    std::fs::write(essai.chemin("change.mp4"), "apres").unwrap();
    let ouvert = std::fs::File::options().write(true).open(essai.chemin("change.mp4")).unwrap();
    ouvert.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
    let avant = date(&essai.chemin("rempli.mp4"));
    std::fs::write(essai.chemin("rempli.mp4"), "plus long").unwrap();
    std::fs::File::options().write(true).open(essai.chemin("rempli.mp4")).unwrap().set_modified(avant).unwrap();
    // Un lien vers le même contenu, à la même date : un lien quand même.
    std::fs::rename(essai.chemin("lien.mp4"), essai.chemin("ailleurs.mp4")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(essai.chemin("ailleurs.mp4"), essai.chemin("lien.mp4")).unwrap();
    std::fs::remove_file(essai.chemin("parti.mp4")).unwrap();
    std::fs::remove_file(essai.chemin("dossier.mp4")).unwrap();
    std::fs::create_dir(essai.chemin("dossier.mp4")).unwrap();
    assert_eq!(ouverts(&essai), [404, 404, 404, 404, 404, 200]);
    assert_eq!(essai.prendre("f/0"), essai.prendre("f/99"));
}

#[test]
fn un_fichier_raccourci_en_route_ne_passe_pas_pour_entier() {
    let mut essai = Essai::avec(&[("film.mp4", &gros())]);
    let mut telephone = commencer(&essai);
    std::fs::File::options().write(true).open(essai.chemin("film.mp4")).unwrap().set_len(20_000_000).unwrap();
    // La coupure se perd parfois en route sur le Mac : ne rien recevoir de plus suffit.
    telephone.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let mut reste = Vec::new();
    let fin = telephone.read_to_end(&mut reste);
    assert!(reste.len() < 20_000_000, "{fin:?} {}", reste.len());
    assert_eq!(essai.fermer().0, 0);
}

#[test]
fn un_telephone_qui_ne_prend_plus_rien_perd_sa_place() {
    let essai = Essai::ouvrir(COURTS, &[("film.mp4", &gros())], Vec::new());
    // Compté depuis la première connexion : sur une machine chargée, elle perd sa place pendant que les autres s'ouvrent.
    let debut = Instant::now();
    let endormis: Vec<TcpStream> = (0..16).map(|_| commencer(&essai)).collect();
    assert_eq!(essai.prendre("").statut, 200);
    assert!((Duration::from_millis(200)..Duration::from_secs(3)).contains(&debut.elapsed()), "{:?}", debut.elapsed());
    drop(endormis);
}

#[test]
fn la_dix_septieme_connexion_attend_et_aucune_ne_retient_la_fermeture() {
    let mut essai = Essai::avec(&[("film.mp4", &gros())]);
    let mut prises: Vec<TcpStream> = (0..16).map(|_| commencer(&essai)).collect();
    let mut attend = essai.relier();
    write!(attend, "GET /{JETON}/ HTTP/1.1\r\nHost: {}\r\n\r\n", essai.hote).unwrap();
    attend.set_read_timeout(Some(Duration::from_millis(400))).unwrap();
    assert!(attend.read(&mut [0; 1]).is_err());
    // Une place se libère : son tour vient.
    prises.pop();
    attend.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    assert_eq!(recevoir(attend).statut, 200);
    let bloquee = commencer(&essai);
    assert!(essai.fermer().1 < Duration::from_millis(500));
    drop((prises, bloquee));
}
