//! Le Gestionnaire d'identification de Windows : un mot de passe rangé, que seul ce compte d'utilisateur relit.
use regie_commandes::{Coffre, PanneCoffre, Regie, Secret};
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};

/// Suivi du nom du secret.
const DEBUT: &str = "io.github.kevin-hdev.regie.";

struct Trousseau {
    debut: String,
}

impl Trousseau {
    fn nom(&self, lequel: Secret) -> HSTRING {
        format!("{}{}", self.debut, lequel.nom()).into()
    }
}

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_coffre(Box::new(Trousseau { debut: DEBUT.into() }))
}

fn panne(quoi: &str, cause: &windows::core::Error) -> PanneCoffre {
    eprintln!("le trousseau a refusé de {quoi} : {:?}", cause.code());
    PanneCoffre
}

fn absent(cause: &windows::core::Error) -> bool {
    cause.code() == ERROR_NOT_FOUND.to_hresult()
}

impl Coffre for Trousseau {
    fn garder(&self, lequel: Secret, secret: &str) -> Result<(), PanneCoffre> {
        let nom = self.nom(lequel);
        let mut octets = secret.as_bytes().to_vec();
        let carte = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(nom.as_ptr().cast_mut()),
            CredentialBlobSize: u32::try_from(octets.len()).map_err(|_| PanneCoffre)?,
            CredentialBlob: octets.as_mut_ptr(),
            // Sur ce compte et cet ordinateur : il ne suit pas l'utilisateur ailleurs.
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY : Windows recopie la carte ; `nom` et `octets` vivent jusqu'au retour, et il n'écrit dans aucun des deux.
        unsafe { CredWriteW(&carte, 0) }.map_err(|cause| panne("garder un mot de passe", &cause))
    }

    fn lire(&self, lequel: Secret) -> Result<Option<String>, PanneCoffre> {
        let nom = self.nom(lequel);
        let mut carte: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY : `carte` reçoit une adresse que Windows alloue, rendue plus bas par CredFree.
        match unsafe { CredReadW(&nom, CRED_TYPE_GENERIC, None, &mut carte) } {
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

    fn oublier(&self, lequel: Secret) -> Result<(), PanneCoffre> {
        let nom = self.nom(lequel);
        // SAFETY : `nom` vit jusqu'au retour.
        match unsafe { CredDeleteW(&nom, CRED_TYPE_GENERIC, None) } {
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
        let coffre = Trousseau { debut: format!("{DEBUT}essai-{}.", std::process::id()) };
        assert!(matches!(coffre.lire(Secret::Fewchat), Ok(None)));
        for secret in ["simple", r#"é "de" \ $(id)"#, &"😀".repeat(200)] {
            assert!(coffre.garder(Secret::Fewchat, secret).is_ok());
            assert_eq!(coffre.lire(Secret::Fewchat).ok().flatten().as_deref(), Some(secret));
        }
        assert!(coffre.oublier(Secret::Fewchat).is_ok() && coffre.oublier(Secret::Fewchat).is_ok());
        assert!(matches!(coffre.lire(Secret::Fewchat), Ok(None)));
    }
}
