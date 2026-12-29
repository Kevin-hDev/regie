//! Une vidéo dupliquée : ce qui passe à la seconde, ce qui reste à la première, et rien si elle s'arrête en route.
use super::*;
use crate::essais::coupures::couper;
use crate::essais::historique::{basculer, dernier};
use regie_formats::{CodeErreur, Evenement, Reseau, Role};

const CLIP: &str = "Les semis/3 Clips/semis.mp4";
const VENU: &str = "Les semis/médias/pluie.mp4";
const AILLEURS: &str = "La serre/3 Clips/serre.mp4";

fn media(id: &str, source: &Id, chemin: &str) -> MediaMontage {
    let origine = OrigineMedia::Fichier { source: source.clone(), chemin: chemin.into(), repere: Repere { octets: 4, bouts: "a".into() } };
    MediaMontage { id: Id::try_from(id.to_owned()).unwrap(), origine, nom: chemin.rsplit('/').next().unwrap().into(), genre: Genre::Video, mesures: mesures(60.0) }
}

/// Montée avec un clip de son dossier, un fichier venu d'ailleurs, un film d'une autre vidéo et un fichier parti du disque.
fn pleine() -> Scene {
    let scene = Scene::montee();
    let banc = &scene.banc;
    for (chemin, contenu) in [(CLIP, "clip"), (VENU, "pluie"), (AILLEURS, "serre"), ("Les semis/3 Clips/inutile.mp4", "reste"), ("Les semis/6 Publication/legende.txt", "Semez !"), ("Les semis/1 Script/script.txt", "Au printemps")] {
        banc.poser(&format!("Regie/Mes vidéos/{chemin}"), contenu, 1);
    }
    banc.poser("Regie/Mes vidéos/Les semis/médias/.regie-medias", "", 1);
    banc.ok(json!({ "type": "designer", "video": scene.id, "role": "legende", "chemin": "Les semis/6 Publication/legende.txt" }));
    let source = banc.sources().remove(0).id;
    scene.poser_sans_page(|m| m.medias.extend([media("venu", &source, VENU), media("ailleurs", &source, AILLEURS), media("parti", &source, "Les semis/parti.mp4")])).unwrap();
    scene
}

fn demande_de(id: &Id) -> Value {
    json!({ "type": "dupliquer_video", "video": id })
}

fn dupliquer(banc: &Banc, id: &Id) -> Id {
    let Reponse::DupliquerVideo(creee) = banc.ok(demande_de(id)) else { unreachable!() };
    creee.video
}

fn chemins(montage: &Montage) -> Vec<&str> {
    montage.medias.iter().filter_map(|m| if let OrigineMedia::Fichier { chemin, .. } = &m.origine { Some(chemin.as_str()) } else { None }).collect()
}

fn dans(banc: &Banc, chemin: &str) -> String {
    fs::read_to_string(banc.chemin(&format!("Regie/Mes vidéos/{chemin}"))).unwrap()
}

#[test]
fn elle_reprend_les_textes_le_montage_et_ses_fichiers() {
    let scene = pleine();
    let (banc, id) = (&scene.banc, &scene.id);
    banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": "Semez vite" }));
    banc.ok(json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.0, "texte": "Trop long", "point": null }));
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": CLIP }));
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "publiee" } }));
    let (premiere, montage) = (banc.fiche(id), scene.montage());
    let recu = banc.ecouter();

    let neuve = dupliquer(banc, id);
    assert!(recu.try_iter().any(|e| e == Evenement::Videos { videos: None }));
    let fiche = banc.fiche(&neuve);
    let listes = banc.demarrage().atelier.unwrap().fiche.listes;
    assert_eq!((fiche.titre.as_str(), fiche.dossier.as_str(), &fiche.source), ("Les semis (copie)", "Les semis (copie)", &premiere.source));
    assert_eq!(fiche.etape, Etape::EnCours { liste: listes[0].id.clone(), etape: listes[0].etapes[0].id.clone() });
    assert_eq!(fiche.legendes[&Reseau::Tiktok], "Semez vite");
    assert!(fiche.retours.is_empty() && fiche.sorties.is_empty() && fiche.pieces.keys().eq([&Role::Script, &Role::Legende]));
    assert_eq!((dans(banc, &fiche.pieces[&Role::Script].chemin), dans(banc, &fiche.pieces[&Role::Legende].chemin)), ("Au printemps".into(), "Semez !".into()));

    let copie = vu(banc, &neuve).montage;
    assert_eq!(chemins(&copie), ["Les semis (copie)/3 Clips/semis.mp4", "Les semis (copie)/médias/pluie.mp4", AILLEURS, "Les semis/parti.mp4"]);
    assert_eq!((dans(banc, "Les semis (copie)/3 Clips/semis.mp4"), dans(banc, "Les semis (copie)/médias/pluie.mp4")), ("clip".into(), "pluie".into()));
    assert_eq!((&copie.video, &copie.plans, &copie.pistes), (&neuve, &montage.plans, &montage.pistes));
    // Le fichier dont le montage ne se sert pas reste où il est, et le dossier « médias » reste reconnu.
    assert!(!banc.chemin("Regie/Mes vidéos/Les semis (copie)/3 Clips/inutile.mp4").exists());
    assert!(banc.chemin("Regie/Mes vidéos/Les semis (copie)/médias/.regie-medias").is_file() && banc.chemin("Regie/Mes vidéos/Les semis (copie)/4 Voix et sons").is_dir());
    // La première n'a pas bougé, et la relecture ne trouve rien de neuf.
    assert_eq!((banc.fiche(id), scene.montage(), banc.videos().len()), (premiere, montage, 2));
    assert_eq!((banc.relire().ajoutees, chemins(&vu(banc, &neuve).montage).len()), (0, 4));
}

#[test]
fn les_copies_se_numerotent_et_repartent_du_premier_titre() {
    let scene = Scene::nue();
    let titre = |id: &Id| scene.banc.fiche(id).titre;
    let copie = dupliquer(&scene.banc, &scene.id);
    let seconde = dupliquer(&scene.banc, &scene.id);
    let d_une_copie = dupliquer(&scene.banc, &copie);
    assert_eq!([titre(&copie), titre(&seconde), titre(&d_une_copie)], ["Les semis (copie)", "Les semis (copie 2)", "Les semis (copie 3)"]);
    scene.banc.ok(json!({ "type": "renommer", "video": scene.id, "titre": "é".repeat(200) }));
    let longue = titre(&dupliquer(&scene.banc, &scene.id));
    assert!(longue.chars().count() == 200 && longue.ends_with("é (copie)"), "{longue}");
}

#[test]
fn annulee_puis_retablie_comme_une_creation() {
    let scene = pleine();
    let neuve = dupliquer(&scene.banc, &scene.id);
    assert_eq!(dernier(&scene.banc).quoi, "Vidéo dupliquée");
    basculer(&scene.banc, "annuler");
    assert!(scene.banc.videos().iter().map(|v| &v.id).eq([&scene.id]) && dans(&scene.banc, "Les semis (copie)/3 Clips/semis.mp4") == "clip");
    basculer(&scene.banc, "retablir");
    assert_eq!(chemins(&vu(&scene.banc, &neuve).montage)[0], "Les semis (copie)/3 Clips/semis.mp4");
}

/// Un film parmi d'autres dans un même dossier : la copie va dans « Mes vidéos », et le film reste où il est.
#[test]
fn celle_qui_n_a_pas_de_dossier_a_elle_va_dans_mes_videos() {
    let banc = Banc::sans_source();
    banc.poser("vrac/lac.mp4", "film", 1);
    banc.poser("vrac/lac script.txt", "Le lac", 1);
    banc.ajouter("vrac", "fichier");
    let id = banc.videos().remove(0).id;
    let neuve = banc.fiche(&dupliquer(&banc, &id));
    assert_eq!(neuve.pieces[&Role::Script].chemin, "lac (copie)/1 Script/lac script.txt", "{neuve:?}");
    assert_eq!(dans(&banc, "lac (copie)/1 Script/lac script.txt"), "Le lac");
    assert_eq!(fs::read_dir(banc.chemin("vrac")).unwrap().count(), 2);
}

#[test]
fn ce_qui_manque_se_dit_et_rien_n_est_cree() {
    let scene = pleine();
    scene.refuse(demande_de(&Id::try_from("absente".to_owned()).unwrap()), CodeErreur::Introuvable, "Cette vidéo n'est plus là. Reviens à la liste.");
    // Un chemin forgé dans la fiche ne fait rien lire hors du dossier suivi.
    scene.banc.poser("perso/journal.txt", "à moi", 1);
    let journal = scene.banc.chemin("perso/journal.txt");
    for chemin in ["../../perso/journal.txt", journal.to_str().unwrap()] {
        let mut forge = pleine();
        forge.banc.poser("perso/journal.txt", "à moi", 1);
        forge.banc.ailleurs(&forge.id, |f| f.pieces.get_mut(&Role::Script).unwrap().chemin = chemin.into());
        forge.banc.relancer();
        forge.refuse(demande_de(&forge.id), CodeErreur::HorsLimites, "Ce fichier est hors des dossiers que tu as choisis. Régie n'y touche pas.");
    }
    let mes_videos = scene.banc.chemin("Regie/Mes vidéos");
    fs::rename(&mes_videos, scene.banc.chemin("debranche")).unwrap();
    assert_eq!(code(scene.banc.agir(demande_de(&scene.id))), CodeErreur::SourceAbsente);
    assert!(!mes_videos.exists());
}

#[test]
fn coupee_elle_ne_laisse_ni_dossier_ni_fichier() {
    let preparer = || {
        let scene = pleine();
        let demande = demande_de(&scene.id);
        (scene.banc, demande)
    };
    let montages = |banc: &Banc| fs::read_dir(banc.chemin("Regie/Données de Régie/montages")).unwrap().count();
    let pas = couper(preparer, |banc| (banc.videos().len(), montages(banc)), |banc, faite| {
        let mut dossiers: Vec<_> = fs::read_dir(banc.chemin("Regie/Mes vidéos")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        dossiers.sort();
        assert_eq!(dossiers, if faite { vec!["La serre", "Les semis", "Les semis (copie)"] } else { vec!["La serre", "Les semis"] });
        if faite {
            assert_eq!(dans(banc, "Les semis (copie)/médias/pluie.mp4"), "pluie");
        }
    });
    assert!(pas >= 15, "trop peu de pas coupés : {pas}");
}
