//! Ce que l'utilisateur copie pour brancher son IA : une commande pour Claude Code, un réglage pour les autres.
use regie_formats::Branchement;
use serde_json::json;
use std::path::Path;

const DEPLACEE: &str = "Range d'abord Régie dans le dossier Applications, puis relance-la.";
const ILLISIBLE: &str = "Le dossier où est Régie a un nom que les IA ne savent pas lire. Range-la ailleurs, puis relance-la.";

/// Ce que PowerShell et l'invite de commandes remplacent même entre guillemets ; PowerShell prend aussi les guillemets courbes pour des droits.
const INTERPRETES: [char; 6] = ['$', '`', '%', '“', '”', '„'];

/// Sinon, la phrase qui dit pourquoi aucune IA ne pourrait se brancher.
pub(super) fn pour(programme: &Path, porte: &Path) -> Result<Branchement, String> {
    // Un Mac lance une appli tout juste téléchargée depuis un dossier au hasard, qui n'existe plus au lancement suivant.
    if programme.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err(DEPLACEE.into());
    }
    // Un saut de ligne dans un chemin copié ferait deux commandes dans un terminal.
    let absolu = |chemin: &Path| std::path::absolute(chemin).ok()?.into_os_string().into_string().ok().filter(|c| !c.contains(char::is_control) && !(cfg!(windows) && c.contains(INTERPRETES)));
    let (programme, porte) = absolu(programme).zip(absolu(porte)).ok_or(ILLISIBLE)?;
    let reglage = json!({ "mcpServers": { "regie": { "command": programme, "args": ["--ia", porte] } } });
    Ok(Branchement {
        commande: format!("claude mcp add --scope user regie -- {} --ia {}", un_mot(&programme), un_mot(&porte)),
        reglage: format!("{reglage:#}"),
    })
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
        let branchement = pour(&programme, &porte).unwrap();
        let mots = branchement.commande.strip_prefix("claude ").unwrap();
        let relue = std::process::Command::new("/bin/sh").args(["-c", &format!("printf '%s\\n' {mots}")]).output().unwrap();
        let attendus = ["mcp", "add", "--scope", "user", "regie", "--", programme.to_str().unwrap(), "--ia", porte.to_str().unwrap()];
        assert_eq!(String::from_utf8(relue.stdout).unwrap().lines().collect::<Vec<_>>(), attendus);
        let reglage: serde_json::Value = serde_json::from_str(&branchement.reglage).unwrap();
        assert_eq!(reglage, json!({ "mcpServers": { "regie": { "command": programme, "args": ["--ia", porte] } } }));
    }

    #[cfg(windows)]
    #[test]
    fn un_chemin_que_le_terminal_transformerait_ne_se_copie_pas() {
        let porte = Path::new(r"C:\donnees\porte.json");
        assert!(pour(Path::new(r"C:\Program Files\Régie\regie.exe"), porte).is_ok());
        for dossier in ["$(calc)", "`a", "%TEMP%", "a” calc “"] {
            assert_eq!(pour(&Path::new(r"C:\").join(dossier).join("regie.exe"), porte), Err(ILLISIBLE.into()), "{dossier}");
        }
    }

    #[test]
    fn une_appli_qui_ne_restera_pas_la_ou_un_nom_illisible_ne_proposent_rien() {
        let porte = Path::new("/donnees/porte.json");
        assert_eq!(pour(Path::new("/private/var/folders/x/AppTranslocation/ABC/d/Régie.app/Contents/MacOS/regie"), porte), Err(DEPLACEE.into()));
        assert_eq!(pour(Path::new("/Applications/Régie\n.app/regie"), porte), Err(ILLISIBLE.into()));
    }
}
