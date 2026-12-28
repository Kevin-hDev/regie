//! L'ouverture avec Windows : une ligne du registre, lue au début de chaque session. L'installateur l'efface en désinstallant Régie.
use crate::AU_DEMARRAGE;
use std::io;
use std::path::Path;
use windows::core::HSTRING;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};

const CLE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
/// `productName` de `tauri.conf.json` : l'installateur cherche ce nom-là.
const VALEUR: &str = "Régie";

pub(crate) struct AuDemarrage {
    cle: HSTRING,
    valeur: HSTRING,
}

/// Vrai : la ligne était là.
fn rendu(code: WIN32_ERROR) -> io::Result<bool> {
    match code {
        ERROR_SUCCESS => Ok(true),
        ERROR_FILE_NOT_FOUND => Ok(false),
        autre => Err(io::Error::from_raw_os_error(autre.0.cast_signed())),
    }
}

impl AuDemarrage {
    pub(crate) fn new(_personnel: &Path, _identifiant: &str) -> Self {
        Self { cle: CLE.into(), valeur: VALEUR.into() }
    }

    pub(crate) fn pose(&self) -> io::Result<bool> {
        // SAFETY : sans tampon, Windows ne fait que dire si la ligne existe ; les deux noms vivent jusqu'au retour.
        rendu(unsafe { RegGetValueW(HKEY_CURRENT_USER, &self.cle, &self.valeur, RRF_RT_REG_SZ, None, None, None) })
    }

    pub(crate) fn poser(&self, programme: &Path) -> io::Result<()> {
        let mut ligne: Vec<u16> = commande(programme.to_str().ok_or(io::ErrorKind::InvalidInput)?).encode_utf16().collect();
        ligne.push(0);
        let octets = u32::try_from(size_of_val(ligne.as_slice())).map_err(|_| io::ErrorKind::InvalidInput)?;
        // SAFETY : `ligne` fait les `octets` annoncés, zéro final compris, et vit jusqu'au retour ; Windows la recopie.
        let code = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &self.cle, &self.valeur, REG_SZ.0, Some(ligne.as_ptr().cast()), octets) };
        rendu(code).and_then(|faite| if faite { Ok(()) } else { Err(io::ErrorKind::NotFound.into()) })
    }

    pub(crate) fn retirer(&self) -> io::Result<()> {
        // SAFETY : les deux noms vivent jusqu'au retour.
        rendu(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &self.cle, &self.valeur) }).map(|_| ())
    }
}

/// Un chemin de Windows ne contient jamais de guillemet : ceux-ci suffisent à tenir ses espaces.
fn commande(programme: &str) -> String {
    format!("\"{programme}\" {AU_DEMARRAGE}")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod essais {
    use super::*;

    /// Dans une clé à part : jamais celle qui ouvre vraiment des programmes.
    #[test]
    fn la_ligne_se_pose_se_relit_et_se_retire() {
        let demarrage = AuDemarrage { cle: format!("Software\\Essai Régie {}", std::process::id()).into(), valeur: VALEUR.into() };
        assert!(!demarrage.pose().unwrap());
        demarrage.poser(Path::new("C:\\Mes applis & été\\regie.exe")).unwrap();
        assert!(demarrage.pose().unwrap());
        demarrage.retirer().unwrap();
        demarrage.retirer().unwrap();
        assert!(!demarrage.pose().unwrap());
        // SAFETY : la clé vide que cet essai vient de créer.
        let _ = unsafe { windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &demarrage.cle) };
    }

    #[test]
    fn la_commande_tient_un_chemin_avec_des_espaces() {
        assert_eq!(commande("C:\\Mes applis & été\\regie.exe"), "\"C:\\Mes applis & été\\regie.exe\" --au-demarrage");
        assert!(include_str!("../tauri.conf.json").contains(&format!("\"productName\": \"{VALEUR}\"")));
    }
}
