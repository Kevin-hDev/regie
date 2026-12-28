//! Points 3 et 6 : codages, fins de ligne, versions, texte changé ailleurs.
use super::*;
use crate::horloge::AVANCE_MS;
use crate::reperes::empreinte;
use regie_formats::{CodeErreur, TexteEcrit, TexteLu};

fn lire(banc: &Banc, id: &Id, chemin: &str) -> TexteLu {
    let Reponse::LireTexte(lu) = banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": chemin })) else { unreachable!() };
    lu
}

fn ecrire(banc: &Banc, id: &Id, contenu: &str, empreinte: &str) -> Result<TexteEcrit, Erreur> {
    let demande = json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": contenu, "empreinte": empreinte });
    banc.agir(demande).map(|r| match r {
        Reponse::EcrireTexte(e) => e,
        autre => unreachable!("{autre:?}"),
    })
}

fn pret(octets: &[u8]) -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/s.txt"), octets).unwrap();
    (banc, id)
}

#[test]
fn chaque_codage_revient_dans_son_codage_avec_ses_fins_de_ligne() {
    let utf16 = |marque: [u8; 2], texte: &str, f: fn(u16) -> [u8; 2]| -> Vec<u8> { marque.into_iter().chain(texte.encode_utf16().flat_map(f)).collect() };
    for (avant, apres) in [
        ("é\r\nb".as_bytes().to_vec(), "é\r\nc".as_bytes().to_vec()),
        ("\u{feff}é\nb".as_bytes().to_vec(), "\u{feff}é\nc".as_bytes().to_vec()),
        (utf16([0xFF, 0xFE], "é\r\nb", u16::to_le_bytes), utf16([0xFF, 0xFE], "é\r\nc", u16::to_le_bytes)),
        (utf16([0xFE, 0xFF], "é\nb", u16::to_be_bytes), utf16([0xFE, 0xFF], "é\nc", u16::to_be_bytes)),
    ] {
        let (banc, id) = pret(&avant);
        let lu = lire(&banc, &id, "v0/s.txt");
        assert_eq!((lu.contenu.as_str(), lu.modifiable), ("é\nb", true));
        ecrire(&banc, &id, "é\nc", &lu.empreinte).unwrap();
        assert_eq!(fs::read(banc.chemin("videos/v0/s.txt")).unwrap(), apres);
    }
}

#[test]
fn un_ancien_codage_est_montre_et_jamais_reecrit() {
    let ancien = b"caf\xe9, l\x92\x9cuvre \xe0 2 \x80";
    let (banc, id) = pret(ancien);
    let lu = lire(&banc, &id, "v0/s.txt");
    assert_eq!((lu.contenu.as_str(), lu.modifiable), ("café, l’œuvre à 2 €", false));
    assert_eq!(ecrire(&banc, &id, "thé", &lu.empreinte).unwrap_err().code, CodeErreur::FichierIllisible);
    assert_eq!(fs::read(banc.chemin("videos/v0/s.txt")).unwrap(), ancien);
}

#[test]
fn un_texte_change_ailleurs_montre_les_deux_versions() {
    let (banc, id) = pret(b"avant");
    let lu = lire(&banc, &id, "v0/s.txt");
    fs::write(banc.chemin("videos/v0/s.txt"), "d'un autre programme").unwrap();
    let TexteEcrit::ChangeAilleurs { sur_le_disque, empreinte } = ecrire(&banc, &id, "le mien", &lu.empreinte).unwrap() else { unreachable!() };
    assert_eq!(sur_le_disque, "d'un autre programme");
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "d'un autre programme");
    ecrire(&banc, &id, "le mien", &empreinte).unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn enregistrer_un_texte_ne_change_que_son_contenu() {
    use rustix::fs::{getxattr, setxattr, XattrFlags};
    use std::os::unix::fs::PermissionsExt;
    const ETIQUETTE: &str = "com.apple.metadata:_kMDItemUserTags";
    let (banc, id) = pret(b"avant");
    let fichier = banc.chemin("videos/v0/s.txt");
    setxattr(&fichier, ETIQUETTE, b"Rouge", XattrFlags::empty()).unwrap();
    fs::set_permissions(&fichier, fs::Permissions::from_mode(0o400)).unwrap();
    let cree = fichier.metadata().unwrap().created().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let mut empreinte = lire(&banc, &id, "v0/s.txt").empreinte;
    let mut taper = |contenu: &str| {
        let TexteEcrit::Ecrit { empreinte: e } = ecrire(&banc, &id, contenu, &empreinte).unwrap() else { unreachable!() };
        empreinte = e;
        let infos = fichier.metadata().unwrap();
        let mut etiquette = [0; 16];
        let longueur = getxattr(&fichier, ETIQUETTE, &mut etiquette).unwrap_or(0);
        assert_eq!((&etiquette[..longueur], infos.permissions().mode() & 0o777, infos.created().unwrap()), (&b"Rouge"[..], 0o400, cree));
        let journal = fs::read_to_string(banc.chemin("ordi/journal.jsonl")).unwrap();
        journal.lines().last().unwrap().contains("rangement remis")
    };
    assert!(!taper("après"), "rien n'a manqué, et le journal dit le contraire");
    // Un attribut qui ne suit pas n'empêche pas d'enregistrer : il se lit dans le journal.
    fs::set_permissions(&fichier, fs::Permissions::from_mode(0o600)).unwrap();
    setxattr(&fichier, "com.apple.ResourceFork", &vec![1; 2 * 1024 * 1024], XattrFlags::empty()).unwrap();
    fs::set_permissions(&fichier, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(taper("encore après"), "un attribut perdu sans trace");
}

/// Un autre compte de l'ordinateur ne lit pas ailleurs ce que l'utilisateur garde pour lui : ni une version, ni une sauvegarde.
#[cfg(unix)]
#[test]
fn les_copies_d_un_texte_prive_restent_privees() {
    use std::os::unix::fs::PermissionsExt;
    let (banc, id) = pret(b"secret");
    fabrique::droits(&banc.chemin("videos/v0/s.txt"), 0o600);
    let empreinte = lire(&banc, &id, "v0/s.txt").empreinte;
    ecrire(&banc, &id, "changé", &empreinte).unwrap();
    banc.ok(json!({ "type": "sauvegarder" }));
    let copies: Vec<_> = walkdir::WalkDir::new(banc.chemin("")).into_iter().map(Result::unwrap).filter(|e| fs::read(e.path()).is_ok_and(|o| o == b"secret")).collect();
    assert_eq!(copies.len(), 2, "la version et sa sauvegarde");
    for copie in copies {
        assert_eq!(copie.metadata().unwrap().permissions().mode() & 0o777, 0o600, "{:?}", copie.path());
    }
}

/// Celui à qui l'utilisateur a interdit ce texte ne le lit pas davantage une fois récrit.
#[cfg(any(target_os = "macos", windows))]
#[test]
fn un_texte_recrit_garde_sa_liste_d_acces() {
    let (banc, id) = pret(b"avant");
    let fichier = banc.chemin("videos/v0/s.txt");
    let lancer = |programme: &str, arguments: &[&str]| {
        let rendu = std::process::Command::new(programme).args(arguments).output().unwrap();
        assert!(rendu.status.success(), "{rendu:?}");
        String::from_utf8_lossy(&rendu.stdout).into_owned()
    };
    let nom = fichier.to_str().unwrap();
    #[cfg(target_os = "macos")]
    let liste = || {
        // La première ligne porte le poids et l'heure.
        lancer("/bin/ls", &["-le", nom]).lines().skip(1).map(str::to_owned).collect::<Vec<_>>()
    };
    #[cfg(target_os = "macos")]
    lancer("/bin/chmod", &["+a", "everyone deny execute", nom]);
    // Sans héritage, puis interdit aux invités : les deux doivent suivre.
    #[cfg(windows)]
    let liste = || lancer("icacls", &[nom]);
    #[cfg(windows)]
    lancer("icacls", &[nom, "/inheritance:d", "/deny", "*S-1-5-32-546:(R)"]);
    let avant = liste();
    assert!(!avant.is_empty());
    let empreinte = lire(&banc, &id, "v0/s.txt").empreinte;
    ecrire(&banc, &id, "après", &empreinte).unwrap();
    assert_eq!(fs::read(&fichier).unwrap(), "après".as_bytes());
    assert_eq!(liste(), avant);
}

#[test]
fn vingt_versions_au_plus_et_une_seule_par_minute() {
    let (banc, id) = pret(b"v0");
    let mut empreinte = lire(&banc, &id, "v0/s.txt").empreinte;
    let mut taper = |contenu: &str| {
        let TexteEcrit::Ecrit { empreinte: e } = ecrire(&banc, &id, contenu, &empreinte).unwrap() else { unreachable!() };
        empreinte = e;
    };
    for i in 1..=5 {
        AVANCE_MS.set(i * 10_000);
        taper(&format!("frappe {i}"));
    }
    assert_eq!(lire(&banc, &id, "v0/s.txt").versions.len(), 1);
    for i in 1..=25 {
        AVANCE_MS.set(i * 120_000);
        taper(&format!("version {i}"));
    }
    let versions = lire(&banc, &id, "v0/s.txt").versions;
    assert_eq!(versions.len(), 20);
    let Reponse::LireVersion(ancienne) = banc.ok(json!({ "type": "lire_version", "video": id, "chemin": "v0/s.txt", "version": versions[0].id })) else { unreachable!() };
    assert_eq!(ancienne, "version 24");
    AVANCE_MS.set(0);
}

#[test]
fn une_suite_de_frappes_s_annule_d_un_coup() {
    let (banc, id) = pret(b"avant");
    let mut empreinte = lire(&banc, &id, "v0/s.txt").empreinte;
    for contenu in ["a", "ab", "abc"] {
        let TexteEcrit::Ecrit { empreinte: e } = ecrire(&banc, &id, contenu, &empreinte).unwrap() else { unreachable!() };
        empreinte = e;
    }
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "avant");
}

fn lire_version(banc: &Banc, id: &Id, version: &Id) -> String {
    let Reponse::LireVersion(texte) = banc.ok(json!({ "type": "lire_version", "video": id, "chemin": "v0/s.txt", "version": version })) else { unreachable!() };
    texte
}

#[test]
fn un_dossier_de_versions_rempli_par_quelqu_un_d_autre_n_en_montre_que_vingt() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.poser("videos/v0/s.txt", "texte", 1);
    let cle = &crate::reperes::empreinte(b"v0/s.txt")[..32];
    (0..60).for_each(|i| banc.poser(&format!("Regie/Données de Régie/textes/{id}/{cle}/z{i:02}.txt"), "x", 1));
    let versions = lire(&banc, &id, "v0/s.txt").versions;
    assert_eq!((versions.len(), versions[0].id.as_str()), (20, "z59"));
}

#[test]
fn le_texte_defait_se_retrouve_dans_les_versions() {
    let (banc, id) = pret(b"avant");
    ecrire(&banc, &id, "ma plus belle phrase", &lire(&banc, &id, "v0/s.txt").empreinte).unwrap();
    banc.ok(json!({ "type": "annuler", "action": null }));
    let lu = lire(&banc, &id, "v0/s.txt");
    assert_eq!((lu.contenu.as_str(), lire_version(&banc, &id, &lu.versions[0].id).as_str()), ("avant", "ma plus belle phrase"));
}

#[test]
fn vingt_ecritures_s_annulent_a_la_suite_et_se_retrouvent_toutes() {
    let (banc, id) = pret(b"texte 0");
    for i in 1..=20 {
        // Une autre action entre deux écritures, sinon elles n'en feraient qu'une.
        banc.retour(&id, "entre-temps").unwrap();
        ecrire(&banc, &id, &format!("texte {i}"), &lire(&banc, &id, "v0/s.txt").empreinte).unwrap();
    }
    for i in (0..20).rev() {
        banc.ok(json!({ "type": "annuler", "action": null }));
        assert_eq!(lire(&banc, &id, "v0/s.txt").contenu, format!("texte {i}"));
        banc.ok(json!({ "type": "annuler", "action": null }));
    }
    let gardees: Vec<String> = lire(&banc, &id, "v0/s.txt").versions.iter().map(|v| lire_version(&banc, &id, &v.id)).collect();
    assert_eq!(gardees, (1..=20).map(|i| format!("texte {i}")).collect::<Vec<_>>());
}

#[test]
fn creer_un_texte_ajoute_txt_et_refuse_les_noms_dangereux() {
    let (banc, id) = pret(b"deja la");
    let creer = |nom: &str| banc.agir(json!({ "type": "creer_texte", "video": id, "nom": nom, "role": "script" }));
    for nom in ["a/b", "a\\b", "..", ".cache", "a<b", "a:b", "quoi?", "CON", "com1.txt", "conin$", "CONOUT$.md", "COM¹", "lpt³.txt", "fin.", "fin ", "s", "s.TXT"] {
        assert_eq!(code(creer(nom)), CodeErreur::DemandeInvalide, "{nom:?}");
    }
    assert_eq!(fs::read_to_string(banc.chemin("videos/v0/s.txt")).unwrap(), "deja la");
    let Reponse::CreerTexte(cree) = creer("légende").unwrap() else { unreachable!() };
    assert_eq!(cree.chemin, "v0/légende.txt");
    assert!(banc.fiche(&id).pieces[&regie_formats::Role::Script].choisi);
}

#[test]
fn seuls_les_textes_se_lisent_et_les_autres_fichiers_ne_bougent_pas() {
    let (banc, id) = pret(b"script");
    fs::write(banc.chemin("videos/v0/film.mp4"), "image").unwrap();
    let lu = lire(&banc, &id, "v0/s.txt");
    assert_eq!(code(banc.agir(json!({ "type": "lire_texte", "video": id, "chemin": "v0/film.mp4" }))), CodeErreur::DemandeInvalide);
    banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": "v0/film.mp4" }));
    ecrire(&banc, &id, "script neuf", &lu.empreinte).unwrap();
    assert_eq!(fs::read(banc.chemin("videos/v0/film.mp4")).unwrap(), b"image");
    assert_eq!(fs::read_dir(banc.chemin("videos/v0")).unwrap().count(), 2);
}

/// Entre la lecture et le remplacement, un autre programme enregistre le même fichier : son texte reste, et rien ne se note.
#[test]
fn un_texte_enregistre_ailleurs_pendant_l_ecriture_n_est_pas_remplace() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let fichier = banc.chemin("videos/v0/s.txt");
    fs::write(&fichier, "un").unwrap();
    let ecrire = |contenu: &str, lue: &str| banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": contenu, "empreinte": empreinte(lue.as_bytes()) }));
    let ailleurs = |texte: &'static str| {
        let fichier = fichier.clone();
        crate::textes::AVANT_D_ECRIRE.set(Some(Box::new(move || fs::write(fichier, texte).unwrap())));
    };
    let historique = || super::historique::actions(&banc, Some(&id)).into_iter().map(|a| (a.id, a.annulable)).collect::<Vec<_>>();
    ailleurs("d'ailleurs");
    let rendu = ecrire("deux", "un");
    assert!(matches!(&rendu, Reponse::EcrireTexte(TexteEcrit::ChangeAilleurs { sur_le_disque, empreinte: e }) if sur_le_disque == "d'ailleurs" && *e == empreinte(b"d'ailleurs")), "{rendu:?}");
    assert_eq!((fs::read_to_string(&fichier).unwrap().as_str(), historique()), ("d'ailleurs", vec![]));
    // La suite d'une action : elle redevient ce qu'elle était.
    ecrire("deux", "d'ailleurs");
    let avant = historique();
    let notes = banc.notes();
    ailleurs("encore d'ailleurs");
    ecrire("trois", "deux");
    assert_eq!(fs::read_to_string(&fichier).unwrap(), "encore d'ailleurs");
    fs::write(&fichier, "deux").unwrap();
    assert_eq!((historique(), avant.len()), (avant, 1));
    assert!(banc.notes() == notes, "l'action garde la suite qui n'a pas été écrite");
}
