//! Un fil (Worker) naît d'un fichier de code : la règle de contenu doit venir avec lui.
#![allow(clippy::unwrap_used, clippy::panic)]
mod cachee;

use cachee::{attendre, demander, jouer};
use regie_appli::contexte;

/// La réponse arrive après coup : la page la garde, l'essai la relit.
const DEMANDE: &str = r#"(() => {
    if (globalThis.regles) return globalThis.regles;
    const adresses = ['script[src]', 'link[rel=stylesheet]'].map((quoi) => document.querySelector(quoi)).map((un) => un?.src ?? un?.href);
    if (!globalThis.demande && adresses.every(Boolean)) {
        globalThis.demande = Promise.all(adresses.map((une) => fetch(une).then((lue) => lue.headers.get('content-security-policy') ?? 'aucune')))
            .then((lues) => { globalThis.regles = lues; });
    }
    return null;
})()"#;

fn main() {
    let voulue = contexte().config().app.security.csp.as_ref().unwrap().to_string();
    jouer(|_| {}, move |fenetre| {
        let regles: Vec<String> = attendre("la règle des fichiers (écrans construits par « npm run build » ?)", || serde_json::from_str(&demander(fenetre, DEMANDE)?).ok()?);
        assert_eq!(regles, [voulue, "aucune".into()]);
        println!("un fichier de code porte la règle de la page, une feuille de style non");
    });
}
