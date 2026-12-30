//! Ce que pèsent une fiche et un élément sur le disque, contre la borne qui les lit. `cargo test pesee -- --nocapture` donne les chiffres.
use super::*;
use regie_formats::bornes::*;
use regie_formats::{Auteur, Element, EtatRetour, Fabrique, Licence, LicenceNotee, Mesures, Musique, Partie, Piece, Piste, Point, PointVolume, Preuve, Reclamation, Reseau, Retour, Role, Volume};

const ROLES: [Role; 5] = [Role::Regarder, Role::Finale, Role::Couverture, Role::Script, Role::Legende];
const RESEAUX: [&str; 7] = ["tiktok", "instagram", "youtube", "facebook", "linkedin", "x", "autre"];

fn poids(valeur: &impl serde::Serialize) -> u64 {
    serde_json::to_string_pretty(valeur).unwrap().len() as u64
}

fn id(texte: String) -> Id {
    Id::try_from(texte).unwrap()
}

fn musique(pistes: usize, parties: usize, points: usize) -> Musique {
    let volume = Volume::Points((0..points).map(|i| PointVolume { t: 12.345 + i as f64, db: -12.345 }).collect());
    let partie = |_| Partie { id: nouvel_id(), morceau: id("a".repeat(40)), debut_s: 12.345, depart_s: 12.345, duree_s: Some(12.345), vitesse: 1.05, garder_hauteur: true, volume: volume.clone(), fondu_debut_s: 1.255, fondu_fin_s: 1.255, baisse_db: None };
    let mut reste: Vec<Partie> = (0..parties).map(partie).collect();
    let mut rangees: Vec<Piste> = (0..pistes).map(|_| Piste { id: nouvel_id(), coupee: false, parties: reste.pop().into_iter().collect() }).collect();
    rangees[0].parties.append(&mut reste);
    Musique { choix: regie_formats::ChoixMusique::Ici, deja: Default::default(), pistes: rangees }
}

fn fiche(retours: usize, texte: &str, reponse: &str, musique: Musique, legendes: usize, legende: &str) -> Fiche {
    let retour = |i: usize| Retour { id: nouvel_id(), instant_s: 12.345 + i as f64, texte: texte.into(), point: Some(Point { x: 0.512_345, y: 0.312_345 }), etat: EtatRetour::Fait, reponse: Some(reponse.into()), reponse_par: Default::default(), par: Auteur::Ia, cree_le: maintenant() };
    let chemin = "2026/12/2026-12-25-une-video-au-nom-assez-long/publication/une-video.mp4";
    let piece = |role| (role, Piece { chemin: chemin.into(), repere: crate::reperes::inconnu(123_456_789), choisi: false });
    Fiche {
        version: VERSION_FICHE, id: nouvel_id(), revision: 1, titre: "Une vidéo au nom assez long pour tenir sur deux lignes".into(), source: nouvel_id(), dossier: "2026/12/2026-12-25-une-video-au-nom-assez-long".into(),
        pieces: ROLES.map(piece).into(), ecartes: Default::default(), etape: Etape::Publiee, retours: (0..retours).map(retour).collect(), musique,
        legendes: RESEAUX[..legendes].iter().map(|r| (reseau(r), legende.into())).collect(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), sorties: Default::default(), idee: None, accroche: None, hors_montages: None, creee_le: maintenant(), modifiee_le: maintenant(),
    }
}

fn reseau(nom: &str) -> Reseau {
    serde_json::from_value(json!(nom)).unwrap()
}

/// 7 : cinq mille vidéos à cinquante retours, une musique ordinaire et trois légendes.
#[test]
fn cinq_mille_fiches_ordinaires_tiennent_ensemble() {
    let retour = "Le texte arrive trop tard sur la voix, avance-le d'une demi-seconde et agrandis-le un peu. ".repeat(2);
    let ordinaire = fiche(50, &retour, "Avancé d'une demi-seconde, et agrandi.", musique(2, 3, 4), 3, &"Une légende de publication, avec ses mots-clés. #balcon ".repeat(9));
    ordinaire.verifier().unwrap();
    let (une, toutes) = (poids(&ordinaire), poids(&ordinaire) * VIDEOS_MAX as u64);
    println!("fiche ordinaire : {une} octets, dont musique {} ; {VIDEOS_MAX} : {} Mo sur {}", poids(&ordinaire.musique), toutes >> 20, FICHES_OCTETS >> 20);
    assert!(toutes <= FICHES_OCTETS);
    let valeurs = serde_json::to_string(&ordinaire).unwrap().matches([',', '[', '{']).count() * VIDEOS_MAX;
    println!("{valeurs} valeurs sur {ACTION_VALEURS}");
    assert!(valeurs * 2 <= ACTION_VALEURS);
}

/// Le pire texte : un caractère de contrôle, que JSON écrit en six octets. Puis le pire texte qu'on tape vraiment : un émoji, quatre octets.
#[test]
fn une_fiche_et_un_element_pleins_se_relisent() {
    for (nom, signe) in [("contrôle", "\u{1}"), ("émoji", "🎬")] {
        let (long, court, chemin) = (signe.repeat(RETOUR_CARACTERES), signe.repeat(NOM_CARACTERES), signe.repeat(CHEMIN_CARACTERES / signe.len()));
        let mut pleine = fiche(RETOURS_MAX, &long, &long, musique(PISTES_MAX, PARTIES_MAX, POINTS_VOLUME_MAX), RESEAUX.len(), &signe.repeat(LEGENDE_CARACTERES));
        pleine.musique.deja = (0..PARTIES_MAX).map(|_| nouvel_id()).collect();
        (pleine.titre, pleine.dossier, pleine.creee_le, pleine.modifiee_le) = (court.clone(), chemin.clone(), court.clone(), court.clone());
        pleine.retours.iter_mut().for_each(|r| r.cree_le.clone_from(&court));
        pleine.pieces.values_mut().for_each(|p| (p.chemin, p.repere.bouts) = (chemin.clone(), court.clone()));
        let fabrique = Fabrique { chemin: chemin.clone(), empreintes: vec![court.clone(); FABRIQUE_VERSIONS], sous_titres: vec![court.clone(); FABRIQUE_VERSIONS], depart: Some(chemin.clone()), reglages: court.clone(), element: Some(id("a".repeat(40))), le: court.clone() };
        pleine.fabriques = ROLES.map(|role| (role, fabrique.clone())).into();
        pleine.verifier().unwrap();

        let preuve = |i| Preuve { id: id(format!("{i:040}")), nom: court.clone(), fichier: court.clone(), empreinte: court.clone(), octets: u64::MAX, ajoutee_le: court.clone() };
        let reclamation = |i| Reclamation { id: id(format!("{i:040}")), texte: long.clone(), video: Some(nouvel_id()), reseau: Some(reseau("instagram")), reglee: true, cree_le: court.clone() };
        let plein = Element {
            titre: court.clone(), auteur: court.clone(), lien: signe.repeat(LIEN_CARACTERES), fichier: court.clone(), empreinte: court.clone(), credit: long.clone(), cree_le: court.clone(), modifie_le: court.clone(),
            etiquettes: (0..ETIQUETTES_MAX).map(|i| format!("{i:02}{}", signe.repeat(NOM_CARACTERES - 2))).collect(),
            licence: Some(LicenceNotee { licence: Licence::Autre, version_cc: Default::default(), precision: court.clone(), fin: Some(court.clone()) }),
            mesures: Some(Mesures { duree_s: 12_345.678, largeur: Some(3840), hauteur: Some(2160), images_par_s: Some(59.94), codec_video: Some(court.clone()), codec_son: Some(court.clone()) }),
            preuves: (0..PREUVES_MAX).map(preuve).collect(), reclamations: (0..RECLAMATIONS_MAX).map(reclamation).collect(), ..super::bibliotheque::element("son")
        };
        plein.verifier().unwrap();
        println!("{nom} : fiche pleine {} octets sur {FICHE_OCTETS}, élément plein {} octets sur {ELEMENT_OCTETS}", poids(&pleine), poids(&plein));
        assert!(poids(&pleine) <= FICHE_OCTETS && poids(&plein) <= ELEMENT_OCTETS);
    }
}
