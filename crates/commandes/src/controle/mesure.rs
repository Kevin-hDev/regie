//! La mesure d'une vidéo : un travail visible et arrêtable. À la fin, les erreurs qui y sont revenues sont notées.
use super::analyses::{Place, Sort};
use super::faits::{Faits, Vu};
use super::fichier::{absent, trouver};
use super::ouvrir::{Examen, Releve};
use super::revenues;
use crate::annonces::Annonces;
use crate::atelier::Atelier;
use crate::etat::{diffuser, Etat};
use crate::fabriques::origine::Origine;
use crate::historique::{noter_reperes, Changement};
use crate::horloge::nouvel_id;
use crate::lecons::noter_revenues;
use crate::medias::{Analyse, Medias};
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatTravail, Evenement, GenreTravail, Id, Travail};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct Mesure {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    annonces: Arc<Annonces>,
    medias: Arc<Medias>,
    origine: Origine,
    chemin: PathBuf,
    trace: Trace,
    place: Option<Place>,
}

/// L'utilisateur la redemande. Déjà en route : le même travail. Déjà faite : un travail fini.
pub(crate) fn analyser(regie: &Regie, video: Id) -> Result<Travail, Erreur> {
    let releve = Releve::en_cours(regie, &video)?;
    let (chemin, trace) = trouver(releve.examen()).map_err(absent)?;
    regie.analyses.oublier_l_echec(&Medias::cle_d_analyse(&chemin, trace));
    if let Some(travail) = lancer(regie, releve.examen(), chemin, trace)? {
        // Sans quoi les écrans la diraient encore arrêtée jusqu'à sa fin.
        regie.annonces.dire(Evenement::Videos { videos: Some(vec![video]) });
        return Ok(travail);
    }
    let en_route = |t: &Travail| t.genre == GenreTravail::Analyser && t.video.as_ref() == Some(&video) && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. });
    let en_route = regie.travaux.liste().into_iter().rfind(en_route);
    Ok(en_route.unwrap_or_else(|| Travail { id: nouvel_id(), genre: GenreTravail::Analyser, video: Some(video), etat: EtatTravail::Fini { adresse: None } }))
}

/// Rien si ce fichier est déjà mesuré, en train de l'être, ou si sa mesure a été arrêtée ou ratée.
pub(super) fn lancer(regie: &Regie, examen: Examen<'_>, chemin: PathBuf, trace: Trace) -> Result<Option<Travail>, Erreur> {
    let (medias, cle, video) = (&regie.medias, Medias::cle_d_analyse(&chemin, trace), examen.fiche.id.clone());
    let Some(racine) = examen.racine.filter(|_| regie.analyses.sort(medias, &cle).is_none()) else { return Ok(None) };
    medias.programmes.ffmpeg().and(medias.programmes.ffprobe())?;
    let Some(place) = regie.analyses.reserver(&cle) else { return Ok(None) };
    let origine = Origine { atelier: examen.regles.racine.clone(), racine: racine.to_owned(), video: video.clone() };
    let mesure = Mesure { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(medias), origine, chemin, trace, place: Some(place) };
    regie.travaux.lancer(GenreTravail::Analyser, Some(video), None, move |suivi| mesure.faire(suivi).map(|()| None)).map(Some)
}

impl Mesure {
    fn faire(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let mesuree = self.medias.analyser(&self.chemin, self.trace, suivi);
        let sort = match &mesuree {
            Ok(faite) => Sort::Faite(Arc::clone(faite)),
            Err(e) if e.code == CodeErreur::Arrete => Sort::Arretee,
            Err(_) => Sort::Ratee,
        };
        if let Some(place) = self.place.take() {
            place.conclure(sort);
        }
        let faite = mesuree?;
        let son = faite.son.map_or_else(|| "sans son".into(), |s| format!("{:.1} LUFS, {:.1} dB", s.lufs, s.crete_db));
        suivi.noter("video_mesuree", format!("{:.1} s, {son}, {} passages figés", faite.mesures.duree_s, faite.figes.len()));
        self.noter(faite)
    }

    /// Les erreurs revenues ne sont pas un geste : rien à annuler.
    fn noter(&self, faite: Arc<Analyse>) -> Result<(), Erreur> {
        let video = &self.origine.video;
        let releve = Releve::lire(&self.etat, &self.donnees, &self.medias.cache, video)?;
        // Une autre version est là depuis : elle aura sa propre mesure.
        if trouver(releve.examen()).ok() != Some((self.chemin.clone(), self.trace)) {
            return Ok(());
        }
        let revenues = revenues(&Faits::lire(releve.examen(), Vu::mesure(faite)));
        self.origine.rouvrir(&self.etat, &self.donnees, |atelier: &mut Atelier| {
            let mut fiche = atelier.video(video)?.clone();
            noter_revenues(&mut fiche, &atelier.fiche.lecons, revenues);
            if fiche == *atelier.video(video)? {
                return Ok(());
            }
            noter_reperes(atelier, vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])
        })
    }
}

impl Drop for Mesure {
    /// Quoi qu'il arrive, même arrêtée avant de commencer : les écrans montrent où elle en est.
    fn drop(&mut self) {
        drop(self.place.take());
        self.annonces.dire(Evenement::Videos { videos: Some(vec![self.origine.video.clone()]) });
        diffuser(&self.etat, &self.annonces);
    }
}
