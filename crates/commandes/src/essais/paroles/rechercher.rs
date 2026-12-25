//! Une phrase dite se retrouve, avec l'instant où elle commence.
use super::*;
use regie_formats::Trouvaille;

fn chercher(scene: &Scene, texte: &str) -> Vec<(String, String, Option<f64>)> {
    let Reponse::Rechercher(trouvees) = scene.banc.ok(json!({ "type": "rechercher", "texte": texte })) else { unreachable!() };
    trouvees.into_iter().map(|t| match t {
        Trouvaille::Video { titre, extrait, .. } | Trouvaille::Element { titre, extrait, .. } => (titre, extrait, None),
        Trouvaille::Parole { titre, extrait, instant_s, .. } => (titre, extrait, Some(instant_s)),
        Trouvaille::Idee { phrase, extrait, .. } => (phrase, extrait, None),
    }).collect()
}

#[test]
fn une_phrase_dite_se_trouve_sans_accents_apres_les_textes_et_avant_la_bibliotheque() {
    let scene = Scene::prete().ecoutee();
    scene.banc.poser("clips/film/script.txt", "Des RADIS partout", 1);
    scene.banc.relire();
    crate::essais::bibliotheque::changer(&scene.banc, "son", |e| e.titre = "Le blues des radis".into()).unwrap();
    let voulu = [("film", "Des RADIS partout", None), ("film", "On plante des radis.", Some(1.0)), ("Le blues des radis", "Le blues des radis", None)];
    assert_eq!(chercher(&scene, "radis"), voulu.map(|(t, e, i)| (t.to_owned(), e.to_owned(), i)));
    assert_eq!(chercher(&scene, "A TOUS"), [("film".to_owned(), "Bonjour à tous.".to_owned(), Some(0.1))]);
    // Corrigée, c'est le nouveau texte qui se cherche.
    scene.corriger(0, "Bonsoir à tous.").unwrap();
    assert!(chercher(&scene, "bonjour").is_empty() && chercher(&scene, "bonsoir").len() == 1);
}

#[test]
fn cinq_par_video_au_plus_et_un_fichier_illisible_ne_gene_pas() {
    let scene = Scene::prete();
    let jetons: Vec<[(&[u8], i64, i64); 1]> = (0..9).map(|i| [(&b" encore un mot"[..], i * 100, i * 100 + 90)]).collect();
    scene.entendra(resultat("fr", &jetons.iter().map(|j| (j[0].1, j[0].2, &j[..])).collect::<Vec<_>>()));
    scene.reecouter();
    let instants: Vec<_> = chercher(&scene, "encore").into_iter().map(|(_, _, i)| i.unwrap()).collect();
    assert_eq!(instants, [0.0, 0.1, 0.2, 0.3, 0.4]);
    fs::write(scene.fichier(), "{ abîmé").unwrap();
    assert!(chercher(&scene, "encore").is_empty());
    assert_eq!(chercher(&scene, "film").len(), 1);
}
