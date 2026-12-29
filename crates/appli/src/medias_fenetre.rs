//! Le schéma `regie`, pour la seule page de l'appli : les médias de `regie-medias`, les images d'un export et les voix qu'elle envoie.
use regie_commandes::{statut_de_l_envoi, Regie};
use regie_medias::Envoi;
use std::sync::Arc;
use tauri::http::{header, Method, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

/// L'origine de la page : `tauri://localhost` sous macOS et Linux, `http://tauri.localhost` sous Windows.
const ORIGINES: [&str; 2] = ["tauri://localhost", "http://tauri.localhost"];

pub fn recevoir<R: Runtime>(contexte: UriSchemeContext<'_, R>, demande: Request<Vec<u8>>, repondeur: UriSchemeResponder) {
    // Une page d'Instagram ouverte pour la connexion ne lit pas les fichiers de l'utilisateur.
    if contexte.webview_label() != crate::PRINCIPALE {
        let mut refus = Response::new(Vec::new());
        *refus.status_mut() = StatusCode::FORBIDDEN;
        return repondeur.respond(refus);
    }
    let appli = contexte.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let regie = appli.try_state::<Arc<Regie>>();
        let entete = |nom| demande.headers().get(nom).map(|v| v.to_str().unwrap_or(""));
        if demande.method() == Method::POST {
            let origine = entete(header::ORIGIN);
            return repondeur.respond(habiller(regie_medias::repondre(envoyer(regie.as_deref().map(|r| &**r), &demande, origine)), origine));
        }
        let fichier = regie.and_then(|r| regie_medias::adresse(demande.uri().path()).and_then(|a| r.media(&a).ok()));
        let rendu = regie_medias::servir(demande.method().as_str(), entete(header::RANGE), fichier.as_deref());
        repondeur.respond(habiller(rendu, entete(header::ORIGIN)));
    });
}

/// Le statut d'un morceau d'export ou de voix. Une autre page que la nôtre n'écrit rien, même sans dire d'où elle vient.
fn envoyer(regie: Option<&Regie>, demande: &Request<Vec<u8>>, origine: Option<&str>) -> u16 {
    if !origine.is_some_and(|o| ORIGINES.contains(&o)) {
        return 403;
    }
    let envoi = regie_medias::envoi(demande.uri().path(), demande.uri().query());
    regie.zip(envoi).map_or(404, |(regie, envoi)| statut_de_l_envoi(&match envoi {
        Envoi::Export { travail, place, image } => regie.recevoir_export(&travail, place, image, demande.body()),
        Envoi::Prise { prise, place } => regie.recevoir_prise(&prise, place, demande.body()),
    }))
}

/// Sans cet accord, la page ne peut ni décoder un son ni lire une image tirée d'une vidéo. Jamais `*`.
/// `Content-Range` lui dit la taille du fichier quand elle le lit par morceaux.
fn habiller(rendu: regie_medias::Reponse, origine: Option<&str>) -> Response<Vec<u8>> {
    let mut reponse = Response::builder().status(rendu.statut).header(header::VARY, "Origin");
    for (nom, valeur) in rendu.entetes {
        reponse = reponse.header(nom, valeur);
    }
    if let Some(connue) = origine.and_then(|o| ORIGINES.iter().find(|c| **c == o)) {
        reponse = reponse.header(header::ACCESS_CONTROL_ALLOW_ORIGIN, *connue).header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range");
    }
    reponse.body(rendu.corps).unwrap_or_else(|_| {
        let mut panne = Response::new(Vec::new());
        *panne.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
        panne
    })
}

#[cfg(test)]
mod essais {
    /// Le reste des refus : `tests/export.rs`, depuis la vraie page.
    #[test]
    fn une_autre_page_n_envoie_rien() {
        let demande = tauri::http::Request::post("regie://localhost/export/0a1b?p=0&i=1").body(b"semis".to_vec()).unwrap();
        for autre in [None, Some(""), Some("null"), Some("https://exemple.org"), Some("tauri://localhost.exemple.org")] {
            assert_eq!(super::envoyer(None, &demande, autre), 403, "{autre:?}");
        }
        for connue in super::ORIGINES {
            assert_eq!(super::envoyer(None, &demande, Some(connue)), 404);
        }
    }

    #[test]
    fn seule_la_page_de_l_appli_recoit_l_accord() {
        let entete = |origine, nom| {
            let rendu = regie_medias::servir("GET", None, None);
            super::habiller(rendu, origine).headers().get(nom).and_then(|v| v.to_str().ok()).map(str::to_string)
        };
        let (accord, lisible) = ("access-control-allow-origin", "access-control-expose-headers");
        for connue in super::ORIGINES {
            assert_eq!(entete(Some(connue), accord).as_deref(), Some(connue));
            assert_eq!(entete(Some(connue), lisible).as_deref(), Some("Content-Range"));
        }
        for autre in [None, Some("null"), Some("https://exemple.org"), Some("tauri://localhost.exemple.org")] {
            assert_eq!(entete(autre, accord), None, "{autre:?}");
            assert_eq!(entete(autre, lisible), None, "{autre:?}");
        }
    }
}
