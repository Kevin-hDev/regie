//! La relecture que personne ne demande : à l'ouverture, au retour dans la fenêtre, avant de relier Metricool, quand une IA demande
//! ce qui attend. Sans elle, une vidéo rangée ailleurs reste sans ses fichiers jusqu'à ce que l'utilisateur pense à « Relire maintenant ».
use super::relire::tout;
use super::sons;
use crate::horloge::nouvel_id;
use crate::journal::Ligne;
use crate::{etat, Regie};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const REPOS: Duration = Duration::from_secs(5);
/// Un grand dossier, long à lire, se relit moins souvent : jamais plus d'un vingtième du temps.
const PART: u32 = 20;

/// Quand la dernière a fini, et le temps qu'elle a pris.
#[derive(Default)]
pub(crate) struct Relecture(Mutex<Option<(Instant, Duration)>>);

#[cfg(test)]
impl Relecture {
    pub(crate) fn oublier(&self) {
        *self.0.lock().unwrap() = None;
    }
}

/// Un dossier est revenu, par une annulation ou un retour à une sauvegarde, et rien ne le lit. Avant la première lecture : non, elle vient.
pub(crate) fn un_dossier_attend(regie: &Regie) -> bool {
    regie.relecture.0.try_lock().is_ok_and(|derniere| derniere.is_some()) && a_lire(regie)
}

fn a_lire(regie: &Regie) -> bool {
    regie.etat().and_then(|mut etat| sons::a_lire(&mut etat, &regie.lieux.donnees)).is_ok_and(|sources| !sources.is_empty())
}

/// Un échec ne va qu'au journal : personne n'attend de réponse, et « Relire maintenant » dira pourquoi.
pub(crate) fn relire_seule(regie: &Regie) {
    // Pris avant `etat`. Une seconde demande attend la première, puis voit qu'elle vient d'être faite.
    let mut derniere = regie.relecture.0.lock().unwrap_or_else(|e| e.into_inner());
    if derniere.is_some_and(|(le, duree)| le.elapsed() < REPOS.max(duree * PART)) && !a_lire(regie) {
        return;
    }
    let debut = Instant::now();
    let lue = tout(regie, true).or_else(|refusee| {
        sons::renoncer(&mut *regie.etat()?, &regie.lieux.donnees)?;
        Err(refusee)
    });
    if let Err(refusee) = lue {
        regie.journal.noter(Ligne { op: &nouvel_id(), evenement: "relecture_refusee", action: None, detail: Some(format!("{:?}", refusee.code)) });
    }
    *derniere = Some((Instant::now(), debut.elapsed()));
    etat::diffuser(&regie.etat, &regie.annonces);
}
