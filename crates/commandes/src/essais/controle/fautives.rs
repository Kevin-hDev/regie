//! Un défaut à la fois : chacun est attrapé, et lui seul.
use super::super::bibliotheque::changer;
use super::super::musique::retirer;
use super::super::poser::{a, ranger};
use super::*;
use regie_formats::{Alerte, EtatFichier, Licence, LicenceNotee, Taille};
use std::collections::BTreeSet;

/// Les points attendus, avec ce qu'ils trouvent.
type Attendu = Vec<(Sujet, Vec<Constat>)>;

struct Cas {
    nom: &'static str,
    film: &'static str,
    /// Combien de points retiennent la vidéo sur TikTok, et sur Instagram. Rien : elle ne sort nulle part.
    reseaux: Option<[u32; 2]>,
    /// Abîme la vidéo saine, et dit ce qui doit s'attraper.
    faute: fn(&Banc, &Id) -> Attendu,
}

const LES_DEUX: [Reseau; 2] = [Reseau::Tiktok, Reseau::Instagram];
/// Celle de `pointu.mp4`.
const CRETE: f64 = -0.2;
const VERTICALE: Taille = Taille { largeur: 1080, hauteur: 1920 };

fn cas(nom: &'static str, film: &'static str, reseaux: Option<[u32; 2]>, faute: fn(&Banc, &Id) -> Attendu) -> Cas {
    Cas { nom, film, reseaux, faute }
}

fn un(sujet: Sujet, constats: impl IntoIterator<Item = Constat>) -> Attendu {
    vec![(sujet, constats.into_iter().collect())]
}

fn du_fichier() -> Vec<Cas> {
    vec![
        cas("trop petite", "petit.mp4", Some([1, 1]), |_, _| un(Sujet::Format, LES_DEUX.map(|reseau| Constat::AutreTaille { reseau, largeur: 720, hauteur: 1280, voulue: VERTICALE }))),
        cas("codec de l'image", "mpeg4.mp4", Some([1, 1]), |_, _| un(Sujet::Format, LES_DEUX.map(|reseau| Constat::CodecImage { reseau, codec: "mpeg4".into() }))),
        cas("codec du son", "mp3.mp4", Some([0, 1]), |_, _| un(Sujet::Format, [Constat::CodecSon { reseau: Reseau::Instagram, codec: "mp3".into() }])),
        cas("trop courte", "court.mp4", Some([0, 1]), |_, _| un(Sujet::Duree, [Constat::TropCourte { reseau: Reseau::Instagram, duree_s: 2.0, min_s: 3.0 }])),
        cas("trop longue", "sain.mp4", Some([1, 0]), |banc, _| {
            let mut compte = compte("a", &LES_DEUX);
            compte.reseaux.get_mut(&Reseau::Tiktok).unwrap().duree_max_s = Some(3.5);
            banc.comptes(&[compte]);
            un(Sujet::Duree, [Constat::TropLongue { reseau: Reseau::Tiktok, duree_s: 4.0, max_s: 3.5 }])
        }),
        cas("sans piste de son", "sans-son.mp4", Some([1, 1]), |_, _| un(Sujet::Volume, [Constat::SansSon])),
        cas("son muet", "muet.mp4", Some([1, 1]), |_, _| un(Sujet::Volume, [Constat::SansSon])),
        cas("volume trop bas", "faible.mp4", Some([1, 1]), |_, _| un(Sujet::Volume, [Constat::Niveau { lufs: -21.8, voulu: -14.0, ecart: 1.0 }])),
        cas("crête trop haute", "pointu.mp4", Some([1, 1]), |_, _| un(Sujet::Volume, [Constat::Crete { crete_db: CRETE, max_db: -1.0 }])),
        cas("image arrêtée", "fige.mp4", Some([1, 1]), |banc, _| {
            banc.lecon(json!({ "type": "fige", "des_s": 1.5 }));
            un(Sujet::Figes, [Constat::Fige { debut_s: 2.0, fin_s: 4.0 }])
        }),
        cas("vidéo effacée", "sain.mp4", Some([1, 1]), |banc, _| {
            fs::remove_file(banc.chemin("clips/lac/lac.mp4")).unwrap();
            un(Sujet::Fichier, [Constat::FichierAbsent { etat: EtatFichier::Introuvable }])
        }),
        cas("en cours d'écriture", "sain.mp4", Some([1, 1]), |banc, _| {
            let entier = film("sain.mp4");
            fs::write(banc.chemin("clips/lac/lac.mp4"), &entier[..entier.len() / 2]).unwrap();
            banc.vue_quand("lac", |v| v.fichier == EtatFichier::EnEcriture);
            un(Sujet::Fichier, [Constat::FichierAbsent { etat: EtatFichier::EnEcriture }])
        }),
    ]
}

fn autour() -> Vec<Cas> {
    let cas = |nom, reseaux, faute| cas(nom, "sain.mp4", reseaux, faute);
    vec![
        cas("aucun compte", None, |banc, _| {
            banc.comptes(&[]);
            un(Sujet::Compte, [Constat::SansCompte])
        }),
        cas("deux comptes", None, |banc, _| {
            banc.comptes(&[compte("a", &LES_DEUX), compte("b", &LES_DEUX)]);
            un(Sujet::Compte, [Constat::CompteAChoisir])
        }),
        cas("aucun réseau", None, |banc, id| {
            banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "a", "sans": ["tiktok", "instagram"] }));
            un(Sujet::Compte, [Constat::SansReseau])
        }),
        cas("sans couverture", Some([1, 1]), |banc, _| {
            fs::remove_file(banc.chemin("clips/lac/couverture.jpg")).unwrap();
            un(Sujet::Couverture, [Constat::SansCouverture])
        }),
        cas("couverture carrée", Some([1, 1]), |banc, _| {
            fs::write(banc.chemin("clips/lac/couverture.jpg"), film("carree.jpg")).unwrap();
            un(Sujet::Couverture, [Constat::FormeCouverture { largeur: 64, hauteur: 64, voulue: VERTICALE }])
        }),
        cas("couverture illisible", Some([1, 1]), |banc, _| {
            fs::write(banc.chemin("clips/lac/couverture.jpg"), "pas une image").unwrap();
            un(Sujet::Couverture, [Constat::PasMesure])
        }),
        cas("légende vide", Some([1, 1]), |banc, _| {
            fs::write(banc.chemin("clips/lac/legende.txt"), " \n").unwrap();
            un(Sujet::Legende, LES_DEUX.map(|reseau| Constat::SansLegende { reseau }))
        }),
        cas("légende trop longue", Some([0, 1]), |banc, id| {
            banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "instagram", "texte": "é".repeat(2_201) }));
            un(Sujet::Legende, [Constat::LegendeLongue { reseau: Reseau::Instagram, longueur: 2_201, max: 2_200 }])
        }),
        cas("retour ouvert", Some([1, 1]), |banc, id| {
            banc.retour(id, "Plus lent").unwrap();
            un(Sujet::Retours, [Constat::RetoursOuverts { nombre: 1 }])
        }),
        cas("erreur à regarder", Some([1, 1]), |banc, _| un(Sujet::Lecon { lecon: banc.lecon(json!({ "type": "a_regarder" })) }, [Constat::ARegarder])),
        cas("erreur revenue", Some([1, 1]), |banc, id| {
            let sujet = Sujet::Lecon { lecon: banc.lecon(json!({ "type": "a_regarder" })) };
            banc.juger(id, &json!(sujet), Some("present"), None).unwrap();
            un(sujet, [Constat::Present])
        }),
    ]
}

/// Le morceau « calme », déjà dans la vidéo, avec cette licence.
fn deja_dedans(banc: &Banc, id: &Id, licence: Licence, credit: &str) -> Id {
    changer(banc, "calme", |e| (e.titre, e.credit, e.licence) = ("Calme".into(), credit.into(), Some(LicenceNotee { licence, version_cc: Default::default(), precision: String::new(), fin: None }))).unwrap();
    banc.decider(id, "deja_dedans", &["calme"]).unwrap();
    Id::try_from("calme".to_owned()).unwrap()
}

fn de_la_musique() -> Vec<Cas> {
    let cas = |nom, faute| cas(nom, "sain.mp4", Some([1, 1]), faute);
    vec![
        cas("musique à choisir", |banc, id| {
            banc.decider(id, "a_choisir", &[]).unwrap();
            un(Sujet::Musique, [Constat::MusiqueAChoisir])
        }),
        cas("déjà dedans, sans dire laquelle", |banc, id| {
            banc.decider(id, "deja_dedans", &[]).unwrap();
            un(Sujet::Musique, [Constat::MorceauxInconnus])
        }),
        cas("morceau retiré", |banc, id| {
            let element = deja_dedans(banc, id, Licence::CreeeParMoi, "");
            retirer(banc, "calme");
            un(Sujet::Musique, [Constat::MorceauRetire { element }])
        }),
        cas("licence non commerciale", |banc, id| {
            let element = deja_dedans(banc, id, Licence::CcByNc, "Calme, par Alba");
            fs::write(banc.chemin("clips/lac/legende.txt"), "Le lac au matin\n\nCalme, par Alba").unwrap();
            un(Sujet::Musique, [Constat::Morceau { element, titre: "Calme".into(), alerte: Alerte::NonCommercial }])
        }),
        cas("crédit oublié", |banc, id| {
            deja_dedans(banc, id, Licence::CcBy, "Calme, par Alba");
            un(Sujet::Credits, LES_DEUX.map(|reseau| Constat::SansCredit { reseau, credit: "Calme, par Alba".into() }))
        }),
    ]
}

/// Le son va encore changer : son volume n'est pas à juger, et ce sont donc deux points.
fn pas_encore_posee() -> Cas {
    cas("musique à poser", "sain.mp4", Some([2, 2]), |banc, id| {
        ranger(banc, "calme");
        let octets = super::super::plateau::media("son.m4a").len() as u64;
        changer(banc, "calme", |e| (e.octets, e.licence) = (octets, Some(LicenceNotee { licence: Licence::CreeeParMoi, version_cc: Default::default(), precision: String::new(), fin: None }))).unwrap();
        banc.regler(id, "ajouter", a(-19.0)).unwrap();
        vec![(Sujet::Volume, vec![Constat::PasMesure]), (Sujet::Musique, vec![Constat::MusiqueAPoser])]
    })
}

/// Un constat neuf ne compile pas ici tant qu'il n'a pas son rang ; `CONSTATS` est le dernier, plus un.
fn rang(constat: &Constat) -> usize {
    match constat {
        Constat::PasMesure => 0,
        Constat::ARegarder => 1,
        Constat::Present => 2,
        Constat::SansCompte => 3,
        Constat::CompteAChoisir => 4,
        Constat::SansReseau => 5,
        Constat::FichierAbsent { .. } => 6,
        Constat::AutreTaille { .. } => 7,
        Constat::CodecImage { .. } => 8,
        Constat::CodecSon { .. } => 9,
        Constat::TropCourte { .. } => 10,
        Constat::TropLongue { .. } => 11,
        Constat::SansSon => 12,
        Constat::Niveau { .. } => 13,
        Constat::Crete { .. } => 14,
        Constat::Fige { .. } => 15,
        Constat::SansCouverture => 16,
        Constat::FormeCouverture { .. } => 17,
        Constat::SansLegende { .. } => 18,
        Constat::LegendeLongue { .. } => 19,
        Constat::MusiqueAChoisir => 20,
        Constat::MusiqueAPoser => 21,
        Constat::MorceauxInconnus => 22,
        Constat::MorceauRetire { .. } => 23,
        Constat::Morceau { .. } => 24,
        Constat::SansCredit { .. } => 25,
        Constat::RetoursOuverts { .. } => 26,
    }
}
const CONSTATS: usize = 27;

/// Fabrique la vidéo, l'abîme, puis compare. Rend les rangs de ce qui a été trouvé.
fn verifier(Cas { nom, film, reseaux, faute }: &Cas) -> Vec<usize> {
    let (banc, id) = finie(programmes(), film);
    let attendu = faute(&banc, &id);
    let controle = banc.regardee(&id);
    let mut trouve = restent(&controle);
    for constat in trouve.iter_mut().flat_map(|(_, constats)| constats) {
        // L'encodeur du son ne rend pas la même crête sur tous les processeurs : -0,3 sous Windows, -0,2 sur Mac.
        if let Constat::Crete { crete_db, .. } = constat {
            assert!((*crete_db - CRETE).abs() < 0.15, "{nom} : {crete_db}");
            *crete_db = CRETE;
        }
    }
    assert_eq!(trouve, attendu, "{nom}");
    let retenue: Vec<(Reseau, u32)> = controle.reseaux.iter().map(|r| (r.reseau, r.restent)).collect();
    assert_eq!(retenue, reseaux.map_or(Vec::new(), |nombres| LES_DEUX.into_iter().zip(nombres).collect()), "{nom}");
    attendu.iter().flat_map(|(_, constats)| constats).map(rang).collect()
}

#[test]
fn chaque_defaut_est_attrape_et_lui_seul() {
    let cas: Vec<Cas> = [du_fichier(), autour(), de_la_musique(), vec![pas_encore_posee()]].into_iter().flatten().collect();
    let vus: BTreeSet<usize> = std::thread::scope(|fils| {
        let paquets: Vec<_> = cas.chunks(cas.len().div_ceil(4)).map(|paquet| fils.spawn(move || paquet.iter().flat_map(verifier).collect::<Vec<_>>())).collect();
        paquets.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    assert_eq!(vus, (0..CONSTATS).collect(), "chaque constat a son cas");
}
