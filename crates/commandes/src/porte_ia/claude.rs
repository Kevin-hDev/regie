//! Claude Code prend Régie d'un geste : le skill et la porte, dans un dossier que Régie écrit et qu'il lit sur place.
use crate::ecriture::ecrire;
use crate::erreurs::refus;
use crate::guide;
use crate::programmes::{arrete, executer, Echec};
use crate::Regie;
use regie_langues::dit;
use regie_formats::{ClaudeCode, CodeErreur, Erreur, GenreTravail};
use serde_json::{json, Value};
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Le nom du plugin, et celui du dossier qui le propose. Il sert aussi dans les lignes à copier.
pub(super) const PLUGIN: &str = "regie@regie";
const DOSSIER: &str = "claude-code";
const RESUME: &str = "Tenir Régie, l'appli qui suit tes vidéos de l'idée à la mise en ligne.";
/// Une demi-seconde sur un ordinateur rapide.
const PATIENCE: Duration = Duration::from_secs(60);
/// `plugin list` nomme tous les plugins : quelques centaines tiennent largement.
const LISTE_OCTETS: usize = 2_000_000;

fn absent() -> &'static str {
    dit!("Régie ne trouve pas Claude Code sur cet ordinateur. Copie les lignes dans un terminal, ou installe Claude Code puis relance Régie.")
}
fn refuse() -> &'static str {
    dit!("Claude Code n'a pas voulu. Copie les lignes dans un terminal : il y dira pourquoi.")
}
fn porte_fermee() -> &'static str {
    dit!("Ouvre d'abord la porte des IA : Claude Code n'aurait rien à qui parler.")
}

pub(super) fn dossier(donnees: &Path) -> PathBuf {
    donnees.join(DOSSIER)
}

/// Récrit à chaque ouverture de la porte : il suit la version de Régie, et l'endroit où elle est rangée.
pub(super) fn ecrire_le_plugin(regie: &Regie, reglage: &Value) -> io::Result<()> {
    let ici = dossier(&regie.lieux.donnees);
    let (auteur, version) = (json!({ "name": "Régie" }), &regie.version_appli);
    let marche = json!({ "name": "regie", "owner": auteur, "description": RESUME, "plugins": [{ "name": "regie", "source": "./regie", "description": RESUME }] });
    let plugin = json!({ "name": "regie", "version": version, "description": RESUME, "author": auteur });
    for (nom, valeur) in [(".claude-plugin/marketplace.json", &marche), ("regie/.claude-plugin/plugin.json", &plugin), ("regie/.mcp.json", reglage)] {
        ecrire(&ici.join(nom), format!("{valeur:#}").as_bytes())?;
    }
    for (nom, texte) in guide::fichiers_du_skill() {
        ecrire(&ici.join("regie/skills/regie").join(nom), texte.as_bytes())?;
    }
    Ok(())
}

pub(crate) fn voir(regie: &Regie) -> Result<ClaudeCode, Erreur> {
    regie.travaux.sans_attendre(GenreTravail::ClaudeCode, |suivi| etat(regie, suivi.arret))
}

pub(crate) fn brancher(regie: &Regie, branche: bool) -> Result<ClaudeCode, Erreur> {
    if branche && super::prendre(&regie.porte_ia.place).ouverte.is_none() {
        return Err(refus(CodeErreur::DemandeInvalide, porte_fermee()));
    }
    let ici = dossier(&regie.lieux.donnees);
    regie.travaux.sans_attendre(GenreTravail::ClaudeCode, |suivi| {
        let demander = |mots: &[&OsStr]| lancer(regie, mots, suivi.arret);
        let mot = OsStr::new;
        if branche {
            demander(&[mot("marketplace"), mot("add"), ici.as_os_str()])?;
            demander(&[mot("install"), mot(PLUGIN), mot("--scope"), mot("user")])?;
        } else {
            demander(&[mot("uninstall"), mot(PLUGIN), mot("--scope"), mot("user")])?;
            demander(&[mot("marketplace"), mot("remove"), mot("regie")])?;
        }
        etat(regie, suivi.arret)
    })
}

/// Demandé à Claude Code à chaque fois : l'utilisateur peut aussi le retirer de là-bas.
fn etat(regie: &Regie, arret: &AtomicBool) -> Result<ClaudeCode, Erreur> {
    if regie.medias.programmes.claude.is_none() {
        return Ok(ClaudeCode::Absent);
    }
    let dit = lancer(regie, &["list", "--json"].map(OsStr::new), arret)?;
    let plugins: Vec<Value> = serde_json::from_slice(&dit).map_err(|_| refus(CodeErreur::Interne, refuse()))?;
    let branche = plugins.iter().any(|p| p["id"] == PLUGIN && p["enabled"] == true);
    Ok(if branche { ClaudeCode::Branche } else { ClaudeCode::ABrancher })
}

fn lancer(regie: &Regie, mots: &[&OsStr], arret: &AtomicBool) -> Result<Vec<u8>, Erreur> {
    let absent = || refus(CodeErreur::ProgrammeAbsent, absent());
    let programme = regie.medias.programmes.claude.as_deref().ok_or_else(absent)?;
    let mut commande = Command::new(programme);
    // Lancée par le Finder, une appli n'a presque pas de `PATH` : installé par npm, Claude Code n'y trouverait pas `node`, son voisin.
    let connus = std::env::var_os("PATH").unwrap_or_default();
    let chemins = programme.parent().map(PathBuf::from).into_iter().chain(std::env::split_paths(&connus));
    if let Ok(chemins) = std::env::join_paths(chemins) {
        commande.env("PATH", chemins);
    }
    // Là où il est lancé, il lirait les réglages du projet qui s'y trouve.
    commande.arg("plugin").args(mots).current_dir(&regie.lieux.donnees);
    let mut dit = Vec::new();
    executer(commande, PATIENCE, arret, |morceau| dit.extend_from_slice(&morceau[..morceau.len().min(LISTE_OCTETS.saturating_sub(dit.len()))])).map_err(|echec| match echec {
        Echec::Arrete => arrete(),
        Echec::Absent => absent(),
        Echec::Refuse | Echec::TropLong | Echec::Disque(_) => refus(CodeErreur::Interne, refuse()),
    })?;
    Ok(dit)
}
