//! La mesure d'une vidéo : un travail visible et arrêtable. À la fin, les erreurs qui y sont revenues sont notées.
use regie_langues::dit;
use super::analyses::{Place, Sort};
use super::faits::{Faits, Vu};
use super::fichier::{absent, trouver};
use super::ouvrir::{Examen, Releve};
use super::revenues;
use crate::annonces::Annonces;
use crate::atelier::Atelier;
use crate::erreurs::ranger_plus_tard;
use crate::etat::{diffuser, Etat};
use crate::fabriques::origine::Origine;
use crate::historique::{noter_reperes, Changement};
use crate::horloge::nouvel_id;
use crate::lecons::noter_revenues;
use crate::medias::{Analyse, Medias};
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatTravail, Evenement, GenreTravail, Id, Travail};
use std::path::{Path, PathBuf};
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
    Ok(en_route.unwrap_or_else(|| Travail { id: nouvel_id(), genre: GenreTravail::Analyser, video: Some(video), etat: EtatTravail::Fini { adresse: None }, copie: None }))
}

/// Rien si ce fichier est déjà mesuré, en train de l'être, ou si sa mesure a été arrêtée ou ratée.
pub(super) fn lancer(regie: &Regie, examen: Examen<'_>, chemin: PathBuf, trace: Trace) -> Result<Option<Travail>, Erreur> {
    let (medias, cle, video) = (&regie.medias, Medias::cle_d_analyse(&chemin, trace), examen.fiche.id.clone());
    let Some(origine) = origine(examen).filter(|_| regie.analyses.sort(medias, &cle, repere(&chemin).ok().as_ref()).is_none()) else { return Ok(None) };
    medias.programmes.ffmpeg().and(medias.programmes.ffprobe())?;
    let Some(place) = regie.analyses.reserver(&cle) else { return Ok(None) };
    let mesure = Mesure { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(medias), origine, chemin, trace, place: Some(place) };
    regie.travaux.lancer(GenreTravail::Analyser, Some(video), None, move |suivi| mesure.faire(suivi).map(|()| None)).map(Some)
}

fn origine(examen: Examen<'_>) -> Option<Origine> {
    Some(Origine { atelier: examen.regles.racine.clone(), racine: examen.racine?.to_owned(), video: examen.fiche.id.clone() })
}

/// Les erreurs revenues ne sont pas un geste : rien à annuler.
fn noter(etat: &Mutex<Etat>, donnees: &Path, origine: &Origine, revenues: Vec<Id>) -> Result<(), Erreur> {
    origine.rouvrir(etat, donnees, |atelier: &mut Atelier| {
        let mut fiche = atelier.video(&origine.video)?.clone();
        noter_revenues(&mut fiche, &atelier.fiche.lecons, revenues);
        if fiche == *atelier.video(&origine.video)? {
            return Ok(());
        }
        noter_reperes(atelier, vec![Changement::Fiche(origine.video.clone(), Some(Box::new(fiche)))])
    })
}

/// À l'ouverture d'une vidéo déjà mesurée : une erreur écrite, un compte ou un réglage changé depuis, et d'autres y reviennent.
pub(super) fn retrouver(regie: &Regie, examen: Examen<'_>, faits: &Faits<'_>) {
    if faits.vu.faite.is_none() {
        return;
    }
    let nouvelles: Vec<Id> = revenues(faits).into_iter().filter(|id| !examen.fiche.lecons_vues.contains(id)).collect();
    let Some(origine) = origine(examen).filter(|_| !nouvelles.is_empty()) else { return };
    let notees = noter(&regie.etat, &regie.lieux.donnees, &origine, nouvelles);
    if notees.is_ok() {
        regie.annonces.dire(Evenement::Videos { videos: Some(vec![origine.video]) });
    }
    // Une fiche qui ne s'écrit pas n'empêche pas de regarder la vidéo : la prochaine ouverture recommence.
    ranger_plus_tard(notees);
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
        let son = faite.son.map_or_else(|| dit!("sans son").into(), |s| format!("{:.1} LUFS, {:.1} dB", s.lufs, s.crete_db));
        suivi.noter("video_mesuree", format!("{:.1} s, {son}, {} passages figés", faite.mesures.duree_s, faite.figes.len()));
        self.relever(faite)
    }

    fn relever(&self, faite: Arc<Analyse>) -> Result<(), Erreur> {
        let releve = Releve::lire(&self.etat, &self.donnees, &self.medias.cache, &self.origine.video)?;
        // Une autre version est là depuis : elle aura sa propre mesure.
        if trouver(releve.examen()).ok() != Some((self.chemin.clone(), self.trace)) {
            return Ok(());
        }
        noter(&self.etat, &self.donnees, &self.origine, revenues(&Faits::lire(releve.examen(), Vu::mesure(faite))))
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
