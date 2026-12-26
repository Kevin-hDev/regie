//! Une copie vers la bibliothèque arrêtée n'importe où : rien d'incomplet, rien de perdu, aucun reste.
use super::collection::son;
use super::*;
use crate::ecriture::coupure;
use regie_formats::{CodeErreur, EtatTravail, Evenement};

/// Une copie qui ne démarre pas fait échouer l'essai au lieu de le figer.
const ATTENTE: std::time::Duration = std::time::Duration::from_secs(5);

/// Critère 3.
#[test]
fn coupee_n_importe_ou_la_copie_ne_laisse_rien_d_incomplet() {
    for pas in 0..100 {
        let mut banc = Banc::sans_source();
        let (gros, petit) = ([son(1), vec![7; 1024 * 1024]].concat(), son(2));
        banc.poser("sons/gros.wav", &gros, 1);
        banc.poser("sons/petit.wav", &petit, 1);
        coupure::apres(Some(pas));
        let resultat = banc.tenter_elements("musique", &["sons/gros.wav", "sons/petit.wav"]);
        coupure::apres(None);
        // Les originaux ne bougent jamais.
        assert!(fs::read(banc.chemin("sons/gros.wav")).unwrap() == gros && fs::read(banc.chemin("sons/petit.wav")).unwrap() == petit);
        banc.relancer();
        let elements = banc.elements();
        assert!(elements.is_empty() || elements.len() == 2, "{} au pas {pas}", elements.len());
        assert_eq!(banc.ranges().len(), elements.len(), "reste au pas {pas} : {:?}", banc.ranges());
        for element in elements.values() {
            let attendu = if element.fichier == "gros.wav" { &gros } else { &petit };
            assert!(fs::read(banc.chemin(&format!("Regie/Bibliothèque/Musiques/{}", element.fichier))).unwrap() == *attendu, "incomplet au pas {pas}");
        }
        assert_eq!(banc.dossiers_d_elements(), 0, "dossier vide au pas {pas}");
        // Recommencer finit toujours le travail.
        let suite = banc.ajouter_elements("musique", &["sons/gros.wav", "sons/petit.wav"]);
        assert_eq!((suite.ajoutes.len() + suite.deja_la.len(), banc.ranges().len()), (2, 2));
        if resultat.is_ok() {
            assert!(pas > 8);
            return;
        }
    }
    unreachable!("la copie ne passe jamais")
}

/// La bonne copie a déjà remplacé l'ancienne quand la fiche ne s'écrit pas.
#[test]
fn reparer_une_preuve_ne_la_perd_jamais() {
    for pas in 0..100 {
        let mut banc = Banc::sans_source();
        let id = banc.musique(1);
        banc.poser("achats/a.pdf", "un", 1);
        banc.poser("achats/b.pdf", "deux", 1);
        banc.preuves(&id, &["achats/a.pdf"]).unwrap();
        let place = banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}/preuves/{}", banc.elements()[&id].preuves[0].fichier));
        fs::write(&place, "xx").unwrap();
        coupure::apres(Some(pas));
        let resultat = banc.preuves(&id, &["achats/a.pdf", "achats/b.pdf"]);
        coupure::apres(None);
        assert!(place.is_file(), "perdue au pas {pas}");
        banc.relancer();
        assert_eq!(banc.ranges().len(), 1 + banc.elements()[&id].preuves.len(), "reste au pas {pas} : {:?}", banc.ranges());
        if resultat.is_ok() {
            assert_eq!(fs::read(&place).unwrap(), b"un");
            return;
        }
    }
    unreachable!("la réparation ne passe jamais")
}

/// Un nouveau et un retrouvé dans le même lot : le second ne fait pas oublier ce que le premier a posé.
#[test]
fn remettre_un_fichier_perdu_ne_laisse_aucun_reste() {
    for pas in 0..100 {
        let mut banc = Banc::sans_source();
        let perdu = banc.musique(1);
        fs::remove_file(banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav")).unwrap();
        banc.poser("sons/a neuf.wav", son(2), 1);
        coupure::apres(Some(pas));
        let resultat = banc.tenter_elements("musique", &["sons/a neuf.wav", "sons/air 1.wav"]);
        coupure::apres(None);
        banc.relancer();
        let (elements, ranges) = (banc.elements(), banc.ranges());
        assert_eq!(banc.dossiers_d_elements(), 0, "dossier vide au pas {pas}");
        // Le retrouvé peut être revenu sans que le neuf soit entré ; jamais un fichier que nulle fiche ne désigne.
        assert!(ranges.iter().all(|r| elements.values().any(|e| *r == format!("Musiques/{}", e.fichier))), "reste au pas {pas} : {ranges:?}");
        assert!(elements.contains_key(&perdu));
        if resultat.is_ok() {
            assert_eq!(ranges.len(), 2);
            return;
        }
    }
    unreachable!("l'ajout ne passe jamais")
}

/// Critère 3.
#[test]
fn fermer_pendant_la_copie_l_arrete_et_ne_laisse_rien() {
    let banc = Banc::sans_source();
    banc.poser("sons/long.wav", "", 1);
    // Sous le plafond de 2 Go, et assez long pour que la copie dure encore.
    fs::File::options().write(true).open(banc.chemin("sons/long.wav")).unwrap().set_len(2 * 1024 * 1024 * 1024 - 1).unwrap();
    let recu = banc.ecouter();
    std::thread::scope(|fils| {
        let copie = fils.spawn(|| banc.tenter_elements("musique", &["sons/long.wav"]));
        while !matches!(recu.recv_timeout(ATTENTE).unwrap(), Evenement::Travail { travail } if matches!(travail.etat, EtatTravail::EnCours { part } if part > 0.0)) {}
        assert_eq!(banc.ranges().len(), 1);
        banc.regie.fermer();
        assert_eq!(copie.join().unwrap().unwrap_err().code, CodeErreur::Arrete);
    });
    assert!(banc.ranges().is_empty());
}

/// L'export n'était pas fini : lui seul reste dehors.
#[test]
fn un_fichier_qui_change_pendant_la_copie_reste_dehors_sans_gener_les_autres() {
    let banc = Banc::sans_source();
    banc.poser("sons/export.wav", vec![1; 3 * 1024 * 1024], 1);
    banc.poser("sons/fini.wav", son(1), 1);
    let chemin = banc.chemin("sons/export.wav");
    banc.regie.ecouter(Box::new(move |e| {
        if matches!(&e, Evenement::Travail { travail } if matches!(travail.etat, EtatTravail::EnCours { .. })) {
            super::fabrique::vieillir(&chemin, 9);
        }
    }));
    let ajout = banc.ajouter_elements("musique", &["sons/export.wav", "sons/fini.wav"]);
    assert_eq!((ajout.ajoutes.len(), ajout.refuses.len()), (1, 1));
    assert!(ajout.refuses[0].message.contains("changé pendant la copie") && banc.ranges().len() == 1);
}

#[test]
fn changer_d_atelier_pendant_la_copie_n_y_fait_rien_entrer() {
    let banc = Banc::sans_source();
    banc.poser("sons/un.wav", vec![1; 3 * 1024 * 1024], 1);
    let autre = banc.autoriser("Autre");
    let recu = banc.ecouter();
    std::thread::scope(|fils| {
        let copie = fils.spawn(|| banc.tenter_elements("musique", &["sons/un.wav"]));
        while !matches!(recu.recv_timeout(ATTENTE).unwrap(), Evenement::Travail { .. }) {}
        let change = banc.agir(json!({ "type": "choisir_atelier", "lieu": autre, "modele": "video_courte" }));
        // Selon qui passe d'abord, la copie a fini avant, ou elle est refusée : jamais dans le mauvais dossier.
        let resultat = copie.join().unwrap();
        change.unwrap();
        assert!(resultat.is_ok() != resultat.is_err_and(|e| e.code == CodeErreur::ChangeAilleurs));
    });
    assert!(banc.bibliotheque().is_empty() && !banc.chemin("Autre/bibliotheque").exists());
}
