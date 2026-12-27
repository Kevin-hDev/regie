use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

/// La variante de `LangueAppli`, et le nom de son fichier.
const LANGUES: [(&str, &str); 5] = [("En", "en"), ("Es", "es"), ("It", "it"), ("Ru", "ru"), ("ZhHant", "zh-Hant")];

type Catalogue = (&'static str, String, HashMap<String, String>);
static LUS: OnceLock<Result<Vec<Catalogue>, String>> = OnceLock::new();

/// Lus une fois par paquet compilé.
pub(crate) fn catalogues() -> Result<&'static Vec<Catalogue>, String> {
    LUS.get_or_init(|| {
        let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../langues");
        LANGUES.iter().map(|&(variante, nom)| {
            let chemin = dossier.join(format!("{nom}.json"));
            let texte = std::fs::read_to_string(&chemin).map_err(|panne| format!("{} : {panne}", chemin.display()))?;
            let phrases = serde_json::from_str(&texte).map_err(|panne| format!("{} : {panne}", chemin.display()))?;
            Ok((variante, chemin.display().to_string(), phrases))
        }).collect()
    }).as_ref().map_err(Clone::clone)
}

/// Ce que vaut une chaîne telle qu'elle est écrite dans le code.
pub(crate) fn litteral(ecrit: &str) -> Result<String, String> {
    let dedans = ecrit.strip_prefix('"').and_then(|s| s.strip_suffix('"')).ok_or("dit! attend une phrase entre guillemets simples de Rust")?;
    let (mut valeur, mut signes) = (String::new(), dedans.chars().peekable());
    while let Some(signe) = signes.next() {
        if signe != '\\' {
            valeur.push(signe);
            continue;
        }
        match signes.next() {
            Some('n') => valeur.push('\n'),
            Some(c @ ('"' | '\\')) => valeur.push(c),
            Some('u') => {
                let code: String = signes.by_ref().skip(1).take_while(|c| *c != '}').collect();
                valeur.push(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32).ok_or_else(|| format!("caractère inconnu : {code}"))?);
            }
            // La phrase continue à la ligne suivante, sans le retrait.
            Some('\n') => while signes.next_if(|c| c.is_whitespace()).is_some() {},
            autre => return Err(format!("échappement non prévu : {autre:?}")),
        }
    }
    Ok(valeur)
}
