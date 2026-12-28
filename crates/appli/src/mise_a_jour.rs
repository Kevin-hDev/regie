//! La mise à jour, côté appli : Régie remplacée, elle se ferme comme d'habitude, puis se rouvre.
use regie_langues::dit;
use crate::demarrage::congedier;
use crate::sommeil::SansFenetre;
use crate::{presence, remplacer, Depart};
use regie_commandes::Installateur;
use regie_formats::{CodeErreur, Erreur};
use std::process::Command;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// La moitié publique de la clé qui signe les versions, telle que `cargo tauri signer generate` l'écrit. Vide, Régie renvoie à la page.
const CLE_PUBLIQUE: &str = include_str!("../cle-publique.txt");

/// Ce qui se lance une fois Régie fermée. Une seule fois, même si la fermeture doit être forcée.
#[derive(Default)]
pub(crate) struct Suite(Mutex<Option<Command>>);

impl Suite {
    fn prevoir(&self, commande: Option<Command>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = commande;
    }

    pub(crate) fn lancer(&self) {
        let commande = self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(Err(cause)) = commande.map(|mut c| c.spawn()) {
            eprintln!("Régie ne s'est pas rouverte : {cause}");
        }
    }
}

/// Rien, quand Régie ne peut pas se remplacer ici : lancée depuis son image disque, d'un dossier protégé, ou en construction.
pub(crate) fn installateur(appli: &AppHandle) -> Option<Installateur> {
    let cle = CLE_PUBLIQUE.trim();
    if cle.is_empty() || !remplacer::possible() {
        return None;
    }
    let appli = appli.clone();
    let installer = move |fichier: &std::path::Path, numero: &str| {
        // Réveillée par une IA, elle ne se rouvre pas ; fenêtre fermée, elle se rouvre sans passer devant l'utilisateur.
        let rouvrir = (!appli.state::<SansFenetre>().encore()).then(|| if presence::visible(&appli) { Depart::Utilisateur } else { Depart::Ordinateur });
        let suite = remplacer::installer(fichier, numero, rouvrir).map_err(|cause| {
            eprintln!("mise à jour non installée : {cause}");
            Erreur::new(CodeErreur::Disque, dit!("La mise à jour n'a pas pu s'installer, et Régie n'a pas changé. Prends-la sur sa page, dans les réglages, à la ligne À propos."))
        })?;
        appli.state::<Suite>().prevoir(suite);
        congedier(&appli);
        Ok(())
    };
    Some(Installateur { cle: cle.into(), fichier: remplacer::fichier, installer: Box::new(installer) })
}
