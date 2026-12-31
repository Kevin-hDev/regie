//! La fenêtre de Régie, créée par le code : Tauri ne donne la règle de contenu qu'aux pages. Un fil (Worker) naît d'un fichier
//! de code et n'en aurait aucune : il pourrait joindre n'importe quelle adresse.
use std::io::Error;
use tauri::http::{header, HeaderValue};
use tauri::{AppHandle, WebviewWindowBuilder};

/// Tout le reste vient de `tauri.conf.json`. Sans règle, pas de fenêtre : Régie ne s'ouvre pas sans protection.
pub fn creer(appli: &AppHandle) -> tauri::Result<()> {
    let reglages = &appli.config().app;
    let regle = reglages.security.csp.as_ref().ok_or_else(|| Error::other("tauri.conf.json : aucune règle de contenu"))?;
    let regle = HeaderValue::from_str(&regle.to_string()).map_err(Error::other)?;
    let fenetre = reglages.windows.iter().find(|une| une.label == crate::PRINCIPALE).ok_or_else(|| Error::other("tauri.conf.json : aucune fenêtre principale"))?;
    WebviewWindowBuilder::from_config(appli, fenetre)?
        .on_web_resource_request(move |_, reponse| {
            if reponse.headers().get(header::CONTENT_TYPE).and_then(|genre| genre.to_str().ok()).is_some_and(est_du_code) {
                reponse.headers_mut().insert(header::CONTENT_SECURITY_POLICY, regle.clone());
            }
        })
        .build()?;
    Ok(())
}

fn est_du_code(genre: &str) -> bool {
    matches!(genre.split(';').next().unwrap_or_default().trim(), "text/javascript" | "application/javascript")
}

#[cfg(test)]
mod essais {
    use super::est_du_code;

    #[test]
    fn seuls_les_fichiers_de_code_recoivent_la_regle() {
        assert!(["text/javascript", "text/javascript; charset=utf-8", "application/javascript"].into_iter().all(est_du_code));
        assert!(!["text/html", "text/css", "", "application/json"].into_iter().any(est_du_code));
    }
}
