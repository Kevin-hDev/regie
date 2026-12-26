//! Brancher Claude Code d'un clic, avec un faux qui note ce qu'on lui demande. Le vrai a été essayé à la main.
use super::*;
use crate::essais::plateau::script;
use crate::Programmes;
use regie_formats::{ClaudeCode, CodeErreur};
use std::fs;

/// Il retient s'il a pris Régie, et refuse si le fichier `refuse` existe.
const FAUX: &str = r#"
cd "$(dirname "$0")"
[ -e refuse ] && { echo "détail que l'utilisateur ne doit pas lire" >&2; exit 1; }
for mot; do echo "$mot" >> demandes; done
echo . >> demandes
case "$2" in
install) echo > pris ;;
uninstall) rm pris ;;
list) if [ -e pris ]; then echo '[{"id":"autre@ailleurs","enabled":true},{"id":"regie@regie","enabled":true}]'; else echo '[{"id":"autre@ailleurs","enabled":true}]'; fi ;;
esac
"#;

struct Scene {
    porte: Porte,
    faux: TempDir,
}

fn scene() -> Scene {
    let faux = tempfile::tempdir().unwrap();
    let claude = script(&faux.path().join("claude"), FAUX);
    let banc = Banc::avec(Programmes { claude: Some(claude), ..Default::default() });
    Scene { porte: Porte::ouverte(banc), faux }
}

impl Scene {
    fn brancher(&self, branche: bool) -> Result<Reponse, Erreur> {
        self.porte.agir(json!({ "type": "brancher_claude", "branche": branche }))
    }

    fn etat(&self) -> Result<Reponse, Erreur> {
        self.porte.agir(json!({ "type": "claude_code" }))
    }

    /// Ce qui lui a été demandé depuis la dernière fois, une demande par ligne.
    fn demandes(&self) -> Vec<String> {
        let lieu = self.faux.path().join("demandes");
        let dites = fs::read_to_string(&lieu).unwrap();
        fs::remove_file(lieu).unwrap();
        dites.split("\n.\n").filter(|d| !d.is_empty()).map(|d| d.replace('\n', " ")).collect()
    }
}

#[test]
fn un_clic_le_branche_un_autre_le_debranche() {
    let scene = scene();
    assert_eq!(scene.etat(), Ok(Reponse::ClaudeCode(ClaudeCode::ABrancher)));
    scene.demandes();
    assert_eq!(scene.brancher(true), Ok(Reponse::BrancherClaude(ClaudeCode::Branche)));
    let plugin = scene.porte.regie.lieux.donnees.join("claude-code");
    let ajouter = format!("plugin marketplace add {}", plugin.display());
    assert_eq!(scene.demandes(), [ajouter.as_str(), "plugin install regie@regie --scope user", "plugin list --json"]);
    // Un second clic, ou un autre écran resté ouvert, ne casse rien.
    assert_eq!(scene.brancher(true), Ok(Reponse::BrancherClaude(ClaudeCode::Branche)));
    scene.demandes();
    assert_eq!(scene.brancher(false), Ok(Reponse::BrancherClaude(ClaudeCode::ABrancher)));
    assert_eq!(scene.demandes(), ["plugin uninstall regie@regie --scope user", "plugin marketplace remove regie", "plugin list --json"]);
}

#[test]
fn ce_qu_il_lit_est_le_guide_de_regie_et_sa_porte() {
    let scene = scene();
    let ici = scene.porte.regie.lieux.donnees.join("claude-code");
    let lire = |nom: &str| fs::read_to_string(ici.join(nom)).unwrap();
    let json = |nom: &str| serde_json::from_str::<Value>(&lire(nom)).unwrap();
    assert_eq!(json(".claude-plugin/marketplace.json")["plugins"][0]["source"], "./regie");
    assert_eq!(json("regie/.claude-plugin/plugin.json")["version"], json!(scene.porte.regie.version_appli));
    let branchement = scene.porte.vue().branchement.unwrap();
    assert_eq!(json("regie/.mcp.json"), serde_json::from_str::<Value>(&branchement.reglage).unwrap());
    let skill = lire("regie/skills/regie/SKILL.md");
    assert!(skill.starts_with("---\nname: regie\ndescription: "));
    for sujet in ["ranger", "avancer", "finition", "sorties", "chiffres", "idees", "actions"] {
        let guide = scene.porte.lire(json!({ "type": "guide", "sujet": sujet }));
        assert_eq!(guide.as_str().unwrap(), lire(&format!("regie/skills/regie/guides/{sujet}.md")), "{sujet}");
    }
    // Il ne contient pas le jeton, qui change et ne sort pas de `porte.json`.
    assert!(!lire("regie/.mcp.json").contains(&scene.porte.adresse().jeton));
}

#[test]
fn absent_refuse_ou_porte_fermee_chacun_a_sa_phrase() {
    let sans = Porte::ouverte(Banc::pret());
    assert_eq!(sans.agir(json!({ "type": "claude_code" })), Ok(Reponse::ClaudeCode(ClaudeCode::Absent)));
    assert_eq!(sans.agir(json!({ "type": "brancher_claude", "branche": true })).unwrap_err().code, CodeErreur::ProgrammeAbsent);

    let scene = scene();
    fs::write(scene.faux.path().join("refuse"), "").unwrap();
    let refus = scene.brancher(true).unwrap_err();
    assert!(refus.message.contains("terminal") && !refus.message.contains("détail"), "{refus:?}");
    fs::remove_file(scene.faux.path().join("refuse")).unwrap();
    scene.porte.basculer(false);
    assert_eq!(scene.brancher(true).unwrap_err().code, CodeErreur::DemandeInvalide);
    // Fermée, la porte laisse quand même débrancher.
    fs::write(scene.faux.path().join("pris"), "").unwrap();
    assert_eq!(scene.brancher(false), Ok(Reponse::BrancherClaude(ClaudeCode::ABrancher)));
}

#[test]
fn une_ia_ne_se_debranche_pas_elle_meme() {
    let scene = scene();
    let lot = scene.porte.lire(json!({ "type": "agir", "quoi": "Débrancher", "actions": [{ "type": "brancher_claude", "branche": false }] }));
    assert!(lot.to_string().contains("Seul l'utilisateur débranche"), "{lot}");
}
