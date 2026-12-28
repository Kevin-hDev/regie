//! Ce que Régie demande à l'ordinateur lui-même : s'ouvrir avec lui, prévenir l'utilisateur, dire l'heure d'ici.
use crate::au_demarrage::AuDemarrage;
use crate::notifications::Notifications;
use crate::remplacer;
use crate::sommeil::SansFenetre;
use regie_commandes::Ordinateur;
use regie_formats::{Autorisation, CodeErreur, Erreur};
use regie_langues::dit;
use std::io;
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

pub(crate) struct CetOrdinateur {
    appli: AppHandle,
    demarrage: AuDemarrage,
    notifications: Arc<Notifications>,
}

fn pas_installee() -> Erreur {
    Erreur::new(CodeErreur::DemandeInvalide, dit!("Cette Régie n'est pas installée sur l'ordinateur. Installe-la, ouvre-la, puis recommence."))
}

fn refuse(cause: io::Error) -> Erreur {
    eprintln!("ouverture avec l'ordinateur non changée : {:?}", cause.kind());
    Erreur::new(CodeErreur::Disque, dit!("L'ordinateur a refusé de changer l'ouverture de Régie. Redémarre-le, puis recommence."))
}

/// Une image disque, ou l'endroit d'où macOS lance une appli à peine téléchargée : au prochain démarrage, Régie n'y sera plus.
fn de_passage(programme: &Path) -> bool {
    let programme = programme.to_string_lossy();
    programme.starts_with("/Volumes/") || programme.contains("/AppTranslocation/")
}

/// Le programme que l'ordinateur ouvrira.
fn durable(programme: Option<impl AsRef<Path>>) -> Result<impl AsRef<Path>, Erreur> {
    let programme = programme.ok_or_else(pas_installee)?;
    if de_passage(programme.as_ref()) {
        return Err(Erreur::new(CodeErreur::DemandeInvalide, dit!("Régie tourne depuis un emplacement de passage. Glisse-la dans le dossier Applications, ouvre-la de là, puis recommence.")));
    }
    Ok(programme)
}

impl CetOrdinateur {
    pub(crate) fn new(appli: &AppHandle, personnel: &Path, notifications: Arc<Notifications>) -> Self {
        Self { appli: appli.clone(), demarrage: AuDemarrage::new(personnel, &appli.config().identifier), notifications }
    }

    /// L'appli a pu changer de place ou de nom : l'ordinateur ouvrirait l'ancienne.
    pub(crate) fn corriger(&self) {
        let Ok(programme) = durable(remplacer::programme()) else { return };
        if let Err(cause) = self.demarrage.pose().and_then(|pose| if pose { self.demarrage.poser(programme.as_ref()) } else { Ok(()) }) {
            refuse(cause);
        }
    }
}

impl Ordinateur for CetOrdinateur {
    fn au_demarrage(&self) -> Result<bool, Erreur> {
        self.demarrage.pose().map_err(refuse)
    }

    fn changer_au_demarrage(&self, oui: bool) -> Result<(), Erreur> {
        if !oui {
            return self.demarrage.retirer().map_err(refuse);
        }
        self.demarrage.poser(durable(remplacer::programme())?.as_ref()).map_err(refuse)
    }

    fn notifications(&self) -> Autorisation {
        self.notifications.etat()
    }

    fn demander_notifications(&self) -> Result<(), Erreur> {
        // Personne ne regarde : la question passerait sans qu'on sache d'où elle vient.
        if self.appli.try_state::<SansFenetre>().is_some_and(|sans| sans.encore()) {
            return Err(Erreur::new(CodeErreur::DemandeInvalide, dit!("Régie travaille sans fenêtre. Ouvre-la, puis recommence.")));
        }
        if self.notifications.demander() { Ok(()) } else { Err(pas_installee()) }
    }

    fn decalage_s(&self) -> i32 {
        decalage_s()
    }
}

#[cfg(target_os = "macos")]
fn decalage_s() -> i32 {
    use objc2_foundation::NSTimeZone;
    objc2::rc::autoreleasepool(|_| {
        // Le Mac garde le fuseau vu à l'ouverture : l'utilisateur a pu voyager depuis.
        NSTimeZone::resetSystemTimeZone();
        i32::try_from(NSTimeZone::systemTimeZone().secondsFromGMT()).unwrap_or(0)
    })
}

/// Windows compte dans l'autre sens, en minutes : ce qu'il faut ajouter à l'heure d'ici pour avoir l'heure universelle.
#[cfg(windows)]
fn decalage_s() -> i32 {
    use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    /// TIME_ZONE_ID_DAYLIGHT
    const HEURE_D_ETE: u32 = 2;
    let mut fuseau = TIME_ZONE_INFORMATION::default();
    // SAFETY : Windows remplit cette fiche, qui vit jusqu'au retour.
    let saison = unsafe { GetTimeZoneInformation(&mut fuseau) };
    -60 * (fuseau.Bias + if saison == HEURE_D_ETE { fuseau.DaylightBias } else { fuseau.StandardBias })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod essais {
    use super::*;

    #[test]
    fn un_emplacement_de_passage_est_refuse_avec_la_marche_a_suivre() {
        for passage in ["/Volumes/Régie/Régie.app/Contents/MacOS/regie", "/private/var/folders/x1/T/AppTranslocation/0A-1B/d/Régie.app/Contents/MacOS/regie"] {
            let refus = durable(Some(passage)).err().unwrap();
            assert!(refus.message.contains("dossier Applications"), "{}", refus.message);
        }
        for durables in ["/Applications/Régie.app/Contents/MacOS/regie", "/Users/exemple/Volumes/Régie.app/Contents/MacOS/regie"] {
            assert_eq!(durable(Some(durables)).unwrap().as_ref(), Path::new(durables));
        }
        // Cet essai ne tourne dans aucune appli.
        assert!(durable(remplacer::programme()).err().unwrap().message.contains("pas installée"));
    }

    /// L'outil du système répond la même chose.
    #[cfg(target_os = "macos")]
    #[test]
    fn l_heure_d_ici_est_celle_du_mac() {
        let sortie = std::process::Command::new("/bin/date").arg("+%z").output().unwrap();
        let dit: i32 = String::from_utf8(sortie.stdout).unwrap().trim().parse().unwrap();
        assert_eq!(decalage_s(), (dit / 100) * 3600 + (dit % 100) * 60);
    }

    #[cfg(windows)]
    #[test]
    fn l_heure_d_ici_reste_dans_les_bornes_du_monde() {
        assert!((-12 * 3600..=14 * 3600).contains(&decalage_s()));
    }
}
