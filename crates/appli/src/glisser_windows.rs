//! Glisser de vrais fichiers hors de la fenêtre, avec le mécanisme de Windows.
use regie_langues::dit;
use regie_formats::{CodeErreur, Erreur};
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;
use tauri::WebviewWindow;
use windows::core::{Result as Rendu, HSTRING};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::DROPEFFECT_COPY;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{BHID_DataObject, ILFree, SHCreateShellItemArrayFromIDLists, SHDoDragDrop, SHParseDisplayName};

/// Pendant un glisser, Windows continue de servir la fenêtre : un second pourrait commencer dedans.
static EN_COURS: AtomicBool = AtomicBool::new(false);

fn refus() -> Erreur {
    Erreur::new(CodeErreur::Interne, dit!("Le glisser n'a pas démarré. Montre le fichier dans son dossier, puis glisse-le de là."))
}

pub(crate) fn commencer(fenetre: &WebviewWindow, fichiers: Vec<PathBuf>) -> Result<(), Erreur> {
    let (envoi, retour) = channel();
    let cible = fenetre.clone();
    fenetre
        .run_on_main_thread(move || {
            // Celui qui attendait a pu renoncer : l'envoi perdu est sans conséquence.
            let repondre = |reponse| drop(envoi.send(reponse));
            if EN_COURS.swap(true, Ordering::SeqCst) {
                return repondre(Err(Erreur::new(CodeErreur::Occupe, dit!("Un glisser est déjà en cours. Termine-le, puis recommence."))));
            }
            match (cible.hwnd(), rassembler(&fichiers)) {
                (Ok(fenetre), Ok(donnees)) => {
                    // Répondu avant : la ligne suivante ne rend la main qu'une fois la souris relâchée.
                    repondre(Ok(()));
                    // SAFETY: la fenêtre vit, on est sur son fil, et les données vivent jusqu'au retour.
                    if let Err(panne) = unsafe { SHDoDragDrop(Some(fenetre), &donnees, None, DROPEFFECT_COPY) } {
                        eprintln!("glisser refusé : {:?}", panne.code());
                    }
                }
                _ => repondre(Err(refus())),
            }
            EN_COURS.store(false, Ordering::SeqCst);
        })
        .map_err(|_| refus())?;
    retour.recv_timeout(Duration::from_secs(5)).map_err(|_| refus())?
}

/// Les adresses que Windows prête, rendues quoi qu'il arrive.
struct Adresses(Vec<*const ITEMIDLIST>);

impl Drop for Adresses {
    fn drop(&mut self) {
        for adresse in &self.0 {
            // SAFETY: chacune vient de `SHParseDisplayName`, et n'est rendue qu'ici.
            unsafe { ILFree(Some(*adresse)) };
        }
    }
}

fn rassembler(fichiers: &[PathBuf]) -> Rendu<IDataObject> {
    let mut adresses = Adresses(Vec::with_capacity(fichiers.len()));
    for fichier in fichiers {
        let mut adresse = null_mut();
        // SAFETY: Windows écrit l'adresse dans notre variable, qui vit pendant l'appel.
        unsafe { SHParseDisplayName(&HSTRING::from(fichier.as_os_str()), None, &mut adresse, 0, None) }?;
        adresses.0.push(adresse);
    }
    // SAFETY: les adresses vivent jusqu'à la fin de cette fonction ; Windows en garde ses propres copies.
    unsafe { SHCreateShellItemArrayFromIDLists(&adresses.0)?.BindToHandler(None, &BHID_DataObject) }
}
