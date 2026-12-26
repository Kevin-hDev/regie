//! Le Gestionnaire d'identification de Windows : un mot de passe rangé, que seul ce compte d'utilisateur relit.
use regie_commandes::{Coffre, PanneCoffre, Regie};
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};

const NOM: &str = "io.github.kevin-hdev.regie.fewchat";

struct Trousseau {
    nom: HSTRING,
}

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_coffre(Box::new(Trousseau { nom: NOM.into() }))
}

fn panne(quoi: &str, cause: &windows::core::Error) -> PanneCoffre {
    eprintln!("le trousseau a refusé de {quoi} : {:?}", cause.code());
    PanneCoffre
}

fn absent(cause: &windows::core::Error) -> bool {
    cause.code() == ERROR_NOT_FOUND.to_hresult()
}

impl Coffre for Trousseau {
    fn garder(&self, secret: &str) -> Result<(), PanneCoffre> {
        let mut octets = secret.as_bytes().to_vec();
        let carte = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(self.nom.as_ptr().cast_mut()),
            CredentialBlobSize: u32::try_from(octets.len()).map_err(|_| PanneCoffre)?,
            CredentialBlob: octets.as_mut_ptr(),
            // Sur ce compte et cet ordinateur : il ne suit pas l'utilisateur ailleurs.
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY : Windows recopie la carte ; `self.nom` et `octets` vivent jusqu'au retour, et il n'écrit dans aucun des deux.
        unsafe { CredWriteW(&carte, 0) }.map_err(|cause| panne("garder un mot de passe", &cause))
    }

    fn lire(&self) -> Result<Option<String>, PanneCoffre> {
        let mut carte: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY : `carte` reçoit une adresse que Windows alloue, rendue plus bas par CredFree.
        match unsafe { CredReadW(&self.nom, CRED_TYPE_GENERIC, None, &mut carte) } {
            Err(cause) if absent(&cause) => return Ok(None),
            Err(cause) => return Err(panne("rendre un mot de passe", &cause)),
            Ok(()) => {}
        }
        // SAFETY : la lecture a réussi, `carte` et ses octets sont valables jusqu'à CredFree ; une carte vide a une adresse nulle.
        let octets = unsafe {
            let (adresse, taille) = ((*carte).CredentialBlob, (*carte).CredentialBlobSize as usize);
            let octets = if adresse.is_null() { Vec::new() } else { std::slice::from_raw_parts(adresse, taille).to_vec() };
            CredFree(carte.cast());
            octets
        };
        String::from_utf8(octets).map(Some).map_err(|_| PanneCoffre)
    }

    fn oublier(&self) -> Result<(), PanneCoffre> {
        // SAFETY : `self.nom` vit jusqu'au retour.
        match unsafe { CredDeleteW(&self.nom, CRED_TYPE_GENERIC, None) } {
            Err(cause) if !absent(&cause) => Err(panne("oublier un mot de passe", &cause)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    #[ignore = "touche le vrai Gestionnaire d'identification"]
    fn le_vrai_trousseau_garde_rend_et_oublie() {
        let coffre = Trousseau { nom: format!("{NOM}.essai-{}", std::process::id()).into() };
        assert!(matches!(coffre.lire(), Ok(None)));
        for secret in ["simple", r#"é "de" \ $(id)"#, &"😀".repeat(200)] {
            assert!(coffre.garder(secret).is_ok());
            assert_eq!(coffre.lire().ok().flatten().as_deref(), Some(secret));
        }
        assert!(coffre.oublier().is_ok() && coffre.oublier().is_ok());
        assert!(matches!(coffre.lire(), Ok(None)));
    }
}
