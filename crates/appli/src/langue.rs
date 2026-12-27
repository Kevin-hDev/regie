//! La langue de l'ordinateur, tant que l'utilisateur n'en a pas choisi une dans Régie.
use regie_langues::LangueAppli;

pub(crate) fn de_l_ordinateur() -> LangueAppli {
    LangueAppli::du_systeme(preferees().iter().map(String::as_str))
}

#[cfg(target_os = "macos")]
fn preferees() -> Vec<String> {
    objc2_foundation::NSLocale::preferredLanguages().iter().map(|langue| langue.to_string()).collect()
}

/// Windows donne une suite de noms séparés par des zéros. Vide s'il refuse : Régie parle alors anglais.
#[cfg(windows)]
fn preferees() -> Vec<String> {
    use windows::core::PWSTR;
    use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut nombre, mut taille) = (0, 0);
    // SAFETY : sans tampon, Windows ne fait qu'écrire la taille voulue dans `taille`.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut nombre, None, &mut taille) }.is_err() {
        return Vec::new();
    }
    let mut tampon = vec![0u16; taille as usize];
    // SAFETY : le tampon fait les `taille` caractères annoncés, et vit jusqu'à la fin de l'appel.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut nombre, Some(PWSTR(tampon.as_mut_ptr())), &mut taille) }.is_err() {
        return Vec::new();
    }
    String::from_utf16_lossy(&tampon).split('\0').filter(|langue| !langue.is_empty()).map(str::to_owned).collect()
}

#[cfg(not(any(target_os = "macos", windows)))]
fn preferees() -> Vec<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|nom| std::env::var(nom).ok()).collect()
}
