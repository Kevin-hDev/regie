fn main() {
    // `generate_context!` exige les écrans construits. Hors publication, un dossier vide suffit à compiler et à essayer ;
    // une publication sans écrans, elle, échoue.
    if std::env::var("PROFILE").as_deref() != Ok("release") {
        if let Err(panne) = std::fs::create_dir_all("../../dist") {
            println!("cargo:warning=dossier des écrans non créé : {panne}");
        }
    }
    // La liste fermée des commandes : rien d'autre n'a de permission.
    let commandes = &["agir", "choisir_dossier", "choisir_fichiers", "montrer", "glisser", "ouvrir_lien", "connecter_instagram", "fermer_connexion"];
    let attributs = tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(commandes));
    if let Err(cause) = tauri_build::try_build(attributs) {
        println!("cargo:warning={cause}");
        std::process::exit(1);
    }
    // Tauri ne joint ce manifeste qu'à l'appli. Sans lui, un essai qui ouvre une fenêtre ne démarre pas sous Windows
    // (STATUS_ENTRYPOINT_NOT_FOUND) : il reçoit l'ancienne bibliothèque de fenêtres. Même remède que le build.rs de Tauri.
    if std::env::var("TARGET").is_ok_and(|cible| cible.ends_with("windows-msvc")) {
        println!("cargo:rerun-if-changed=tests/connexion.manifest");
        println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-tests=/MANIFESTINPUT:{}\\tests\\connexion.manifest", env!("CARGO_MANIFEST_DIR"));
    }
}
