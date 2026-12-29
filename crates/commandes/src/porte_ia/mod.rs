//! La porte des IA : son interrupteur, et `porte.json`, que ce module seul écrit et efface.
mod a_faire;
mod branchement;
pub(crate) mod claude;
mod demandes;
pub(crate) mod droits;
mod ecoute;
mod ecritures;
mod lectures;
mod lots;
mod metricool;
mod montage;
pub(crate) mod montage_ecrit;
pub(crate) mod style_pret;

use crate::ecriture::{ecrire_secret, effacer};
use crate::erreurs::disque;
use crate::horloge::nouvel_id;
use crate::journal::Ligne;
use crate::medias::hasard;
use crate::reglages::ecrire_reglages;
use crate::reperes::empreinte;
use crate::verrou::{self, Verrou};
use crate::{Regie, FERMETURE_MAX};
use ecoute::Ecoute;
use regie_langues::dit;
use regie_formats::{AdressePorte, Branchement, Erreur, Evenement, PorteIaVue, ReglagesOrdinateur, VERSION_PORTE_IA};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

const NOM: &str = "porte.json";
fn sans_programme() -> &'static str {
    dit!("Régie ne retrouve pas son propre programme. Relance-la, puis rouvre la porte.")
}
fn impossible() -> &'static str {
    dit!("Régie n'a pas pu ouvrir sa porte sur cet ordinateur. Relance-la, puis recommence.")
}

struct Ouverte {
    ecoute: Ecoute,
    branchement: Branchement,
    /// Une seule Régie écrit l'adresse. Deux IA la réveillent parfois ensemble : la seconde y mettrait une Régie sans dossier.
    _seule: Verrou,
}

#[derive(Default)]
struct Place {
    ouverte: Option<Ouverte>,
    empechee: Option<String>,
}

#[derive(Default)]
pub(crate) struct PorteIa {
    pub programme: Option<PathBuf>,
    /// Faible : l'écoute vit dans `Regie`, qu'elle garderait sinon en vie pour toujours.
    regie: OnceLock<Weak<Regie>>,
    /// Pris avant `etat`, jamais après. Le fil de l'écoute ne le prend pas : fermer la porte l'attend.
    place: Mutex<Place>,
    /// Le numéro de la porte ouverte. Il change quand elle se ferme : un lot venu d'une porte fermée ne reprend pas dans la suivante.
    numero: AtomicU64,
    derniere_le: Mutex<Option<String>>,
    /// La même, sur l'horloge qui ne recule pas ; d'abord, l'ouverture de la porte.
    passage: Mutex<Option<Instant>>,
}

fn prendre<T>(verrou: &Mutex<T>) -> MutexGuard<'_, T> {
    verrou.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn voir(regie: &Regie) -> Result<PorteIaVue, Erreur> {
    let place = prendre(&regie.porte_ia.place);
    Ok(PorteIaVue {
        ouverte: regie.etat()?.reglages.porte_ia,
        branchement: place.ouverte.as_ref().map(|o| o.branchement.clone()),
        empechee: place.empechee.clone(),
        derniere_le: prendre(&regie.porte_ia.derniere_le).clone(),
    })
}

pub(crate) fn ouvrir(regie: &Regie, ouverte: bool) -> Result<PorteIaVue, Erreur> {
    let note = {
        let mut etat = regie.etat()?;
        let voulus = ReglagesOrdinateur { porte_ia: ouverte, ..etat.reglages.clone() };
        let note = ecrire_reglages(&regie.lieux.donnees, &voulus);
        // Éteinte, elle se ferme même quand le disque refuse de le retenir : l'utilisateur la croirait fermée.
        if note.is_ok() || !ouverte {
            etat.reglages = voulus;
        }
        note
    };
    aligner(regie);
    regie.annonces.dire(Evenement::PorteIa);
    note.and_then(|()| voir(regie))
}

/// Une fois au lancement : la porte laissée ouverte se rouvre. Un échec se lit dans `empechee`, et n'empêche pas Régie de s'ouvrir.
pub(crate) fn reprendre(regie: &Arc<Regie>) {
    if regie.porte_ia.regie.set(Arc::downgrade(regie)).is_err() {
        return;
    }
    // Resté d'un arrêt brutal, il désigne une porte qui n'existe plus. Sinon, c'est celle d'une autre Régie.
    if verrou::prendre(&regie.lieux.donnees).is_ok() {
        retirer_l_adresse(regie);
    }
    aligner(regie);
}

/// La porte est ouverte, et une IA est passée il y a moins de `repos`.
pub(crate) fn sert(regie: &Regie, repos: Duration) -> bool {
    prendre(&regie.porte_ia.place).ouverte.is_some() && prendre(&regie.porte_ia.passage).is_some_and(|passage| passage.elapsed() < repos)
}

/// Régie se ferme.
pub(crate) fn fermer(regie: &Regie, echeance: Instant) {
    condamner(regie, &mut prendre(&regie.porte_ia.place), echeance);
}

/// La porte suit l'interrupteur, relu ici : de deux clics presque ensemble, le dernier l'emporte.
fn aligner(regie: &Regie) {
    let mut place = prendre(&regie.porte_ia.place);
    // Régie en train de se fermer n'ouvre plus rien.
    let allume = regie.etat().is_ok_and(|etat| etat.reglages.porte_ia);
    place.empechee = None;
    if !allume {
        return condamner(regie, &mut place, Instant::now() + FERMETURE_MAX);
    }
    if place.ouverte.is_none() {
        match installer(regie) {
            Ok(ouverte) => {
                place.ouverte = Some(ouverte);
                *prendre(&regie.porte_ia.passage) = Some(Instant::now());
            }
            Err(phrase) => {
                noter(regie, "porte_ia_empechee", None);
                place.empechee = Some(phrase);
            }
        }
    }
}

/// Un jeton neuf à chaque fois : celui d'une porte fermée n'ouvre plus rien.
fn installer(regie: &Regie) -> Result<Ouverte, String> {
    let _seule = verrou::prendre(&regie.lieux.donnees).map_err(|refus| refus.message)?;
    let (programme, faible) = regie.porte_ia.programme.as_ref().zip(regie.porte_ia.regie.get()).ok_or(sans_programme())?;
    let chemin = regie.lieux.donnees.join(NOM);
    let (branchement, reglage) = branchement::pour(programme, &chemin, &claude::dossier(&regie.lieux.donnees))?;
    claude::ecrire_le_plugin(regie, &reglage).map_err(|panne| disque(panne).message)?;
    let jeton = hasard();
    let (faible, attendue, porte) = (faible.clone(), empreinte(jeton.as_bytes()), regie.porte_ia.numero.load(Ordering::SeqCst));
    let secret = jeton.clone();
    let ecoute = Ecoute::ouvrir(move |salut| demandes::prouver(&secret, salut), move |ligne| demandes::repondre(&*faible.upgrade()?, &attendue, porte, ligne)).map_err(|_| impossible())?;
    let adresse = AdressePorte { version: VERSION_PORTE_IA, port: ecoute.port(), jeton };
    if let Err(panne) = serde_json::to_vec(&adresse).map_err(Into::into).and_then(|octets| ecrire_secret(&chemin, &octets)) {
        ecoute.fermer(Instant::now() + FERMETURE_MAX);
        retirer_l_adresse(regie);
        return Err(disque(panne).message);
    }
    Ok(Ouverte { ecoute, branchement, _seule })
}

fn condamner(regie: &Regie, place: &mut Place, echeance: Instant) {
    if let Some(ouverte) = place.ouverte.take() {
        regie.porte_ia.numero.fetch_add(1, Ordering::SeqCst);
        retirer_l_adresse(regie);
        ouverte.ecoute.fermer(echeance);
    }
}

/// S'il ne part pas, rien de grave : son jeton n'ouvre plus rien.
fn retirer_l_adresse(regie: &Regie) {
    if let Err(panne) = effacer(&regie.lieux.donnees.join(NOM)) {
        noter(regie, "porte_ia_adresse_restee", Some(format!("{:?}", panne.kind())));
    }
}

fn noter(regie: &Regie, evenement: &str, detail: Option<String>) {
    regie.journal.noter(Ligne { op: &nouvel_id(), evenement, action: None, detail });
}
