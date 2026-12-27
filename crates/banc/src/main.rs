//! `regie-banc --donnees <dossier> --personnel <dossier> [--port n] [--choix <dossier>] [--ecrans <dossier>] [--origine <adresse>] [--ecoute <dossier>] [--corbeille <dossier>] [--telephone 127.0.0.1] [--programme-ia <fichier>] [--claude <programme>]`
mod corbeille;
mod ecoute;
mod ordinateur;

use regie_banc::{ecouter_sur, servir, Banc};
use regie_commandes::{Lieux, Programmes, Regie};
use std::collections::HashMap;
use std::io::{self, Write};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::{env, process, thread};

const OPTIONS: [&str; 11] = ["--port", "--donnees", "--personnel", "--choix", "--ecrans", "--origine", "--ecoute", "--corbeille", "--telephone", "--programme-ia", "--claude"];

fn lancer() -> Result<(), String> {
    let mut donnes = HashMap::new();
    let mut arguments = env::args().skip(1);
    while let Some(option) = arguments.next() {
        let valeur = arguments.next().filter(|_| OPTIONS.contains(&option.as_str())).ok_or(format!("option inconnue ou sans valeur : {option}"))?;
        donnes.insert(option, valeur);
    }
    let dossier = |nom: &str| donnes.get(nom).map(PathBuf::from);
    let lieux = Lieux {
        donnees: dossier("--donnees").ok_or("--donnees manque")?,
        personnel: dossier("--personnel").ok_or("--personnel manque")?,
    };
    let port = donnes.get("--port").map_or(Ok(0), |p| p.parse::<u16>()).map_err(|_| "--port n'est pas un numéro")?;
    let mut programmes = Programmes { ffmpeg: regie_medias::trouver("ffmpeg"), ffprobe: regie_medias::trouver("ffprobe"), whisper: regie_medias::trouver("whisper-cli"), curl: regie_medias::trouver("curl"), claude: donnes.get("--claude").map(PathBuf::from) };
    let faux = dossier("--ecoute").map(|d| ecoute::lire(&d)).transpose()?;
    if let Some(faux) = &faux {
        (programmes.whisper, programmes.curl) = (faux.whisper.clone(), faux.curl.clone());
    }
    let mut regie = Regie::ouvrir(lieux, programmes, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?.avec_ordinateur(Arc::new(ordinateur::EnMemoire::default()));
    if let Some(faux) = faux {
        regie = regie.avec_modele(faux.modele);
    }
    if let Some(corbeille) = dossier("--corbeille") {
        regie = regie.avec_corbeille(corbeille::vers(corbeille));
    }
    if let Some(adresse) = donnes.get("--telephone") {
        // Jamais le Wi-Fi : le pare-feu demanderait à l'utilisateur s'il l'autorise.
        let adresse = adresse.parse().ok().filter(Ipv4Addr::is_loopback).ok_or("--telephone n'accepte que 127.0.0.1")?;
        regie = regie.avec_reseau(Box::new(move || Some(adresse)));
    }
    if let Some(programme) = dossier("--programme-ia") {
        regie = regie.avec_programme_ia(programme);
    }
    let regie = Arc::new(regie);
    let (ecoute, port) = ecouter_sur(port).map_err(|e| format!("port impossible à ouvrir : {e}"))?;
    let medias = regie.clone();
    let banc = Banc::new(regie.clone(), Box::new(move |a| medias.media(a).ok()), port, donnes.get("--origine").cloned(), dossier("--choix"), dossier("--ecrans"));
    regie.reprendre_porte_ia();
    thread::spawn(move || {
        if let Err(panne) = servir(ecoute, Arc::new(banc)) {
            eprintln!("banc arrêté : {:?}", panne.kind());
            process::exit(1);
        }
    });
    writeln!(io::stdout(), "http://127.0.0.1:{port}").map_err(|e| e.to_string())?;
    // Qui a lancé le banc ferme son entrée, ou disparaît : on s'arrête avec lui.
    if let Err(panne) = io::copy(&mut io::stdin().lock(), &mut io::sink()) {
        eprintln!("entrée illisible : {panne}");
    }
    regie.fermer();
    Ok(())
}

fn main() {
    if let Err(cause) = lancer() {
        eprintln!("banc non lancé : {cause}");
        process::exit(1);
    }
}
