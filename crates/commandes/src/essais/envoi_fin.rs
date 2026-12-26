//! La fin d'un envoi, d'où qu'elle vienne : téléchargement coupé, port rendu, plus rien à l'ancienne adresse.
use super::envoi::{couper, demander, port_rendu, relier};
use super::fabrique::attendre;
use super::*;
use crate::envoi::Envois;
use regie_formats::{EtatTravail, Evenement};
use std::io::Read;
use std::net::{Ipv4Addr, TcpStream};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

/// Un gros film dont un téléphone n'a lu que le début.
fn en_plein_telechargement(banc: &Banc) -> (String, TcpStream) {
    let film = fs::File::create(banc.chemin("videos/gros.mp4")).unwrap();
    film.set_len(200_000_000).unwrap();
    let adresse = banc.envoyer(&["gros.mp4"], None).unwrap().adresse;
    let mut telephone = relier(&adresse, "f/0").unwrap();
    telephone.read_exact(&mut [0; 1000]).unwrap();
    (adresse, telephone)
}

fn coupe(mut telephone: TcpStream) {
    let mut reste = Vec::new();
    let fin = telephone.read_to_end(&mut reste);
    assert!(fin.is_err() && reste.len() < 100_000_000, "{fin:?} {}", reste.len());
}

#[test]
fn le_clic_l_arret_du_travail_et_la_fermeture_de_regie_coupent_tout() {
    let fins: [fn(&Banc); 3] = [
        |banc| drop(banc.ok(json!({ "type": "fermer_envoi" }))),
        |banc| {
            let travail = banc.travaux().into_iter().find(|t| matches!(t.etat, EtatTravail::EnCours { .. })).unwrap();
            banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
            assert_eq!(banc.fin(&travail.id), EtatTravail::Arrete);
        },
        |banc| banc.regie.fermer(),
    ];
    for finir in fins {
        let banc = Banc::avec_deux_films();
        let (adresse, telephone) = en_plein_telechargement(&banc);
        attendre("le départ du travail", || matches!(banc.etats_d_envoi()[..], [EtatTravail::EnCours { .. }]).then_some(()));
        let debut = Instant::now();
        finir(&banc);
        let duree = debut.elapsed();
        port_rendu(&adresse);
        assert!(duree < Duration::from_secs(1), "{duree:?}");
        assert!(banc.regie.envois.voir().is_none());
        coupe(telephone);
    }
}

#[test]
fn une_regie_fermee_n_ouvre_plus_rien() {
    let banc = Banc::avec_deux_films();
    banc.regie.fermer();
    assert!(banc.envoyer(&["lac.mp4"], None).is_err());
    assert!(banc.regie.envois.voir().is_none());
}

#[test]
fn l_echeance_coupe_meme_un_telechargement() {
    let mut banc = Banc::avec_deux_films();
    banc.regie.envois = Arc::new(Envois::new(Arc::clone(&banc.regie.annonces), Duration::from_millis(1500)));
    let recu = banc.ecouter();
    let debut = Instant::now();
    let (adresse, telephone) = en_plein_telechargement(&banc);
    attendre("l'échéance", || banc.envoi().is_none().then_some(()));
    let duree = debut.elapsed();
    assert!((Duration::from_millis(1400)..Duration::from_millis(2500)).contains(&duree), "{duree:?}");
    port_rendu(&adresse);
    coupe(telephone);
    assert_eq!(recu.try_iter().filter(|e| *e == Evenement::Envoi).count(), 2);
}

#[test]
fn un_nouvel_envoi_ferme_l_ancien() {
    let banc = Banc::avec_deux_films();
    let (ancienne, telephone) = en_plein_telechargement(&banc);
    let nouvelle = banc.envoyer(&["lac.mp4"], None).unwrap().adresse;
    assert_ne!(couper(&ancienne).1, couper(&nouvelle).1);
    port_rendu(&ancienne);
    coupe(telephone);
    assert_eq!(demander(&nouvelle, "f/0"), (200, "le lac".to_owned()));
    // L'ancien chemin ne vaut rien à la nouvelle adresse.
    let croisee = format!("http://{}{}", couper(&nouvelle).0, couper(&ancienne).1);
    assert_eq!(demander(&croisee, "").0, 404);
}

/// Deux clics au même instant : un seul envoi reste, et c'est celui que Régie montre.
#[test]
fn des_ouvertures_ensemble_n_en_laissent_qu_une() {
    let banc = Banc::avec_deux_films();
    let adresses: Vec<String> = std::thread::scope(|s| {
        let fils: Vec<_> = (0..4).map(|_| s.spawn(|| banc.envoyer(&["lac.mp4"], None).unwrap().adresse)).collect();
        fils.into_iter().map(|f| f.join().unwrap()).collect()
    });
    let reste = banc.envoi().unwrap().adresse;
    let ouvertes: Vec<&String> = adresses.iter().filter(|a| TcpStream::connect(couper(a).0).is_ok()).collect();
    assert_eq!(ouvertes, [&reste]);
}

/// Un écran prévenu que la page est vue peut la fermer aussitôt : personne n'attend personne.
#[test]
fn une_oreille_peut_fermer_l_envoi_qu_on_lui_annonce() {
    let Banc { dossier, regie } = Banc::avec_deux_films();
    let regie = Arc::new(regie);
    let (faible, dite): (Weak<Regie>, Arc<OnceLock<bool>>) = (Arc::downgrade(&regie), Arc::default());
    let note = Arc::clone(&dite);
    regie.ecouter(Box::new(move |evenement| {
        let regie = faible.upgrade().filter(|r| evenement == Evenement::Envoi && r.envois.voir().is_some_and(|e| e.ouvert));
        if let Some(regie) = regie {
            let ferme = regie.agir(action(json!({ "type": "fermer_envoi" })));
            note.get_or_init(|| ferme.is_ok());
        }
    }));
    let ouverte = action(json!({ "type": "ouvrir_envoi", "fichiers": [{ "type": "source", "source": "s", "chemin": "lac.mp4" }], "legende_de": null }));
    let Ok(Reponse::OuvrirEnvoi(vu)) = regie.agir(ouverte) else { unreachable!() };
    let debut = Instant::now();
    // La page peut être coupée en route : c'est ce qui a été demandé.
    let _coupee = relier(&vu.adresse, "").unwrap().read_to_end(&mut Vec::new());
    assert!(attendre("la fermeture", || dite.get().copied()) && debut.elapsed() < Duration::from_secs(1), "{:?}", debut.elapsed());
    port_rendu(&vu.adresse);
    drop((regie, dossier));
}

/// Le Wi-Fi de l'ordinateur se coupe pendant que la page est ouverte : l'écran le sait, une fois à chaque changement.
#[test]
fn une_adresse_perdue_puis_retrouvee_se_dit() {
    let banc = Banc::avec_deux_films();
    let reseau = Arc::new(Mutex::new(Some(Ipv4Addr::LOCALHOST)));
    let lu = Arc::clone(&reseau);
    let banc = Banc { dossier: banc.dossier, regie: banc.regie.avec_reseau(Box::new(move || *lu.lock().unwrap())) };
    let adresse = banc.envoyer(&["lac.mp4"], None).unwrap().adresse;
    assert!(banc.envoi().unwrap().joignable);
    let recu = banc.ecouter();
    for (ip, joignable) in [(None, false), (Some(Ipv4Addr::LOCALHOST), true), (Some(Ipv4Addr::new(192, 168, 1, 7)), false)] {
        *reseau.lock().unwrap() = ip;
        attendre("le changement de réseau", || (banc.envoi()?.joignable == joignable).then_some(()));
    }
    assert_eq!(recu.try_iter().filter(|e| *e == Evenement::Envoi).count(), 3);
    // Le lien n'est pas fermé pour autant : le Wi-Fi revenu, il sert encore.
    assert_eq!(demander(&adresse, "f/0"), (200, "le lac".to_owned()));
}
