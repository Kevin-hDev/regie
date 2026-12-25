//! La page de l'envoi. Noms et légendes viennent de fichiers : rien n'y entre sans être échappé.
use crate::serveur::Envoi;
use regie_medias::genre;

const MODELE: &str = include_str!("page.html");

/// Rien d'extérieur ne se charge, et seuls le style et le script de `page.html` s'appliquent, par leur empreinte.
/// Un essai les recalcule : changer l'un ou l'autre le fait échouer avec la nouvelle.
pub(crate) const REGLES: &str = "default-src 'none'; img-src 'self'; media-src 'self'; style-src 'sha256-LG4hKVsrIuMMhFMlu5gz8ZQgCd0bb7UCyocZhQ7bCDU='; script-src 'sha256-oJMZZUL5wpzNvgNgwQJj6KXEElkeJVJxAydTO5++lbI='; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub struct Legende {
    pub titre: String,
    pub texte: String,
}

pub(crate) fn ecrire(envoi: &Envoi) -> String {
    let fichiers = envoi.fichiers.iter().enumerate().map(|(rang, fichier)| {
        let apercu = match genre(&fichier.chemin).split('/').next() {
            // Sans instant demandé, un iPhone montre un cadre noir tant qu'on n'a pas lancé la vidéo.
            Some("video") => format!("<video controls playsinline preload=\"metadata\" src=\"f/{rang}#t=0.001\"></video>\n"),
            Some("image") => format!("<img src=\"f/{rang}\" alt=\"\">\n"),
            Some("audio") => format!("<audio controls preload=\"metadata\" src=\"f/{rang}\"></audio>\n"),
            _ => String::new(),
        };
        let (nom, poids) = (echapper(&fichier.nom), poids(fichier.octets));
        format!("<section>\n{apercu}<h2>{nom}</h2>\n<p class=\"poids\">{poids}</p>\n<a href=\"f/{rang}\" download aria-label=\"Télécharger {nom}\">Télécharger</a>\n</section>\n")
    });
    let legendes = envoi.legendes.iter().map(|legende| {
        let (titre, texte) = (echapper(&legende.titre), echapper(&legende.texte));
        format!("<section>\n<h2>{titre}</h2>\n<p class=\"texte\">{texte}</p>\n<button type=\"button\">Copier la légende</button>\n<p role=\"status\"></p>\n</section>\n")
    });
    let corps: String = fichiers.chain(legendes).collect();
    // L'heure en dernier : sa place est avant tout texte venu d'un fichier, où la même marque pourrait se trouver.
    MODELE.replacen("<!--corps-->", &corps, 1).replacen("<!--ferme_le-->", &echapper(&envoi.ferme_le), 1)
}

fn echapper(texte: &str) -> String {
    texte.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// « 4,2 Go », « 12 Mo », « 340 Ko », écrits comme dans les écrans de Régie.
fn poids(octets: u64) -> String {
    let (valeur, unite) = match octets {
        1_000_000_000.. => (octets as f64 / 1e9, "Go"),
        1_000_000.. => (octets as f64 / 1e6, "Mo"),
        0 => (0.0, "Ko"),
        _ => ((octets / 1000).max(1) as f64, "Ko"),
    };
    let nombre = if valeur < 10.0 { format!("{valeur:.1}") } else { format!("{valeur:.0}") };
    format!("{}\u{a0}{unite}", nombre.trim_end_matches(".0").replace('.', ","))
}

#[cfg(test)]
mod essais {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use sha2::{Digest, Sha256};

    #[test]
    fn les_regles_ne_laissent_passer_que_le_style_et_le_script_de_la_page() {
        for (balise, regle) in [("style", "style-src"), ("script", "script-src")] {
            let contenu = MODELE.split_once(&format!("<{balise}>")).unwrap().1.split_once(&format!("</{balise}>")).unwrap().0;
            let attendue = format!("{regle} 'sha256-{}'", STANDARD.encode(Sha256::digest(contenu)));
            assert!(REGLES.split("; ").any(|r| r == attendue), "il faut : {attendue}");
        }
        assert!(!MODELE.contains("://") && !MODELE.contains("style=\"") && !MODELE.contains("onclick"));
    }

    #[test]
    fn un_poids_se_lit_comme_dans_les_ecrans() {
        let lus = [0, 1, 999, 340_900, 4_249_000, 9_960_000, 12_400_000, 4_200_000_000].map(poids);
        assert_eq!(lus.map(|p| p.replace('\u{a0}', " ")), ["0 Ko", "1 Ko", "1 Ko", "340 Ko", "4,2 Mo", "10 Mo", "12 Mo", "4,2 Go"]);
    }
}
