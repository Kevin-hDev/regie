//! La corbeille du Mac. Rien ici n'efface : ce qui est refusé reste à sa place.
use objc2::rc::autoreleasepool;
use objc2_foundation::{NSFileManager, NSString, NSURL};
use regie_commandes::{PanneCorbeille, Regie};
use std::path::Path;

/// NSFeatureUnsupportedError : le volume n'a pas de corbeille.
const SANS_CORBEILLE: isize = 3328;

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_corbeille(Box::new(jeter))
}

fn jeter(fichier: &Path) -> Result<(), PanneCorbeille> {
    // Un nom qui ne s'écrit pas en texte désignerait un autre fichier une fois converti.
    let nom = fichier.to_str().ok_or(PanneCorbeille::Refusee)?;
    // Appelé hors du fil principal, où personne ne rend au Mac la mémoire qu'il prête.
    autoreleasepool(|_| {
        let adresse = NSURL::fileURLWithPath(&NSString::from_str(nom));
        NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&adresse, None).map_err(|panne| {
            // Le code seul : le message du Mac porte le chemin.
            eprintln!("la corbeille a refusé un fichier : {:?}", panne.code());
            if panne.code() == SANS_CORBEILLE {
                PanneCorbeille::Absente
            } else {
                PanneCorbeille::Refusee
            }
        })
    })
}

#[cfg(test)]
mod essais {
    /// Laisse un petit fichier dans la corbeille de qui le lance.
    #[test]
    #[ignore = "touche la vraie corbeille"]
    fn un_fichier_part_a_la_vraie_corbeille() {
        let fichier = std::env::temp_dir().join(format!("regie-essai-corbeille-{}.txt", std::process::id()));
        assert!(std::fs::write(&fichier, "essai").is_ok());
        assert!(super::jeter(&fichier).is_ok());
        assert!(!fichier.exists());
    }
}
