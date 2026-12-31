//! « Retrouver le fichier » : ce qui peut en remplacer un autre dans un montage. Avec le vrai FFmpeg.
use super::ajouter::le_media;
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::programmes;
use regie_formats::EtatTravail;

#[test]
fn retrouver_le_fichier_garde_l_identifiant_et_refuse_un_autre_genre_ou_plus_court() {
    let atelier = Atelier::neuf(programmes());
    let film = atelier.scene.montage().medias[0].id.clone();
    let long = atelier.poser_dedans("long.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let court = atelier.poser_dedans("court.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let son = atelier.poser_dedans("air.m4a", "-f lavfi -i sine=d=4 -c:a aac");
    let avant = atelier.scene.montage();
    for (ajout, phrase) in [
        (court, "Ce fichier est plus court que ce que le montage en utilise. Choisis-en un plus long."),
        (son, "Choisis un fichier du même genre que celui qu'il remplace."),
    ] {
        let travail = atelier.demander(json!([ajout]), false, None, Some(&film)).unwrap();
        assert_eq!(atelier.scene.banc.fin(&travail.id), EtatTravail::Echec { message: phrase.into() });
        assert_eq!(atelier.scene.montage(), avant);
    }
    let vu = atelier.entrer(json!([long]), false, None, Some(&film));
    let media = le_media(&vu, "long.mp4");
    assert_eq!((&media.id, vu.montage.medias.len(), &vu.montage.plans), (&film, 1, &avant.plans));
    atelier.scene.banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(atelier.scene.montage().medias, avant.medias);
}

/// Par-dessus, une vidéo peut rester plus longtemps que son fichier : le même, ou un plus long, doit pouvoir le remplacer.
#[test]
fn retrouver_une_video_par_dessus_demande_ce_que_l_ancienne_montrait() {
    let atelier = Atelier::neuf(programmes());
    let film = atelier.scene.montage().medias[0].clone();
    let long = atelier.poser_dedans("long.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let court = atelier.poser_dedans("court.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let contenu = json!({ "sorte": "media", "media": film.id, "depart_s": 0.0, "largeur": 0.5 });
    let dessus = json!({ "id": "i", "debut_s": 0.0, "duree_s": 30.0, "x": 0.0, "y": 0.0, "rotation": 0.0, "opacite": 1.0, "arrivee": "aucune", "depart": "aucune", "contenu": contenu });
    let retires = atelier.scene.montage().plans.into_iter().map(|p| json!({ "quoi": "retirer_plan", "id": p.id }));
    atelier.scene.changer("ajouter", retires.chain([json!({ "quoi": "poser_dessus", "dessus": dessus, "rang": null })]).collect()).unwrap();
    let travail = atelier.demander(json!([court]), false, None, Some(&film.id)).unwrap();
    assert!(film.mesures.duree_s > 1.1 && matches!(atelier.scene.banc.fin(&travail.id), EtatTravail::Echec { .. }));
    let vu = atelier.entrer(json!([long]), false, None, Some(&film.id));
    assert_eq!((&le_media(&vu, "long.mp4").id, vu.montage.dessus.len()), (&film.id, 1));
}
