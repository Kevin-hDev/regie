//! Le vrai programme, lancé comme une IA le lance, devant une vraie Régie. `--ia` n'ouvre aucune fenêtre.
#![allow(clippy::unwrap_used)]
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{Action, Reponse};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;

struct Lance {
    processus: Child,
    entree: Option<ChildStdin>,
    sortie: BufReader<ChildStdout>,
}

impl Drop for Lance {
    fn drop(&mut self) {
        let _ = self.processus.kill();
        let _ = self.processus.wait();
    }
}

impl Lance {
    /// Par le réglage que Régie donne à copier, mot pour mot.
    fn par(reglage: &str) -> Self {
        let reglage: Value = serde_json::from_str(reglage).unwrap();
        let regie = &reglage["mcpServers"]["regie"];
        let arguments = regie["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap());
        let mut processus = Command::new(regie["command"].as_str().unwrap()).args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (entree, sortie) = (processus.stdin.take(), BufReader::new(processus.stdout.take().unwrap()));
        Self { processus, entree, sortie }
    }

    fn dire(&mut self, methode: &str, parametres: Value) -> Value {
        writeln!(self.entree.as_mut().unwrap(), "{}", json!({ "jsonrpc": "2.0", "id": 1, "method": methode, "params": parametres })).unwrap();
        let mut ligne = String::new();
        self.sortie.read_line(&mut ligne).unwrap();
        serde_json::from_str::<Value>(&ligne).unwrap()["result"].take()
    }

    fn outil(&mut self, nom: &str, arguments: Value) -> (bool, String) {
        let rendu = self.dire("tools/call", json!({ "name": nom, "arguments": arguments }));
        (rendu["isError"].as_bool().unwrap(), rendu["content"][0]["text"].as_str().unwrap().into())
    }
}

fn ouvrir(dossier: &Path) -> Arc<Regie> {
    let lieux = Lieux { donnees: dossier.join("Mes données"), personnel: dossier.join("perso") };
    let regie = Arc::new(Regie::ouvrir(lieux, Programmes::default(), "0.1.0").unwrap().avec_programme_ia(env!("CARGO_BIN_EXE_regie").into()));
    regie.reprendre_porte_ia();
    regie
}

fn agir(regie: &Regie, action: Value) -> Reponse {
    regie.agir(serde_json::from_value::<Action>(action).unwrap()).unwrap()
}

#[test]
fn une_ia_se_branche_lit_ecrit_et_survit_a_un_redemarrage_de_regie() {
    let dossier = tempfile::tempdir().unwrap();
    std::fs::create_dir(dossier.path().join("perso")).unwrap();
    let regie = ouvrir(dossier.path());
    let lieu = regie.autoriser(&[dossier.path().join("Regie")]).unwrap().remove(0);
    agir(&regie, json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }));
    let Reponse::OuvrirPorteIa(vue) = agir(&regie, json!({ "type": "ouvrir_porte_ia", "ouverte": true })) else { unreachable!() };
    let mut ia = Lance::par(&vue.branchement.unwrap().reglage);

    // L'époque ancienne, puis la récente, dans la même conversation.
    let ancienne = ia.dire("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "essai", "version": "1" } }));
    assert_eq!(ancienne["protocolVersion"], "2025-06-18");
    let (rate, rendu) = ia.outil("noter_idee", json!({ "note": { "genre": "idee", "phrase": "Le lac en hiver" } }));
    assert!(!rate, "{rendu}");
    let recente = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28" });
    assert_eq!(ia.dire("server/discover", json!({ "_meta": recente }))["supportedVersions"][0], "2026-07-28");
    let lues = ia.dire("tools/call", json!({ "name": "lire_idees", "arguments": {}, "_meta": recente }));
    assert!(lues["resultType"] == "complete" && lues["content"][0]["text"].as_str().unwrap().contains("Le lac en hiver"), "{lues}");

    regie.fermer();
    drop(regie);
    let (rate, phrase) = ia.outil("lire_idees", json!({}));
    assert!(rate && phrase.starts_with("Régie ne répond pas."), "{phrase}");
    let regie = ouvrir(dossier.path());
    let (rate, lues) = ia.outil("lire_idees", json!({}));
    assert!(!rate && lues.contains("Le lac en hiver"), "sans relancer l'IA : {lues}");

    drop(ia.entree.take());
    assert_eq!(ia.processus.wait().unwrap().code(), Some(0));
    regie.fermer();
    assert!(!dossier.path().join("Mes données/porte.json").exists());
}

#[test]
fn sans_le_chemin_de_la_porte_le_programme_le_dit_et_ne_s_ouvre_pas() {
    let rendu = Command::new(env!("CARGO_BIN_EXE_regie")).arg("--ia").output().unwrap();
    assert_eq!((rendu.status.code(), rendu.stdout.len()), (Some(1), 0));
    assert!(String::from_utf8(rendu.stderr).unwrap().contains("porte.json"));
}
