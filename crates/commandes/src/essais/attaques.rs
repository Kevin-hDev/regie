//! Point 7 : les attaques, une par une.
use super::*;
use regie_formats::CodeErreur;

fn pret() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("secret.txt"), "secret").unwrap();
    (banc, id)
}

/// Les trois portes qui prennent un chemin.
fn refuse_partout(banc: &Banc, id: &Id, chemin: &str, attendu: CodeErreur) {
    for demande in [
        json!({ "type": "lire_texte", "video": id, "chemin": chemin }),
        json!({ "type": "ecrire_texte", "video": id, "chemin": chemin, "contenu": "x", "empreinte": "x" }),
        json!({ "type": "designer", "video": id, "role": "script", "chemin": chemin }),
    ] {
        assert_eq!(code(banc.agir(demande.clone())), attendu, "{demande}");
    }
    assert_eq!(banc.regie.fichier(id, chemin).unwrap_err().code, attendu);
    assert_eq!(fs::read_to_string(banc.chemin("secret.txt")).unwrap(), "secret");
}

#[test]
fn remonter_avec_deux_points() {
    let (banc, id) = pret();
    refuse_partout(&banc, &id, "../secret.txt", CodeErreur::HorsLimites);
    refuse_partout(&banc, &id, "v0/../../secret.txt", CodeErreur::HorsLimites);
    // Même quand le détour retombe dans la source.
    fs::write(banc.chemin("videos/v0/s.txt"), "x").unwrap();
    refuse_partout(&banc, &id, "v0/../v0/s.txt", CodeErreur::HorsLimites);
}

#[test]
fn chemin_absolu() {
    let (banc, id) = pret();
    refuse_partout(&banc, &id, banc.chemin("secret.txt").to_str().unwrap(), CodeErreur::HorsLimites);
}

/// Windows ouvrirait un appareil à la place du fichier. Sur Mac, ce sont des noms comme les autres.
#[cfg(windows)]
#[test]
fn un_nom_reserve_n_est_pas_un_fichier() {
    let (banc, id) = pret();
    for nom in ["NUL", "v0/con.txt", "v0/COM1", "nul/s.txt"] {
        refuse_partout(&banc, &id, nom, CodeErreur::HorsLimites);
    }
}

/// Sous Windows, un tel chemin s'écrit autrement que sa source.
#[test]
fn un_chemin_tres_long_reste_dans_sa_source() {
    let banc = Banc::pret();
    let relatif = ["a", "b", "c", "d"].map(|lettre| lettre.repeat(80)).join("/");
    fs::create_dir_all(banc.chemin("videos").join(&relatif)).unwrap();
    fs::write(banc.chemin("videos").join(&relatif).join("s.txt"), "x").unwrap();
    assert!(crate::chemins::resoudre(&banc.chemin("videos"), &format!("{relatif}/s.txt")).is_ok_and(|reel| reel.is_file()));
}

#[test]
fn un_disque_reseau_s_ecrit_comme_l_explorateur_le_veut() {
    let ecrit = |chemin: &str| crate::chemins::pour_le_systeme(chemin.into()).to_str().unwrap().to_owned();
    assert_eq!(ecrit(r"\\?\UNC\serveur\films\a.mp4"), r"\\serveur\films\a.mp4");
    assert_eq!(ecrit(r"C:\films\a.mp4"), r"C:\films\a.mp4");
}

#[cfg(unix)]
#[test]
fn lien_symbolique_qui_sort() {
    let (banc, id) = pret();
    std::os::unix::fs::symlink(banc.chemin("secret.txt"), banc.chemin("videos/v0/lien.txt")).unwrap();
    refuse_partout(&banc, &id, "v0/lien.txt", CodeErreur::HorsLimites);
    std::os::unix::fs::symlink(banc.chemin(""), banc.chemin("videos/v0/sortie")).unwrap();
    refuse_partout(&banc, &id, "v0/sortie/secret.txt", CodeErreur::HorsLimites);
}

#[test]
fn dossier_jamais_choisi() {
    let banc = Banc::nu();
    let lieu = banc.chemin("jamais").display().to_string();
    assert_eq!(code(banc.agir(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }))), CodeErreur::HorsLimites);
    assert!(!banc.chemin("jamais").exists());
    assert!(banc.regie.autoriser(&[PathBuf::from("relatif")]).is_err());
}

#[test]
fn les_autorisations_sont_bornees() {
    let banc = Banc::nu();
    let premier = banc.autoriser("premier");
    for i in 0..2_000 {
        banc.autoriser(&format!("d{i}"));
    }
    assert_eq!(code(banc.agir(json!({ "type": "choisir_atelier", "lieu": premier, "modele": "vide" }))), CodeErreur::HorsLimites);
}

#[test]
fn adresse_de_media_inventee() {
    let (banc, _) = pret();
    for adresse in ["m/abc", "../secret.txt", banc.chemin("secret.txt").to_str().unwrap()] {
        assert_eq!(banc.regie.media(adresse).unwrap_err().code, CodeErreur::Introuvable);
    }
}

#[test]
fn texte_trop_long() {
    let (banc, id) = pret();
    assert_eq!(code(banc.retour(&id, &"é".repeat(2_001))), CodeErreur::DemandeInvalide);
    let gros = "x".repeat(20 * 1024 * 1024 + 1);
    let demande = json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": gros, "empreinte": "x" });
    assert_eq!(code(banc.agir(demande)), CodeErreur::DemandeInvalide);
    fs::write(banc.chemin("videos/v0/gros.txt"), gros).unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "lire_texte", "video": id, "chemin": "v0/gros.txt" }))), CodeErreur::FichierIllisible);
}

#[test]
fn action_inconnue() {
    assert!(serde_json::from_value::<Action>(json!({ "type": "effacer_tout" })).is_err());
}

#[test]
fn source_debranchee_rien_n_est_perdu() {
    let (banc, id) = pret();
    fs::rename(banc.chemin("videos"), banc.chemin("debranche")).unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "lire_texte", "video": id, "chemin": "v0/s.txt" }))), CodeErreur::SourceAbsente);
    banc.retour(&id, "noté quand même").unwrap();
    assert_eq!(banc.fiche(&id).retours.len(), 1);
}
