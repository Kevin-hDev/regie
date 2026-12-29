//! La page suit le thème choisi.
#![allow(clippy::unwrap_used, clippy::panic)]
mod cachee;

use cachee::{attendre, demander, jouer};
use regie_appli::theme;
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{Action, Preference, Theme};
use std::sync::Arc;
use tauri::{Manager, WebviewWindow};

fn sombre(fenetre: &WebviewWindow) -> Option<bool> {
    demander(fenetre, "matchMedia('(prefers-color-scheme: dark)').matches").map(|vu| vu == "true")
}

fn suit(fenetre: &WebviewWindow, voulu: bool, quoi: &str) {
    attendre(&format!("{quoi}, la page qui suit"), || (sombre(fenetre)? == voulu).then_some(()));
    println!("{quoi} : la page suit");
}

fn scenes(fenetre: &WebviewWindow, regie: &Regie) {
    let ordinateur = attendre("la page qui répond", || sombre(fenetre));
    // Une Régie neuve est sombre, même sur un ordinateur clair.
    theme::suivre(fenetre.app_handle());
    suit(fenetre, true, "au départ");
    for (choix, voulu) in [(Theme::Clair, false), (Theme::Sombre, true), (Theme::Clair, false), (Theme::CommeLOrdinateur, ordinateur)] {
        regie.agir(Action::ChangerPreference { preference: Preference::Theme(choix) }).unwrap();
        theme::suivre(fenetre.app_handle());
        suit(fenetre, voulu, &format!("{choix:?}"));
    }
}

fn main() {
    let dossier = tempfile::tempdir().unwrap();
    let lieux = Lieux { donnees: dossier.path().join("donnees"), personnel: dossier.path().join("personnel") };
    let regie = Arc::new(Regie::ouvrir(lieux, Programmes::default(), "0.0.0").unwrap());
    let posee = regie.clone();
    jouer(move |appli| _ = appli.manage(posee), move |fenetre| {
        scenes(fenetre, &regie);
        regie.fermer();
        // Le dossier d'essai ne s'efface qu'ici : la sortie n'attend personne.
        dossier.close().unwrap_or_default();
    });
}
