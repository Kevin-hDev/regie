//! Le trousseau du Mac, par le programme `security` d'Apple. Un mot de passe rangé ne se voit ni dans un fichier, ni parmi les programmes lancés.
use regie_commandes::{Coffre, PanneCoffre, Regie, Secret};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const PROGRAMME: &str = "/usr/bin/security";
const SERVICES: &str = "io.github.kevin-hdev.regie";
/// errSecItemNotFound, tel que `security` le rend.
const ABSENT: i32 = 44;

#[derive(Default)]
struct Trousseau {
    /// Seulement pour les essais : aucun ne touche le vrai trousseau.
    fichier: Option<PathBuf>,
}

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_coffre(Box::new(Trousseau::default()))
}

fn panne(quoi: &str) -> PanneCoffre {
    eprintln!("le trousseau a refusé de {quoi}");
    PanneCoffre
}

impl Trousseau {
    fn demander(&self, verbe: &str, lequel: Secret, options: &[&str], quoi: &str) -> Result<Output, PanneCoffre> {
        let mut commande = Command::new(PROGRAMME);
        let nom = lequel.nom();
        commande.arg(verbe).args(["-a", &nom, "-s", &format!("{SERVICES}.{nom}")]).args(options).args(&self.fichier);
        commande.stdin(Stdio::null()).output().map_err(|_| panne(quoi))
    }
}

impl Coffre for Trousseau {
    fn garder(&self, lequel: Secret, secret: &str) -> Result<(), PanneCoffre> {
        let quoi = "garder un mot de passe";
        // En chiffres : `security` rendrait autrement un accent sous une forme qu'on ne distingue pas d'un vrai mot de passe.
        let chiffres: String = secret.bytes().map(|o| format!("{o:02x}")).collect();
        let ou = self.fichier.as_ref().map(|f| format!(" \"{}\"", f.display())).unwrap_or_default();
        let (nom, service) = (lequel.nom(), lequel.service());
        let mut enfant = Command::new(PROGRAMME).arg("-i").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|_| panne(quoi))?;
        let ecrit = enfant.stdin.take().is_some_and(|mut entree| writeln!(entree, "add-generic-password -U -a {nom} -s {SERVICES}.{nom} -l \"Régie : {service}\" -w {chiffres}{ou}").is_ok());
        let fini = enfant.wait().is_ok();
        // `security -i` ne dit pas toujours qu'une ligne a échoué : on relit.
        if ecrit && fini && self.lire(lequel)?.as_deref() == Some(secret) {
            Ok(())
        } else {
            Err(panne(quoi))
        }
    }

    fn lire(&self, lequel: Secret) -> Result<Option<String>, PanneCoffre> {
        let quoi = "rendre un mot de passe";
        let rendu = self.demander("find-generic-password", lequel, &["-w"], quoi)?;
        match rendu.status.code() {
            Some(0) => {
                let chiffres = rendu.stdout.trim_ascii();
                let octets: Option<Vec<u8>> = chiffres.chunks(2).map(|deux| u8::from_str_radix(std::str::from_utf8(deux).ok()?, 16).ok()).collect();
                octets.and_then(|o| String::from_utf8(o).ok()).map(Some).ok_or_else(|| panne(quoi))
            }
            Some(ABSENT) => Ok(None),
            _ => Err(panne(quoi)),
        }
    }

    fn oublier(&self, lequel: Secret) -> Result<(), PanneCoffre> {
        let quoi = "oublier un mot de passe";
        match self.demander("delete-generic-password", lequel, &[], quoi)?.status.code() {
            Some(0 | ABSENT) => Ok(()),
            _ => Err(panne(quoi)),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    const LEQUEL: Secret = Secret::Metricool(7);

    /// Fabrique un trousseau à part, et l'efface.
    #[test]
    #[ignore = "lance le vrai programme du trousseau"]
    fn le_vrai_programme_garde_rend_et_oublie() {
        let Ok(dossier) = tempfile::tempdir() else { unreachable!() };
        let fichier = dossier.path().join("essai.keychain-db");
        let security = |mots: &[&str]| Command::new(PROGRAMME).args(mots).arg(&fichier).output().is_ok_and(|r| r.status.success());
        assert!(security(&["create-keychain", "-p", "essai"]));
        let coffre = Trousseau { fichier: Some(fichier.clone()) };
        assert!(matches!(coffre.lire(LEQUEL), Ok(None)));
        for secret in ["simple", r#"é "de" \ $(id) ' ; #"#, &"😀".repeat(300)] {
            assert!(coffre.garder(LEQUEL, secret).is_ok(), "{secret}");
            assert_eq!(coffre.lire(LEQUEL).ok().flatten().as_deref(), Some(secret));
        }
        assert!(coffre.oublier(LEQUEL).is_ok() && coffre.oublier(LEQUEL).is_ok());
        assert!(matches!(coffre.lire(LEQUEL), Ok(None)));
        assert!(security(&["delete-keychain"]));
        assert!(coffre.garder(LEQUEL, "sans trousseau").is_err());
    }
}
