//! Ouvrir Régie avant de montrer la fenêtre. Une panne montre un message, jamais une fenêtre blanche.
use regie_langues::dit;
use crate::fermeture::{Fermeture, DELAI};
use crate::mise_a_jour::{self, Suite};
use crate::sommeil::{self, SansFenetre};
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{CodeErreur, Erreur};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

pub(crate) fn preparer(appli: &AppHandle, sans_fenetre: bool) {
    if let Err(erreur) = ouvrir(appli, sans_fenetre) {
        // Personne n'est devant : c'est l'IA qui le dira.
        if sans_fenetre {
            eprintln!("Régie ne s'est pas réveillée : {}", erreur.message);
            return appli.exit(1);
        }
        let sortie = appli.clone();
        dire(appli, &erreur.message, move || sortie.exit(1));
    }
}

/// Une phrase pour l'utilisateur, sans bloquer le fil de la fenêtre.
pub(crate) fn dire(appli: &AppHandle, message: &str, suite: impl FnOnce() + Send + 'static) {
    appli.dialog().message(message).title("Régie").kind(MessageDialogKind::Error).show(move |_| suite());
}

pub(crate) fn ramener(appli: &AppHandle) {
    let Some(fenetre) = appli.get_webview_window(crate::PRINCIPALE) else { return };
    // Pendant la fermeture, on ne fait pas réapparaître la fenêtre.
    if appli.try_state::<Fermeture>().is_none_or(|fermeture| fermeture.lancee()) {
        return;
    }
    sommeil::finir(appli);
    if let Err(cause) = fenetre.unminimize().and_then(|()| fenetre.show()).and_then(|()| fenetre.set_focus()) {
        eprintln!("fenêtre non ramenée : {cause}");
    }
}

/// La fenêtre disparaît tout de suite, Régie finit de se fermer derrière. Faux : il n'y a plus rien à attendre.
pub(crate) fn congedier(appli: &AppHandle) -> bool {
    crate::connexion::fermer(appli);
    let Some(fermeture) = appli.try_state::<Fermeture>().filter(|f| !f.faite()) else { return false };
    if let Some(Err(cause)) = appli.get_webview_window(crate::PRINCIPALE).map(|fenetre| fenetre.hide()) {
        eprintln!("fenêtre non masquée : {cause}");
    }
    fermeture.lancer();
    true
}

fn panne(message: &str) -> Erreur {
    Erreur::new(CodeErreur::Disque, message)
}

fn ouvrir(appli: &AppHandle, sans_fenetre: bool) -> Result<(), Erreur> {
    let sans_dossier = || panne(dit!("Régie ne trouve pas où ranger ses réglages. Vérifie ton compte d'utilisateur, puis relance l'appli."));
    let chemins = appli.path();
    let lieux = Lieux {
        donnees: chemins.app_data_dir().map_err(|_| sans_dossier())?,
        // Pas « Documents » : macOS en demande l'accès, et iCloud ou OneDrive le synchronisent souvent.
        personnel: chemins.home_dir().map_err(|_| sans_dossier())?,
    };
    let programmes = Programmes { ffmpeg: regie_medias::trouver("ffmpeg"), ffprobe: regie_medias::trouver("ffprobe"), whisper: regie_medias::trouver("whisper-cli"), curl: regie_medias::trouver("curl"), claude: regie_medias::trouver("claude") };
    let regie = Regie::ouvrir(lieux, programmes, env!("CARGO_PKG_VERSION"))?;
    let mut regie = crate::coffre::brancher(crate::reseau::brancher(crate::corbeille::brancher(regie)));
    regie = regie.avec_navigateur(Box::new(|adresse| tauri_plugin_opener::open_url(adresse, None::<&str>).is_ok()));
    // Introuvable, la porte des IA le dira à qui voudra l'ouvrir.
    if let Ok(programme) = std::env::current_exe() {
        regie = regie.avec_programme_ia(programme);
    }
    if let Some(installateur) = mise_a_jour::installateur(appli) {
        regie = regie.avec_installateur(installateur);
    }
    let regie = Arc::new(regie);
    let annonce = appli.clone();
    regie.ecouter(Box::new(move |evenement| {
        if let Err(cause) = annonce.emit("regie", evenement) {
            eprintln!("annonce perdue : {cause}");
        }
    }));
    appli.manage(Suite::default());
    let (a_fermer, sortie, filet) = (regie.clone(), appli.clone(), appli.clone());
    let quitter = move || {
        sortie.state::<Suite>().lancer();
        sortie.exit(0);
    };
    let forcer = move || {
        filet.state::<Suite>().lancer();
        std::process::exit(0);
    };
    let fermeture = Fermeture::preparer(DELAI, move || a_fermer.fermer(), quitter, forcer)
        .map_err(|_| panne(dit!("L'ordinateur n'a plus de quoi lancer Régie. Ferme quelques applis, puis recommence.")))?;
    // Une fois la fermeture prête : elle seule referme cette porte.
    regie.reprendre_porte_ia();
    appli.manage(regie.clone());
    appli.manage(fermeture);
    appli.manage(SansFenetre::new(sans_fenetre));
    if sans_fenetre {
        return sommeil::veiller(appli, regie).map_err(|_| panne(dit!("L'ordinateur n'a plus de quoi lancer Régie. Ferme quelques applis, puis recommence.")));
    }
    montrer(appli)
}

/// L'utilisateur ouvre Régie ou y revient, souvent du Finder : ce qui a bougé dans ses dossiers se voit seul.
pub(crate) fn relire(appli: &AppHandle) {
    // Pas de Régie : l'ouverture a échoué, et l'a dit.
    if let Some(regie) = appli.try_state::<Arc<Regie>>() {
        let regie = Arc::clone(&regie);
        tauri::async_runtime::spawn_blocking(move || regie.relire_seule());
    }
}

/// La fenêtre, pour la première fois.
pub(crate) fn montrer(appli: &AppHandle) -> Result<(), Erreur> {
    let montree = appli.get_webview_window(crate::PRINCIPALE).map(|f| {
        // Les écrans dessinent la barre du haut et ses trois boutons (BoutonsFenetre.tsx).
        #[cfg(windows)]
        f.set_decorations(false)?;
        f.show()
    });
    match montree {
        Some(Ok(())) => Ok(()),
        _ => Err(panne(dit!("La fenêtre de Régie ne s'affiche pas. Redémarre l'ordinateur, puis relance l'appli."))),
    }
}
