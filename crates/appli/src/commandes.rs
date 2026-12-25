//! La liste fermée de ce que les écrans peuvent appeler. Chaque travail part sur un fil à part.
use regie_commandes::Regie;
use regie_formats::{Action, CodeErreur, Erreur, Id, Reponse};
use regie_formats::bornes::DEPOT_FICHIERS;
use std::sync::Arc;
use tauri::{AppHandle, State, Url, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

/// Longueur au plus d'une adresse de lien.
const LIEN_CARACTERES: usize = 2000;

type Porte<'a> = State<'a, Arc<Regie>>;

fn refus(code: CodeErreur, message: &str) -> Erreur {
    Erreur::new(code, message)
}

async fn a_part<T: Send + 'static>(travail: impl FnOnce() -> Result<T, Erreur> + Send + 'static) -> Result<T, Erreur> {
    let interrompu = || refus(CodeErreur::Interne, "Régie n'a pas pu finir. Ferme l'appli et rouvre-la.");
    tauri::async_runtime::spawn_blocking(travail).await.unwrap_or_else(|_| Err(interrompu()))
}

#[tauri::command]
pub(crate) async fn agir(action: Action, regie: Porte<'_>) -> Result<Reponse, Erreur> {
    let regie = regie.inner().clone();
    a_part(move || regie.agir(action)).await
}

/// `None` si la personne renonce.
#[tauri::command]
pub(crate) async fn choisir_dossier(appli: AppHandle, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<Option<String>, Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let Some(choix) = appli.dialog().file().set_parent(&fenetre).blocking_pick_folder() else { return Ok(None) };
        let chemin = choix.into_path().map_err(|_| refus(CodeErreur::HorsLimites, "Cet emplacement ne peut pas être lu. Choisis-en un autre."))?;
        Ok(regie.autoriser(&[chemin])?.pop())
    })
    .await
}

#[tauri::command]
pub(crate) async fn montrer(video: Id, chemin: String, regie: Porte<'_>) -> Result<(), Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let fichier = regie.fichier(&video, &chemin)?;
        tauri_plugin_opener::reveal_item_in_dir(fichier).map_err(|_| refus(CodeErreur::Interne, "Le dossier n'a pas pu être ouvert. Ouvre-le à la main."))
    })
    .await
}

#[tauri::command]
pub(crate) async fn glisser(video: Id, chemins: Vec<String>, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<(), Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        if chemins.is_empty() || chemins.len() > DEPOT_FICHIERS {
            return Err(refus(CodeErreur::DemandeInvalide, "Glisse moins de fichiers à la fois."));
        }
        let fichiers = chemins.iter().map(|c| regie.fichier(&video, c)).collect::<Result<Vec<_>, _>>()?;
        crate::glisser::commencer(&fenetre, fichiers)
    })
    .await
}

/// Seulement `https://` : une autre adresse ouvrirait un fichier ou un programme de l'ordinateur.
fn lien(adresse: &str) -> Result<Url, Erreur> {
    let refuse = || refus(CodeErreur::DemandeInvalide, "Ce lien ne peut pas être ouvert. Seules les adresses en https le sont.");
    if adresse.len() > LIEN_CARACTERES || !adresse.starts_with("https://") || adresse.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(refuse());
    }
    Url::parse(adresse).ok().filter(|u| u.host_str().is_some_and(|h| !h.is_empty())).ok_or_else(refuse)
}

#[tauri::command]
pub(crate) async fn ouvrir_lien(adresse: String) -> Result<(), Erreur> {
    a_part(move || {
        let url = lien(&adresse)?;
        tauri_plugin_opener::open_url(url.as_str(), None::<&str>).map_err(|_| refus(CodeErreur::Interne, "Le navigateur n'a pas pu être ouvert. Copie l'adresse à la main."))
    })
    .await
}

#[cfg(test)]
mod essais {
    #[test]
    fn seuls_les_liens_https_passent() {
        assert!(super::lien("https://exemple.org/a?b=1").is_ok());
        for faux in ["http://exemple.org", "file:///etc/hosts", "javascript:alert(1)", "https://", "HTTPS://exemple.org", "https://exemple.org/a b", " https://exemple.org", "mailto:a", ""] {
            assert!(super::lien(faux).is_err(), "{faux}");
        }
        assert!(super::lien(&format!("https://exemple.org/{}", "a".repeat(2000))).is_err());
    }
}
