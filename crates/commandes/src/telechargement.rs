//! Un fichier pris sur Internet par `curl`, repris là où il s'était arrêté.
use crate::programmes::{executer_en_guettant, Echec};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// `--disable` ne vaut qu'en premier : le `.curlrc` de l'utilisateur pourrait changer tout le reste. Jamais autre chose que
/// `https`, même après un renvoi. Moins de 1 000 octets par seconde pendant une minute : la connexion est perdue.
const REGLES: [&str; 17] = ["--disable", "--proto", "=https", "--proto-redir", "=https", "--location", "--continue-at", "-", "--fail", "--silent", "--show-error", "--connect-timeout", "30", "--speed-limit", "1000", "--speed-time", "60"];
/// Une très mauvaise connexion y arrive ; arrêté là, il se reprend.
const DUREE_MAX: Duration = Duration::from_secs(24 * 3600);

/// Zéro : absent.
pub(crate) fn octets(fichier: &Path) -> u64 {
    fichier.metadata().ok().filter(|m| m.is_file()).map_or(0, |m| m.len())
}

/// `vers` n'aura jamais beaucoup plus de `max` octets. `plus` : d'autres options de `curl`. `guet` reçoit ce qui est déjà là.
pub(crate) fn recevoir(mut curl: Command, plus: &[&str], adresse: &str, vers: &Path, max: u64, arret: &AtomicBool, guet: &mut dyn FnMut(u64)) -> Result<(), Echec> {
    // Le nom seul, depuis son dossier : sous Windows, un accent dans le nom du compte se perdrait en route.
    curl.current_dir(vers.parent().ok_or(Echec::Refuse)?).args(REGLES).args(["--max-filesize", &max.to_string(), "--output"]).arg(vers.file_name().ok_or(Echec::Refuse)?);
    curl.args(plus).args(["--url", adresse]);
    executer_en_guettant(curl, DUREE_MAX, arret, &mut |_| {
        let la = octets(vers);
        guet(la);
        if la > max { Err(Echec::Refuse) } else { Ok(()) }
    })
}
