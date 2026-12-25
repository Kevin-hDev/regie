// Sans cette ligne, Windows ouvre une console noire à côté de la fenêtre.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(cause) = regie_appli::lancer() {
        eprintln!("Régie ne s'est pas lancée : {cause}");
        std::process::exit(1);
    }
}
