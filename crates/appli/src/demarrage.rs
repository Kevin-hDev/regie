//! Ouvrir Régie avant de montrer la fenêtre. Une panne montre un message, jamais une fenêtre blanche.
use regie_langues::dit;
use crate::fermeture::{Fermeture, DELAI};
use crate::mise_a_jour::{self, Suite};
use crate::notifications::Notifications;
use crate::ordinateur::CetOrdinateur;
use crate::presence::{self, Presence};
use crate::quitter::ApresExport;
use crate::sommeil::{self, SansFenetre};
use crate::{quitter, theme, veilleur, Depart};
use regie_commandes::{Lieux, Nouvelles, Programmes, Regie};
use regie_formats::{CodeErreur, Erreur, Evenement};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

pub(crate) fn preparer(appli: &AppHandle, depart: Depart) {
    #[cfg(target_os = "macos")]
    if depart == Depart::Ordinateur {
        presence::au_dock(appli);
    }
    if let Err(erreur) = ouvrir(appli, depart) {
        // Personne n'est devant : c'est l'IA qui le dira.
        if depart == Depart::Ia {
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

pub(crate) fn annoncer(appli: &AppHandle, evenement: Evenement) {
    if let Err(cause) = appli.emit("regie", evenement) {
        eprintln!("annonce perdue : {cause}");
    }
}

pub(crate) fn ramener(appli: &AppHandle) {
    let Some(fenetre) = appli.get_webview_window(crate::PRINCIPALE) else { return };
    // Pendant la fermeture, on ne fait pas réapparaître la fenêtre.
    if appli.try_state::<Fermeture>().is_none_or(|fermeture| fermeture.lancee()) {
        return;
    }
    quitter::oublier(appli);
    sommeil::finir(appli);
    if let Err(cause) = fenetre.unminimize().and_then(|()| afficher(&fenetre)).and_then(|()| fenetre.set_focus()) {
        eprintln!("fenêtre non ramenée : {cause}");
    }
    #[cfg(windows)]
    crate::icone::revoir(appli);
}

/// La fenêtre disparaît tout de suite, Régie finit de se fermer derrière. Faux : il n'y a plus rien à attendre.
pub fn congedier(appli: &AppHandle) -> bool {
    crate::connexion::fermer(appli);
    let Some(fermeture) = appli.try_state::<Fermeture>().filter(|f| !f.faite()) else { return false };
    if let Some(fenetre) = appli.get_webview_window(crate::PRINCIPALE) {
        presence::cacher(fenetre);
    }
    if !quitter::attendre_l_export(appli) {
        fermeture.lancer();
    }
    true
}

fn panne(message: &str) -> Erreur {
    Erreur::new(CodeErreur::Disque, message)
}

fn a_l_etroit(_: std::io::Error) -> Erreur {
    panne(dit!("L'ordinateur n'a plus de quoi lancer Régie. Ferme quelques applis, puis recommence."))
}

fn ouvrir(appli: &AppHandle, depart: Depart) -> Result<(), Erreur> {
    let sans_dossier = || panne(dit!("Régie ne trouve pas où ranger ses réglages. Vérifie ton compte d'utilisateur, puis relance l'appli."));
    let chemins = appli.path();
    let lieux = Lieux {
        donnees: chemins.app_data_dir().map_err(|_| sans_dossier())?,
        // Pas « Documents » : macOS en demande l'accès, et iCloud ou OneDrive le synchronisent souvent.
        personnel: chemins.home_dir().map_err(|_| sans_dossier())?,
    };
    let notifications = Notifications::new(appli);
    let ordinateur = CetOrdinateur::new(appli, &lieux.personnel, notifications.clone());
    if depart != Depart::Ia {
        ordinateur.corriger();
    }
    let programmes = Programmes { ffmpeg: regie_medias::trouver("ffmpeg"), ffprobe: regie_medias::trouver("ffprobe"), whisper: regie_medias::trouver("whisper-cli"), curl: regie_medias::curl(), claude: regie_medias::trouver_installe("claude") };
    let regie = Regie::ouvrir(lieux, programmes, env!("CARGO_PKG_VERSION"))?;
    let mut regie = crate::coffre::brancher(crate::reseau::brancher(crate::corbeille::brancher(regie)));
    regie = regie.avec_ordinateur(Arc::new(ordinateur));
    let fenetres = appli.clone();
    regie = regie.avec_navigateur(Box::new(move |adresse| crate::navigateur::ouvrir(&fenetres, adresse)));
    // Introuvable, la porte des IA le dira à qui voudra l'ouvrir.
    if let Ok(programme) = std::env::current_exe() {
        regie = regie.avec_programme_ia(programme);
    }
    if let Some(installateur) = mise_a_jour::installateur(appli) {
        regie = regie.avec_installateur(installateur);
    }
    let (sortie, filet) = (appli.clone(), appli.clone());
    let quitter = move || {
        sortie.state::<Suite>().lancer();
        sortie.exit(0);
    };
    let forcer = move || {
        filet.state::<Suite>().lancer();
        std::process::exit(0);
    };
    appli.manage(Suite::default());
    let regie = installer(appli, regie, quitter, forcer)?;
    appli.manage(SansFenetre::new(depart == Depart::Ia));
    appli.manage(Presence::default());
    presence::suivre(appli);
    theme::suivre(appli);
    veilleur::veiller(appli, regie, notifications).map_err(a_l_etroit)?;
    match depart {
        Depart::Ia => Ok(()),
        Depart::Ordinateur if presence::reste(appli) => Ok(()),
        _ => montrer(appli),
    }
}

/// Régie dans l'appli : ce qu'elle annonce va aux écrans, et elle se ferme proprement avant que le programme sorte.
pub fn installer(appli: &AppHandle, regie: Regie, sortir: impl FnOnce() + Send + 'static, forcer: impl FnOnce() + Send + 'static) -> Result<Arc<Regie>, Erreur> {
    let regie = Arc::new(regie);
    appli.manage(Nouvelles::default());
    appli.manage(ApresExport::default());
    let ici = appli.clone();
    regie.ecouter(Box::new(move |evenement| {
        ici.state::<Nouvelles>().entendre(&evenement);
        if evenement == Evenement::Preferences {
            presence::suivre(&ici);
            theme::suivre(&ici);
        }
        // Les écrans d'abord : fermée, Régie n'annonce plus rien.
        annoncer(&ici, evenement.clone());
        quitter::suivre(&ici, &evenement);
    }));
    let a_fermer = regie.clone();
    let fermeture = Fermeture::preparer(DELAI, move || a_fermer.fermer(), sortir, forcer).map_err(a_l_etroit)?;
    appli.manage(fermeture);
    // Une fois la fermeture prête : elle seule referme cette porte.
    regie.reprendre_porte_ia();
    appli.manage(regie.clone());
    Ok(regie)
}

/// L'utilisateur ouvre Régie ou y revient, souvent du Finder : ce qui a bougé dans ses dossiers se voit seul.
pub(crate) fn relire(appli: &AppHandle) {
    // Pas de Régie : l'ouverture a échoué, et l'a dit.
    if let Some(regie) = appli.try_state::<Arc<Regie>>() {
        let regie = Arc::clone(&regie);
        tauri::async_runtime::spawn_blocking(move || regie.relire_seule());
    }
}

/// Ouverte par l'ordinateur ou par une IA, c'est peut-être la première fois qu'elle se montre.
fn afficher(fenetre: &WebviewWindow) -> tauri::Result<()> {
    // Les écrans dessinent la barre du haut et ses trois boutons (BoutonsFenetre.tsx).
    #[cfg(windows)]
    fenetre.set_decorations(false)?;
    fenetre.show()
}

pub(crate) fn montrer(appli: &AppHandle) -> Result<(), Erreur> {
    match appli.get_webview_window(crate::PRINCIPALE).map(|fenetre| afficher(&fenetre)) {
        Some(Ok(())) => Ok(()),
        _ => Err(panne(dit!("La fenêtre de Régie ne s'affiche pas. Redémarre l'ordinateur, puis relance l'appli."))),
    }
}
