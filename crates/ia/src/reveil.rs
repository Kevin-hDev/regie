//! Régie fermée se rouvre d'elle-même, sans fenêtre, quand une IA la demande : personne n'est forcément devant l'écran.
use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Ce que Régie reçoit quand c'est une IA qui la lance.
pub const SANS_FENETRE: &str = "--sans-fenetre";

const PATIENCE: Duration = Duration::from_secs(20);
/// Partie aussitôt : une autre Régie finissait de s'ouvrir ou de se fermer, ou l'utilisateur a fermé la porte.
const SURSIS: Duration = Duration::from_secs(2);
const REGARD: Duration = Duration::from_millis(100);
/// Le second sert quand la première finissait de se fermer.
const LANCEMENTS: usize = 2;

/// Jusqu'à ce que `voir` trouve la porte.
pub(crate) fn reveiller<T>(programme: &Path, mut voir: impl FnMut() -> Option<T>) -> Option<T> {
    let fin = Instant::now() + PATIENCE;
    for _ in 0..LANCEMENTS {
        let mut lancee = lancer(programme).ok()?;
        let (mut limite, mut partie) = (fin, false);
        while Instant::now() < limite {
            if let Some(vue) = voir() {
                // Quelqu'un doit apprendre sa fin, sinon le système en garde la trace.
                thread::spawn(move || lancee.wait());
                return Some(vue);
            }
            if !partie && !matches!(lancee.try_wait(), Ok(None)) {
                (limite, partie) = (fin.min(Instant::now() + SURSIS), true);
            }
            thread::sleep(REGARD);
        }
        if !partie {
            thread::spawn(move || lancee.wait());
            return None;
        }
    }
    None
}

fn lancer(programme: &Path) -> io::Result<Child> {
    commande(programme).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
}

/// Par le système : lancée par nous, macOS lui demanderait ses autorisations au nom de l'IA.
/// `-n` : sans lui, une Régie déjà ouverte montrerait sa fenêtre. `-W` : cette commande finit quand Régie finit.
#[cfg(target_os = "macos")]
fn commande(programme: &Path) -> Command {
    let Some(paquet) = programme.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")) else { return detachee(programme) };
    let mut commande = Command::new("/usr/bin/open");
    commande.args(["-n", "-g", "-j", "-W"]).arg(paquet).args(["--args", SANS_FENETRE]);
    commande
}

#[cfg(not(target_os = "macos"))]
fn commande(programme: &Path) -> Command {
    detachee(programme)
}

/// Arrêter l'IA n'arrête pas Régie.
fn detachee(programme: &Path) -> Command {
    let mut commande = Command::new(programme);
    commande.arg(SANS_FENETRE);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut commande, 0);
    #[cfg(windows)]
    {
        const DETACHED_PROCESS: u32 = 0x8;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        std::os::windows::process::CommandExt::creation_flags(&mut commande, DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    commande
}
