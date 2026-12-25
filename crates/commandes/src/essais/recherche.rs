//! La recherche, à travers de vraies fiches et de vrais textes.
use super::*;
use regie_formats::Trouvaille;

fn chercher(banc: &Banc, texte: &str) -> Vec<Trouvaille> {
    let Reponse::Rechercher(t) = banc.ok(json!({ "type": "rechercher", "texte": texte })) else { unreachable!() };
    t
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
    let resume: Vec<_> = trouvees.iter().map(|t| (t.titre.as_str(), t.fichier.as_deref())).collect();
    assert_eq!(resume, [("L'été au lac", None), ("Hiver", Some("Hiver/legende.txt"))]);
    assert_eq!(trouvees[1].extrait, "Vivement l'E\u{301}TE\u{301} prochain");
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
}
