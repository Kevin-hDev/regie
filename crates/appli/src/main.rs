// Sans cette ligne, Windows ouvre une console noire à côté de la fenêtre.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use regie_appli::Depart;
use regie_langues::dit;
use std::ffi::OsString;
use std::io::{stdin, stdout};
use std::path::Path;

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    let fini = match arguments.next() {
        Some(option) if option == "--ia" => brancher(arguments.next()),
        Some(option) if option == regie_appli::APRES => {
            let ancienne = arguments.next();
            regie_appli::relancer(ancienne, Depart::lu(arguments.next().as_deref())).map_err(pas_lancee)
        }
        autre => regie_appli::lancer(Depart::lu(autre.as_deref())).map_err(pas_lancee),
    };
    if let Err(cause) = fini {
        eprintln!("{cause}");
        std::process::exit(1);
    }
}

fn pas_lancee(cause: impl std::fmt::Display) -> String {
    dit!("Régie ne s'est pas lancée : {cause}")
}

/// Lancée par une IA : ni fenêtre ni atelier, seulement un relais vers Régie, réveillée si elle est fermée.
fn brancher(porte: Option<OsString>) -> Result<(), String> {
    let porte = porte.ok_or(dit!("--ia attend le chemin de porte.json : copie la commande que donne Régie."))?;
    let porte = Path::new(&porte);
    // La Régie qu'on réveillerait n'ouvre que sa propre porte : celle d'un autre dossier resterait fermée.
    let la_sienne = porte.parent().is_some_and(|dossier| regie_appli::donnees().is_some_and(|sien| sien == dossier));
    let programme = std::env::current_exe().ok().filter(|_| la_sienne);
    regie_ia::servir(stdin().lock(), stdout().lock(), porte, programme.as_deref()).map_err(|panne| dit!("Le branchement s'est arrêté : {panne}"))
}
