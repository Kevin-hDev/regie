//! Ouvrir la page : tout est choisi et vérifié avant, le port est ouvert avant de répondre, et l'envoi d'avant est fermé.
use regie_langues::dit;
use super::{legendes, AdresseLocale, EnCours, Tenue};
use crate::cibles;
use crate::erreurs::refus;
use crate::horloge::{date, millis};
use crate::medias::hasard;
use crate::noms::nettoyer;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{Cible, CodeErreur, EnvoiVu, Erreur, Evenement, GenreTravail, Id};
use regie_telephone::{adresse, code, servir, Envoi, Fichier};
use std::cell::Cell;
use std::io;
use std::net::{IpAddr, TcpListener};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Entre deux regards sur l'adresse de l'ordinateur.
const REGARD: Duration = Duration::from_secs(1);
fn sans_reseau() -> &'static str {
    dit!("Cet ordinateur n'est sur aucun réseau. Connecte-le au même Wi-Fi que ton téléphone, puis recommence.")
}

pub(crate) fn ouvrir(regie: &Regie, choisis: &[Cible], legende_de: Option<Id>) -> Result<EnvoiVu, Erreur> {
    let fichiers = choisis.iter().map(|cible| fichier(regie, cible)).collect::<Result<Vec<_>, _>>()?;
    let legendes = legende_de.as_ref().map_or(Ok(Vec::new()), |video| legendes::de(regie, video))?;
    let reseau = regie.reseau.clone().ok_or_else(|| refus(CodeErreur::Introuvable, sans_reseau()))?;
    let ecoute = ecouter(&reseau)?;
    let jeton = hasard();
    let adresse = adresse(&ecoute, &jeton).map_err(sans_page)?;
    let envois = Arc::clone(&regie.envois);
    let ferme_ms = millis() + envois.duree.as_millis() as u64;
    let vu = EnvoiVu {
        code: code(&adresse).ok_or_else(|| sans_page(io::ErrorKind::InvalidData.into()))?,
        adresse,
        ferme_le: date(ferme_ms),
        fichiers: fichiers.iter().map(|f| f.nom.clone()).collect(),
        legende: !legendes.is_empty(),
        ouvert: false,
        joignable: true,
    };
    let envoi = Envoi { jeton, fichiers, legendes, ferme_le: vu.ferme_le.clone() };
    let ferme = Arc::default();
    *envois.vider()? = Some(EnCours { vu: vu.clone(), ferme: Arc::clone(&ferme) });
    let tenue = Tenue { envois, ferme };
    regie.travaux.lancer(GenreTravail::Envoi, legende_de, None, move |suivi| tenir(tenue, ecoute, envoi, ferme_ms, &reseau, suivi).map(|()| None))?;
    regie.annonces.dire(Evenement::Envoi);
    Ok(vu)
}

fn tenir(tenue: Tenue, ecoute: TcpListener, envoi: Envoi, ferme_ms: u64, reseau: &AdresseLocale, suivi: &Suivi<'_>) -> Result<(), Erreur> {
    let nombre = envoi.fichiers.len();
    suivi.noter("envoi_ouvert", format!("fichiers {nombre}"));
    let debut = Instant::now();
    // Les deux horloges : le Mac arrête la première quand il dort, et la seconde peut être mise à l'heure entre-temps.
    let a_temps = || debut.elapsed() < tenue.envois.duree && millis() < ferme_ms;
    let ip = ecoute.local_addr().map_err(sans_page)?.ip();
    let (joignable, regarde) = (Cell::new(true), Cell::new(debut));
    let regarder = || {
        if regarde.get().elapsed() < REGARD {
            return;
        }
        regarde.set(Instant::now());
        let encore = reseau().map(IpAddr::V4) == Some(ip);
        // Le lien reste ouvert : l'adresse revenue, il sert de nouveau.
        if joignable.replace(encore) != encore {
            tenue.envois.changer(&tenue.ferme, |vu| vu.joignable = encore);
        }
    };
    let continuer = || {
        regarder();
        a_temps() && !tenue.ferme.load(Ordering::Relaxed) && suivi.continuer().is_ok()
    };
    let (envois, ferme) = (Arc::clone(&tenue.envois), Arc::clone(&tenue.ferme));
    let pris = servir(ecoute, envoi, continuer, move || envois.changer(&ferme, |vu| vu.ouvert = true)).map_err(sans_page)?;
    suivi.noter("envoi_ferme", format!("pris {pris} sur {nombre}"));
    suivi.continuer()
}

fn fichier(regie: &Regie, cible: &Cible) -> Result<Fichier, Erreur> {
    let choisi = cibles::ouvrir(regie, cible)?;
    Ok(Fichier { chemin: choisi.chemin, nom: nettoyer(&choisi.nom), octets: choisi.trace.octets, modifie: choisi.trace.modifie })
}

/// Seulement sur l'adresse privée de cet ordinateur : jamais sur une adresse qu'on joindrait depuis Internet, ni sur toutes à la fois.
fn ecouter(reseau: &AdresseLocale) -> Result<TcpListener, Erreur> {
    let locale = reseau().filter(|ip| ip.is_private() || ip.is_loopback()).ok_or_else(|| refus(CodeErreur::Introuvable, sans_reseau()))?;
    TcpListener::bind((locale, 0)).map_err(sans_page)
}

fn sans_page(panne: io::Error) -> Erreur {
    eprintln!("page du téléphone non ouverte : {:?}", panne.kind());
    refus(CodeErreur::Interne, dit!("L'ordinateur n'a pas laissé Régie ouvrir la page du téléphone. Vérifie que le Wi-Fi est bien connecté, puis recommence."))
}
