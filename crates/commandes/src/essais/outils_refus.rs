//! Ce que la boîte à outils refuse, avant d'avoir rien lancé.
use super::outils::*;
use super::plateau::programmes;
use super::*;
use regie_formats::CodeErreur;

fn examiner(banc: &Banc, fichier: Value) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "examiner_fichier", "fichier": fichier }))
}

/// Ligne 11.
#[test]
fn rien_ne_sort_de_ce_qui_est_permis() {
    let banc = banc(programmes());
    let film = media_source(&banc, "film.mp4", BRUIT);
    fs::create_dir(banc.chemin("dehors")).unwrap();
    fs::write(banc.chemin("dehors/secret.mp4"), "x").unwrap();
    let jamais = json!({ "type": "lieu", "lieu": banc.chemin("dehors/secret.mp4") });
    assert_eq!(code(examiner(&banc, jamais.clone())), CodeErreur::HorsLimites);
    assert_eq!(banc.transformer(json!([film, jamais]), alleger("fort")).unwrap_err().code, CodeErreur::HorsLimites);
    let remonte = json!({ "type": "source", "source": "s", "chemin": "../dehors/secret.mp4" });
    assert!(examiner(&banc, remonte).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(banc.chemin("dehors"), banc.chemin("videos/lien")).unwrap();
        let lien = json!({ "type": "source", "source": "s", "chemin": "lien/secret.mp4" });
        assert_eq!(code(examiner(&banc, lien)), CodeErreur::HorsLimites);
    }
    assert_eq!(code(examiner(&banc, json!({ "type": "ouvrage", "travail": "inconnu" }))), CodeErreur::Introuvable);
    // Aucun travail n'est parti : un refus sur un fichier les refuse tous.
    assert!(banc.transformations().is_empty());

    fs::write(banc.chemin("videos/notes.txt"), "x").unwrap();
    let phrase = |fichier: Value, outil: Value| banc.transformer(json!([film, fichier]), outil).unwrap_err().message;
    let source = |nom: &str| json!({ "type": "source", "source": "s", "chemin": nom });
    assert_eq!(phrase(source("notes.txt"), alleger("fort")), "« notes.txt » : la boîte à outils prend des vidéos, des sons et des images.");
    let image = media_source(&banc, "image.png", "-f lavfi -i color=red:s=8x8 -frames:v 1");
    assert_eq!(phrase(image, alleger("fort")), "« image.png » : cet outil ne prend pas les images.");
    let son = media_source(&banc, "son.m4a", "-f lavfi -i sine=d=1 -c:a aac");
    assert_eq!(phrase(son, json!({ "type": "vertical", "cadrage": { "type": "flou" } })), "« son.m4a » : cet outil ne prend pas les sons.");
    assert_eq!(banc.transformer(json!([film]), convertir("jpg")).unwrap_err().message, "« film.mp4 » : cet outil ne prend pas les vidéos.");
    fs::create_dir(banc.chemin("videos/rep")).unwrap();
    assert_eq!(examiner(&banc, source("rep")).unwrap_err().message, "C'est un dossier. Dépose les fichiers qu'il contient.");
    assert!(banc.transformations().is_empty());

    assert_eq!(banc.fait(&film, convertir("mp4")).unwrap_err(), "C'est déjà un .mp4 que tout le monde sait lire.");
    assert_eq!(banc.fait(&source("son.m4a"), convertir("m4a")).unwrap_err(), "C'est déjà un .m4a.");
}

#[test]
fn sans_ffmpeg_rien_ne_part() {
    let banc = banc(Programmes::default());
    fs::write(banc.chemin("videos/film.mp4"), "x").unwrap();
    let film = json!({ "type": "source", "source": "s", "chemin": "film.mp4" });
    assert_eq!(banc.transformer(json!([film]), alleger("fort")).unwrap_err().code, CodeErreur::ProgrammeAbsent);
    assert!(banc.transformations().is_empty());
}
