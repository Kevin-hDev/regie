// Sans cette ligne, Windows ouvre une console noire à côté de la fenêtre.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsString;
use std::io::{stdin, stdout};
use std::path::Path;

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    let fini = match arguments.next() {
        Some(option) if option == "--ia" => brancher(arguments.next()),
        _ => regie_appli::lancer().map_err(|cause| format!("Régie ne s'est pas lancée : {cause}")),
    };
    if let Err(cause) = fini {
        eprintln!("{cause}");
        std::process::exit(1);
    }
}

/// Lancée par une IA : ni fenêtre ni atelier, seulement un relais vers la Régie que l'utilisateur a ouverte.
fn brancher(porte: Option<OsString>) -> Result<(), String> {
    let porte = porte.ok_or("--ia attend le chemin de porte.json : copie la commande que donne Régie.")?;
    regie_ia::servir(stdin().lock(), stdout().lock(), Path::new(&porte)).map_err(|panne| format!("Le branchement s'est arrêté : {panne}"))
}
