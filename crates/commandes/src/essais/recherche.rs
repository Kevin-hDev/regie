//! La recherche, à travers de vraies fiches et de vrais textes.
use super::*;
use super::bibliotheque::changer;
use regie_formats::{Rayon, Trouvaille};

fn chercher(banc: &Banc, texte: &str) -> Vec<Trouvaille> {
    let Reponse::Rechercher(t) = banc.ok(json!({ "type": "rechercher", "texte": texte })) else { unreachable!() };
    t
}

fn resumer(trouvaille: &Trouvaille) -> (&str, Option<&str>, &str) {
    match trouvaille {
        Trouvaille::Video { titre, fichier, extrait, .. } => (titre, fichier.as_deref(), extrait),
        Trouvaille::Element { titre, rayon, extrait, .. } => (titre, Some(if *rayon == Rayon::Image { "une image" } else { "un son" }), extrait),
        Trouvaille::Parole { titre, extrait, .. } => (titre, Some("une phrase dite"), extrait), Trouvaille::Idee { phrase, extrait, .. } => (phrase, Some("une idée"), extrait),
    }
}

#[test]
fn les_titres_d_abord_puis_les_scripts_et_les_legendes_designes() {
    let banc = Banc::sans_source();
    banc.poser("clips/L'été au lac/film.mp4", "a", 1);
    banc.poser("clips/L'été au lac/notes.txt", "un été de plus, qui n'est ni un script ni une légende", 1);
    banc.poser("clips/L'été au lac/script.txt", "On part à la mer.", 1);
    banc.poser("clips/Hiver/film.mp4", "b", 1);
    banc.poser("clips/Hiver/legende.txt", "Vivement l'E\u{301}TE\u{301} prochain", 1);
    banc.poser("clips/Gros/film.mp4", "c", 1);
    banc.poser("clips/Gros/script.txt", format!("été {}", "x".repeat(2 * 1024 * 1024)), 1);
    banc.ajouter("clips", "dossier");
    let trouvees = chercher(&banc, " ETE ");
    let resume: Vec<_> = trouvees.iter().map(resumer).collect();
    assert_eq!(resume, [("L'été au lac", None, "L'été au lac"), ("Hiver", Some("Hiver/legende.txt"), "Vivement l'E\u{301}TE\u{301} prochain")]);
    assert!(chercher(&banc, "   ").is_empty() && chercher(&banc, "absent").is_empty());
    // Le dossier débranché, les titres répondent encore.
    fs::rename(banc.chemin("clips"), banc.chemin("ailleurs")).unwrap();
    assert_eq!(chercher(&banc, "été").len(), 1);
}

#[test]
fn cent_resultats_au_plus() {
    let banc = Banc::pret();
    banc.poser_fiches(150);
    assert_eq!(chercher(&banc, "vidéo").len(), 100);
    // La borne vaut pour l'ensemble, et les vidéos passent d'abord.
    changer(&banc, "son", |e| e.titre = "Vidéo 0, le thème".into()).unwrap();
    let trouvees = chercher(&banc, "vidéo");
    assert!(trouvees.len() == 100 && trouvees.iter().all(|t| matches!(t, Trouvaille::Video { .. })));
    assert_eq!(chercher(&banc, "vidéo 0").iter().map(resumer).collect::<Vec<_>>(), [("Vidéo 0", None, "Vidéo 0"), ("Vidéo 0, le thème", Some("un son"), "Vidéo 0, le thème")]);
}

#[test]
fn un_element_se_trouve_par_son_titre_son_auteur_et_ses_etiquettes() {
    let banc = Banc::pret();
    changer(&banc, "a", |e| (e.titre, e.auteur) = ("Marée haute".into(), "Zoé Été".into())).unwrap();
    changer(&banc, "b", |e| (e.titre, e.rayon, e.etiquettes) = ("Dune".into(), Rayon::Image, ["mer".into(), "ÉTÉ indien".into()].into())).unwrap();
    changer(&banc, "c", |e| (e.titre, e.auteur, e.lien, e.credit) = ("D'été".into(), "Zoé Été".into(), "https://exemple.test/dune".into(), "Marée".into())).unwrap();
    let resume = |texte: &str| chercher(&banc, texte).iter().map(resumer).map(|(titre, quoi, extrait)| format!("{titre} / {} / {extrait}", quoi.unwrap_or_default())).collect::<Vec<_>>();
    assert_eq!(resume("ete"), ["D'été / un son / D'été", "Dune / une image / ÉTÉ indien", "Marée haute / un son / Zoé Été"]);
    // Ni le lien ni le crédit ne se cherchent.
    assert_eq!((resume("dune").len(), resume("maree").len(), resume("absent").len()), (1, 1, 0));
}
