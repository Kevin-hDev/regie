//! Ce que l'utilisateur copie pour brancher son IA : deux lignes pour Claude Code, un réglage pour les autres.
use regie_langues::dit;
use super::claude::PLUGIN;
use regie_formats::Branchement;
use serde_json::{json, Value};
use std::path::Path;

fn deplacee() -> &'static str {
    dit!("Range d'abord Régie dans le dossier Applications, puis relance-la.")
}
fn illisible() -> &'static str {
    dit!("Le dossier où est Régie a un nom que les IA ne savent pas lire. Range-la ailleurs, puis relance-la.")
}

/// Ce que PowerShell et l'invite de commandes remplacent même entre guillemets ; PowerShell prend aussi les guillemets courbes pour des droits.
const INTERPRETES: [char; 6] = ['$', '`', '%', '“', '”', '„'];

/// Avec le réglage lui-même, que le plugin reprend. Sinon, la phrase qui dit pourquoi aucune IA ne pourrait se brancher.
/// `plugin` : le dossier où Claude Code le lira.
pub(super) fn pour(programme: &Path, porte: &Path, plugin: &Path) -> Result<(Branchement, Value), String> {
    // Un Mac lance une appli tout juste téléchargée depuis un dossier au hasard, qui n'existe plus au lancement suivant.
    if programme.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err(deplacee().into());
    }
    // Un saut de ligne dans un chemin copié ferait une commande de plus dans un terminal.
    let absolu = |chemin: &Path| std::path::absolute(chemin).ok()?.into_os_string().into_string().ok().filter(|c| !c.contains(char::is_control) && !(cfg!(windows) && c.contains(INTERPRETES)));
    let ((programme, porte), plugin) = absolu(programme).zip(absolu(porte)).zip(absolu(plugin)).ok_or(illisible())?;
    let reglage = json!({ "mcpServers": { "regie": { "command": programme, "args": ["--ia", porte] } } });
    // Deux lignes plutôt que `&&`, que le PowerShell de Windows ne connaît pas.
    let commande = format!("claude plugin marketplace add {}\nclaude plugin install {PLUGIN} --scope user", un_mot(&plugin));
    Ok((Branchement { commande, reglage: format!("{reglage:#}") }, reglage))
}

/// Un seul mot pour le terminal, quoi que contienne le chemin. Sous Windows, aucun nom de fichier ne porte de guillemet.
fn un_mot(chemin: &str) -> String {
    if cfg!(windows) { format!("\"{chemin}\"") } else { format!("'{}'", chemin.replace('\'', r"'\''")) }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn un_vrai_shell_relit_la_commande_mot_pour_mot() {
        let dossier = tempfile::tempdir().unwrap();
        let (programme, porte) = (dossier.path().join("L'appli de « test » $HOME `id`/Régie"), dossier.path().join("Mes données \\ \"à moi\"/porte.json"));
        let plugin = dossier.path().join("L'atelier de « test » $HOME `id`");
        let (branchement, valeur) = pour(&programme, &porte, &plugin).unwrap();
        let (premiere, seconde) = branchement.commande.split_once('\n').unwrap();
        assert_eq!(seconde, "claude plugin install regie@regie --scope user");
        let mots = premiere.strip_prefix("claude ").unwrap();
        let relue = std::process::Command::new("/bin/sh").args(["-c", &format!("printf '%s\\n' {mots}")]).output().unwrap();
        let attendus = ["plugin", "marketplace", "add", plugin.to_str().unwrap()];
        assert_eq!(String::from_utf8(relue.stdout).unwrap().lines().collect::<Vec<_>>(), attendus);
        let reglage: serde_json::Value = serde_json::from_str(&branchement.reglage).unwrap();
        assert_eq!(reglage, json!({ "mcpServers": { "regie": { "command": programme, "args": ["--ia", porte] } } }));
        assert_eq!(valeur, reglage);
    }

    #[cfg(windows)]
    #[test]
    fn un_chemin_que_le_terminal_transformerait_ne_se_copie_pas() {
        let porte = Path::new(r"C:\donnees\porte.json");
        let plugin = Path::new(r"C:\donnees\claude-code");
        assert!(pour(Path::new(r"C:\Program Files\Régie\regie.exe"), porte, plugin).is_ok());
        for dossier in ["$(calc)", "`a", "%TEMP%", "a” calc “"] {
            assert_eq!(pour(&Path::new(r"C:\").join(dossier).join("regie.exe"), porte, plugin), Err(illisible().into()), "{dossier}");
        }
    }

    #[test]
    fn une_appli_qui_ne_restera_pas_la_ou_un_nom_illisible_ne_proposent_rien() {
        let (porte, plugin) = (Path::new("/donnees/porte.json"), Path::new("/donnees/claude-code"));
        assert_eq!(pour(Path::new("/private/var/folders/x/AppTranslocation/ABC/d/Régie.app/Contents/MacOS/regie"), porte, plugin), Err(deplacee().into()));
        assert_eq!(pour(Path::new("/Applications/Régie\n.app/regie"), porte, plugin), Err(illisible().into()));
    }
}
