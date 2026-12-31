//! La liste fermée de ce que les écrans peuvent appeler. Chaque travail part sur un fil à part.
use regie_langues::dit;
use crate::connexion;
use crate::demarrage::relire;
use regie_commandes::Regie;
use regie_formats::{Action, Cible, CleFewchat, CodeErreur, Erreur, Genre, Reponse};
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
    let interrompu = || refus(CodeErreur::Interne, dit!("Régie n'a pas pu finir. Ferme l'appli et rouvre-la."));
    tauri::async_runtime::spawn_blocking(travail).await.unwrap_or_else(|_| Err(interrompu()))
}

#[tauri::command]
pub(crate) async fn agir(action: Action, appli: AppHandle, regie: Porte<'_>) -> Result<Reponse, Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let reponse = regie.agir(action);
        if regie.un_dossier_attend() {
            relire(&appli);
        }
        reponse
    })
    .await
}

/// `None` si la personne renonce.
#[tauri::command]
pub(crate) async fn choisir_dossier(appli: AppHandle, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<Option<String>, Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let Some(choix) = appli.dialog().file().set_parent(&fenetre).blocking_pick_folder() else { return Ok(None) };
        let chemin = choix.into_path().map_err(|_| refus(CodeErreur::HorsLimites, dit!("Cet emplacement ne peut pas être lu. Choisis-en un autre.")))?;
        Ok(regie.autoriser(&[chemin])?.pop())
    })
    .await
}

/// Vide si la personne renonce.
#[tauri::command]
pub(crate) async fn choisir_fichiers(genre: Genre, appli: AppHandle, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<Vec<String>, Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let (mut fenetre, extensions) = (appli.dialog().file().set_parent(&fenetre), regie_commandes::extensions(genre));
        if !extensions.is_empty() {
            fenetre = fenetre.add_filter(dit!("Fichiers"), extensions);
        }
        let choix = fenetre.blocking_pick_files().unwrap_or_default();
        let chemins = choix.into_iter().map(|c| c.into_path()).collect::<Result<Vec<_>, _>>();
        regie.autoriser(&chemins.map_err(|_| refus(CodeErreur::HorsLimites, dit!("Ces fichiers ne peuvent pas être lus. Choisis-en d'autres.")))?)
    })
    .await
}

#[tauri::command]
pub(crate) async fn montrer(cible: Cible, regie: Porte<'_>) -> Result<(), Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        let fichier = regie.montrable(&cible)?;
        tauri_plugin_opener::reveal_item_in_dir(fichier).map_err(|_| refus(CodeErreur::Interne, dit!("Le dossier n'a pas pu être ouvert. Ouvre-le à la main.")))
    })
    .await
}

#[tauri::command]
pub(crate) async fn glisser(cibles: Vec<Cible>, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<(), Erreur> {
    let regie = regie.inner().clone();
    a_part(move || {
        if cibles.is_empty() || cibles.len() > DEPOT_FICHIERS {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Glisse moins de fichiers à la fois.")));
        }
        let fichiers = cibles.iter().map(|cible| regie.montrable(cible)).collect::<Result<Vec<_>, _>>()?;
        crate::glisser::commencer(&fenetre, fichiers)
    })
    .await
}

/// Seulement `https://` : une autre adresse ouvrirait un fichier ou un programme de l'ordinateur.
fn lien(adresse: &str) -> Result<Url, Erreur> {
    let refuse = || refus(CodeErreur::DemandeInvalide, dit!("Ce lien ne peut pas être ouvert. Seules les adresses en https le sont."));
    if adresse.len() > LIEN_CARACTERES || !adresse.starts_with("https://") || adresse.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(refuse());
    }
    Url::parse(adresse).ok().filter(|u| u.host_str().is_some_and(|h| !h.is_empty())).ok_or_else(refuse)
}

#[tauri::command]
pub(crate) async fn ouvrir_lien(appli: AppHandle, adresse: String) -> Result<(), Erreur> {
    a_part(move || {
        let url = lien(&adresse)?;
        crate::navigateur::ouvrir(&appli, url.as_str()).then_some(()).ok_or_else(|| refus(CodeErreur::Interne, dit!("Le navigateur n'a pas pu être ouvert. Copie l'adresse à la main.")))
    })
    .await
}

/// `None` si l'utilisateur ferme la fenêtre. La connexion obtenue va au moteur sans passer par les écrans.
#[tauri::command]
pub(crate) async fn connecter_instagram(adresse: String, fenetre: WebviewWindow, regie: Porte<'_>) -> Result<Option<Reponse>, Erreur> {
    let tour = connexion::tour();
    let regie = regie.inner().clone();
    let moteur = regie.clone();
    let adresse = a_part(move || moteur.fewchat_repond(&adresse)).await?;
    let origine = Url::parse(&adresse).map_err(|_| refus(CodeErreur::DemandeInvalide, dit!("Cette adresse ne peut pas être ouverte. Vérifie-la.")))?;
    // Renoncé pendant la vérification : la fenêtre ne s'ouvre plus.
    if tour != connexion::tour() {
        return Ok(None);
    }
    let Some(session) = connexion::demander(&fenetre, origine, true).await? else { return Ok(None) };
    if tour != connexion::tour() {
        return Ok(None);
    }
    a_part(move || regie.agir(Action::ConnecterFewchat { adresse, cle: CleFewchat::Session { secret: session.as_str().into() } }).map(Some)).await
}

#[tauri::command]
pub(crate) async fn fermer_connexion(appli: AppHandle) {
    connexion::renoncer(&appli);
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
