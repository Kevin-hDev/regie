//! Ce qu'une IA lit pour tenir Régie. Un seul texte par sujet : l'outil `guide` le rend, et le skill le porte tel quel.
use regie_formats::{formes_des_actions, GuideIa};

const REGIE: &str = include_str!("regie.md");
const ACTIONS: &str = "# La forme des actions\n\nChaque élément de `actions`, dans l'outil `agir`, est l'une de ces actions. Tous ses champs se donnent : `null` là où il est permis dit « rien », et un champ en trop fait refuser l'action. Les identifiants viennent des outils qui lisent. Les heures s'écrivent en heure universelle, comme 2026-02-03T17:00:00Z.\n\n";

const SUJETS: [(&str, GuideIa); 9] = [
    ("ranger", GuideIa::Ranger),
    ("avancer", GuideIa::Avancer),
    ("finition", GuideIa::Finition),
    ("montage", GuideIa::Montage),
    ("sorties", GuideIa::Sorties),
    ("chiffres", GuideIa::Chiffres),
    ("idees", GuideIa::Idees),
    ("automations", GuideIa::Automations),
    ("actions", GuideIa::Actions),
];

/// L'en-tête d'un skill ne sert qu'à celui qui le range.
fn sans_en_tete(texte: &str) -> &str {
    texte.strip_prefix("---\n").and_then(|reste| reste.split_once("\n---\n")).map_or(texte, |(_, corps)| corps.trim_start())
}

/// Les fichiers du skill : le principal, et les autres à côté.
pub(crate) fn fichiers_du_skill() -> Vec<(String, String)> {
    let principal = format!("{REGIE}\nTous ces guides sont aussi à côté de ce fichier, dans `guides/`.\n");
    let autres = SUJETS.map(|(nom, sujet)| (format!("guides/{nom}.md"), texte(Some(sujet))));
    std::iter::once(("SKILL.md".into(), principal)).chain(autres).collect()
}

/// `None` : par où commencer, et quel guide ouvrir selon le besoin.
pub(crate) fn texte(sujet: Option<GuideIa>) -> String {
    match sujet {
        None => sans_en_tete(REGIE).into(),
        Some(GuideIa::Ranger) => include_str!("ranger.md").into(),
        Some(GuideIa::Avancer) => include_str!("avancer.md").into(),
        Some(GuideIa::Finition) => include_str!("finition.md").into(),
        Some(GuideIa::Montage) => include_str!("montage.md").into(),
        Some(GuideIa::Sorties) => include_str!("sorties.md").into(),
        Some(GuideIa::Chiffres) => include_str!("chiffres.md").into(),
        Some(GuideIa::Idees) => include_str!("idees.md").into(),
        Some(GuideIa::Automations) => include_str!("automations.md").into(),
        Some(GuideIa::Actions) => format!("{ACTIONS}```ts\n{}\n```\n", formes_des_actions()),
    }
}
