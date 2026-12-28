//! Un nom de fichier venu de n'importe où, rendu bon pour Mac, Windows et FFmpeg.
use crate::reconnaitre::compose;
use crate::textes::{nom_permis, SIGNES_REFUSES};

/// Un nom tient en 255 octets sur la plupart des disques ; il en reste pour « 2 », « 3 »… devant l'extension.
const NOM_OCTETS: usize = 200;
const EXTENSION_OCTETS: usize = 20;

/// Invisibles, ils font lire un nom dans l'autre sens : « exe.gpj » se montre « jpg.exe ».
pub(crate) fn retourne(signe: char) -> bool {
    matches!(signe, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Les deux derniers vont à la ligne sans être des signes de contrôle, et `tar` ne sait pas les lire sous Windows.
pub(crate) fn coupe_la_ligne(signe: char) -> bool {
    signe.is_control() || matches!(signe, '\u{2028}' | '\u{2029}')
}

pub(crate) fn raccourcir(texte: &str, octets: usize) -> &str {
    let fin = (0..=octets.min(texte.len())).rev().find(|&rang| texte.is_char_boundary(rang)).unwrap_or(0);
    &texte[..fin]
}

pub(crate) fn nettoyer(nom: &str) -> String {
    // FFmpeg lit « vue %03d.png » comme une suite d'images, et chercherait « vue 001.png ».
    let sain = |c: char| if coupe_la_ligne(c) || c == '%' || SIGNES_REFUSES.contains(&c) { '_' } else { c };
    let propre: String = compose(nom).chars().filter(|c| !retourne(*c)).map(sain).collect();
    let bords = |c: char| c == '.' || c.is_whitespace();
    let propre = propre.trim_matches(bords);
    let (souche, extension) = propre.rsplit_once('.').filter(|(_, e)| e.len() <= EXTENSION_OCTETS).unwrap_or((propre, ""));
    let souche = raccourcir(souche, NOM_OCTETS - EXTENSION_OCTETS).trim_end_matches(bords);
    let nom = match (souche, extension) {
        ("", "") => "fichier".to_owned(),
        (souche, "") => souche.to_owned(),
        (souche, extension) => format!("{souche}.{extension}"),
    };
    if nom_permis(&nom) { nom } else { format!("_{nom}") }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_nom_venu_de_n_importe_ou_devient_un_nom_permis_partout() {
        let attendus = [
            ("Facture été.pdf", "Facture été.pdf"), ("../../x", "_._x"), (".cache.png", "cache.png"), ("a/b\\c:d.mp3", "a_b_c_d.mp3"), ("NUL", "_NUL"), ("con.txt", "_con.txt"),
            ("fin. ", "fin"), ("", "fichier"), ("...", "fichier"), ("vue %03d.png", "vue _03d.png"), ("a\u{202e}gpj.exe", "agpj.exe"), ("e\u{301}te\u{301}.wav", "\u{e9}t\u{e9}.wav"), ("une\nligne", "une_ligne"), ("une\u{2028}ligne\u{2029}.mp4", "une_ligne_.mp4"),
        ];
        for (nom, attendu) in attendus {
            assert_eq!(nettoyer(nom), attendu, "{nom:?}");
        }
        let long = nettoyer(&format!("{}.jpeg", "é".repeat(300)));
        assert!(long.len() <= NOM_OCTETS && long.ends_with("é.jpeg"));
        // Nettoyer deux fois ne change plus rien.
        for (nom, _) in attendus {
            assert_eq!(nettoyer(&nettoyer(nom)), nettoyer(nom));
        }
    }
}
