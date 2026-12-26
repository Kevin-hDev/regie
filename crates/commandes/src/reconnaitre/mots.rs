//! Comparer des noms sans accents ni majuscules, et sans dépendre de la façon dont un accent est écrit.
use unicode_normalization::char::{decompose_canonical, is_combining_mark};
use unicode_normalization::{is_nfc_quick, IsNormalized, UnicodeNormalization};
use std::borrow::Cow;

/// Un même nom accentué a deux écritures selon le système ; celle-ci sert à comparer, jamais à ouvrir un fichier.
pub(crate) fn compose(texte: &str) -> Cow<'_, str> {
    if texte.is_ascii() || is_nfc_quick(texte.chars()) == IsNormalized::Yes { texte.into() } else { texte.nfc().collect::<String>().into() }
}

/// Un caractère sans accent, en minuscules : aucun, un ou deux caractères.
pub(crate) fn plier(c: char, mut recevoir: impl FnMut(char)) {
    match c {
        _ if c.is_ascii() => recevoir(c.to_ascii_lowercase()),
        'œ' | 'Œ' => "oe".chars().for_each(recevoir),
        'æ' | 'Æ' => "ae".chars().for_each(recevoir),
        _ if c.is_whitespace() => recevoir(' '),
        // Le téléphone et le traitement de texte écrivent la courbe, le clavier la droite.
        '’' | 'ʼ' => recevoir('\''),
        _ => decompose_canonical(c, |d| {
            if !is_combining_mark(d) {
                d.to_lowercase().for_each(&mut recevoir);
            }
        }),
    }
}

pub(super) fn replier(nom: &str) -> String {
    let mut plie = String::with_capacity(nom.len());
    nom.chars().for_each(|c| plier(c, |p| plie.push(p)));
    plie
}

/// Les mots d'un nom déjà replié ; les chiffres les séparent.
pub(super) fn mots(plie: &str) -> impl Iterator<Item = &str> {
    plie.split(|c: char| !c.is_alphabetic()).filter(|m| !m.is_empty())
}

/// Le rang du premier groupe dont un mot est dans le nom, en mots entiers : « finaliste » n'est pas « final », « final2 » l'est.
pub(super) fn rang(nom: &str, groupes: &[&[&str]]) -> Option<usize> {
    let plie = replier(nom);
    let mots: Vec<&str> = mots(&plie).collect();
    groupes.iter().position(|groupe| mots.iter().any(|m| groupe.contains(m)))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_mots_sont_entiers_sans_accents_ni_majuscules() {
        let mots: &[&[&str]] = &[&["finale", "vfinal"], &["legende"]];
        for (nom, attendu) in [("Film_FINALE_v3", Some(0)), ("lac-vfinal2", Some(0)), ("Légende", Some(1)), ("Le\u{301}gende", Some(1)), ("finales", None), ("demifinale", None), ("", None)] {
            assert_eq!(rang(nom, mots), attendu, "{nom}");
        }
        assert_eq!(compose("e\u{301}te\u{301}"), "été");
    }
}
