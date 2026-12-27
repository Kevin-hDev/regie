//! Ce qui change d'une langue à l'autre dans un nombre ou une date écrite en chiffres.
use crate::{courante, LangueAppli};

pub fn virgule() -> &'static str {
    match courante() {
        LangueAppli::En | LangueAppli::ZhHant => ".",
        LangueAppli::Fr | LangueAppli::Es | LangueAppli::It | LangueAppli::Ru => ",",
    }
}

pub fn en_chiffres(annee: &str, mois: &str, jour: &str) -> String {
    match courante() {
        LangueAppli::Fr | LangueAppli::Es | LangueAppli::It => format!("{jour}/{mois}/{annee}"),
        LangueAppli::Ru => format!("{jour}.{mois}.{annee}"),
        LangueAppli::ZhHant => format!("{annee}/{mois}/{jour}"),
        // « 03/04 » est en mars à New York et en avril à Londres.
        LangueAppli::En => format!("{annee}-{mois}-{jour}"),
    }
}
