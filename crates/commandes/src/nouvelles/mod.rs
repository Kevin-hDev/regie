//! Ce qui mérite de prévenir l'utilisateur quand il ne regarde pas Régie. Chaque nouvelle se dit une seule fois ; la montrer revient à la fenêtre.
mod textes;

#[cfg(test)]
pub(crate) use textes::libelle;

use crate::atelier::Atelier;
use crate::erreurs::detail;
use crate::etat::Etat;
use crate::horloge::{date, millis, relue};
use crate::reglages::ecrire_reglages;
use crate::{versions, Regie};
use regie_formats::{Etape, EtatTravail, Evenement, GenreTravail, Id, NouvellesDites, Preferences, ReglagesOrdinateur, Reseau};
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Plus court, l'utilisateur l'attend devant l'écran.
const LONG: Duration = Duration::from_secs(30);
/// Travaux suivis, et travaux finis à dire : les plus anciens s'oublient.
const SUIVIS_MAX: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nouvelle {
    pub titre: String,
    pub texte: String,
}

struct Fini {
    genre: GenreTravail,
    video: Option<Id>,
    reussi: bool,
}

#[derive(Default)]
struct Suivis {
    en_route: VecDeque<(Id, Instant)>,
    finis: VecDeque<Fini>,
}

/// Les travaux entendus. Le reste se relit dans l'atelier et les réglages à chaque regard.
#[derive(Default)]
pub struct Nouvelles(Mutex<Suivis>);

/// Régie les lance d'elle-même, ou ils durent tant qu'une page reste ouverte : leur fin n'apprend rien.
fn muet(genre: GenreTravail) -> bool {
    matches!(genre, GenreTravail::Mesurer | GenreTravail::Metricool | GenreTravail::ConnexionMetricool | GenreTravail::Envoi)
}

fn pousser<T>(file: &mut VecDeque<T>, un: T) {
    if file.len() == SUIVIS_MAX {
        file.pop_front();
    }
    file.push_back(un);
}

impl Nouvelles {
    fn suivis(&self) -> MutexGuard<'_, Suivis> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// À appeler pour chaque annonce de Régie.
    pub fn entendre(&self, evenement: &Evenement) {
        self.entendre_a(evenement, Instant::now());
    }

    pub(crate) fn entendre_a(&self, evenement: &Evenement, maintenant: Instant) {
        let Evenement::Travail { travail } = evenement else { return };
        let mut suivis = self.suivis();
        let place = suivis.en_route.iter().position(|(id, _)| *id == travail.id);
        let reussi = match travail.etat {
            EtatTravail::EnAttente => return,
            EtatTravail::EnCours { .. } => {
                if place.is_none() {
                    pousser(&mut suivis.en_route, (travail.id.clone(), maintenant));
                }
                return;
            }
            EtatTravail::Fini { .. } => Some(true),
            EtatTravail::Echec { .. } => Some(false),
            // L'utilisateur l'a arrêté lui-même.
            EtatTravail::Arrete => None,
        };
        let debut = place.and_then(|p| suivis.en_route.remove(p)).map(|(_, debut)| debut);
        let (Some(reussi), Some(debut)) = (reussi, debut) else { return };
        if maintenant.duration_since(debut) >= LONG && !muet(travail.genre) {
            pousser(&mut suivis.finis, Fini { genre: travail.genre, video: travail.video.clone(), reussi });
        }
    }

    /// Ce qui s'est passé depuis le dernier regard. `muette` : l'utilisateur est devant Régie, il l'a vu ; rien ne s'en redira.
    pub fn prendre(&self, regie: &Regie, muette: bool) -> Vec<Nouvelle> {
        let finis = std::mem::take(&mut self.suivis().finis);
        let sortie = versions::sortie(regie).ok().flatten();
        // Régie fermée : plus rien à dire.
        let Ok(mut etat) = regie.etat() else { return Vec::new() };
        let mut dites = etat.reglages.nouvelles.clone();
        let mut vues = regarder(&etat, &mut dites);
        if sortie.is_some() && dites.version != sortie {
            vues.extend(sortie.iter().map(|numero| (etat.reglages.preferences.notifier_version, textes::version(numero))));
            dites.version = sortie;
        }
        if !noter(regie, &mut etat, dites, !vues.is_empty()) {
            vues.clear();
        }
        let atelier = etat.atelier.as_ref();
        vues.extend(finis.iter().map(|fini| (etat.reglages.preferences.notifier_travaux, textes::travail(fini.genre, atelier.and_then(|a| titre(a, &fini.video)), fini.reussi))));
        if muette {
            return Vec::new();
        }
        textes::resumer(vues.into_iter().filter_map(|(voulue, nouvelle)| voulue.then_some(nouvelle)).collect())
    }
}

fn titre<'a>(atelier: &'a Atelier, video: &Option<Id>) -> Option<&'a str> {
    atelier.video(video.as_ref()?).ok().map(|fiche| fiche.titre.as_str())
}

/// Les questions posées et les heures de sortie passées depuis `dites.regard`, qui avance. Chacune avec la préférence qui la permet.
fn regarder(etat: &Etat, dites: &mut NouvellesDites) -> Vec<(bool, Nouvelle)> {
    // Dans l'exemple, rien n'est vrai. Sans atelier ouvert, le regard attend : ce qui se passe d'ici là se dira.
    let Some(atelier) = etat.atelier.as_ref().filter(|_| etat.reglages.exemple.is_none()) else { return Vec::new() };
    // La seconde en cours n'est pas finie : une question posée juste après ce regard porterait la même date, et se perdrait.
    let jusqu_a = date(millis().saturating_sub(1000));
    // Absent, abîmé ou dans le futur : on part de maintenant, sans rien rattraper.
    let depuis = dites.regard.replace(jusqu_a.clone()).as_deref().and_then(relue).unwrap_or_else(|| jusqu_a.clone());
    let passee = |le: &str| relue(le).is_some_and(|le| le > depuis && le <= jusqu_a);
    let Preferences { notifier_questions, notifier_sorties, .. } = etat.reglages.preferences;
    let questions = crate::questions::lister(atelier).into_iter().filter(|q| q.attend() && passee(&q.creee_le));
    let mut vues: Vec<_> = questions.map(|q| (notifier_questions, textes::question(&q.texte, titre(atelier, &q.video)))).collect();
    for fiche in atelier.fiches.par_id.values().filter(|fiche| fiche.etape != Etape::Abandonnee) {
        let reseaux: Vec<Reseau> = fiche.sorties.iter().filter(|(_, s)| s.sortie_le.is_none() && s.prevue_le.as_deref().is_some_and(passee)).map(|(r, _)| *r).collect();
        if !reseaux.is_empty() {
            vues.push((notifier_sorties, textes::sortie(&fiche.titre, &reseaux)));
        }
    }
    vues
}

fn heure(dites: &NouvellesDites) -> Option<&str> {
    dites.regard.as_deref()?.get(..13)
}

/// Écrit avant d'être dit : coupée entre les deux, Régie se tait plutôt que de se répéter à chaque lancement. Faux : le disque a refusé.
fn noter(regie: &Regie, etat: &mut Etat, dites: NouvellesDites, du_neuf: bool) -> bool {
    let voulus = ReglagesOrdinateur { nouvelles: dites, ..etat.reglages.clone() };
    // Quand il ne se passe rien, une fois par heure suffit.
    if du_neuf || heure(&voulus.nouvelles) != heure(&etat.reglages.nouvelles) {
        if let Err(erreur) = ecrire_reglages(&regie.lieux.donnees, &voulus) {
            eprintln!("nouvelles non notées, donc pas dites : {:?} {:?}", erreur.code, detail());
            return false;
        }
    }
    etat.reglages = voulus;
    true
}
