//! L'écoute, travail du registre : une à la fois sur l'ordinateur, et une seule par vidéo. Le verrou n'est tenu que pour lire et
//! écrire : pendant les minutes qu'elle dure, tout peut changer.
use regie_langues::dit;
use super::entendre::entendre;
use super::garder::{chemin, modifiables, Geste};
use super::lire::Entendu;
use crate::annonces::Annonces;
use crate::atelier::Atelier;
use crate::chemins::poids;
use crate::controle::{absent, ouvrir_le_fichier};
use crate::erreurs::{disque, refus};
use crate::etat::{diffuser, ouvrir, Etat};
use crate::fabriques::origine::Origine;
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::maintenant;
use crate::medias::{mesurer, Demande, Medias, illisible};
use crate::modele_ecoute::Modele;
use crate::pose::{fiche::depart, Avancee};
use crate::programmes::arrete;
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::INSTANT_MAX_S;
use regie_formats::{CodeErreur, Erreur, EtatFichier, Evenement, GenreTravail, Id, Langue, Mesures, Paroles, Travail, VERSION_PAROLES};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Où sont les paroles d'une vidéo, et le fichier où elle parle : le sien, sans la musique posée par Régie.
pub(super) struct Lieux {
    pub atelier: PathBuf,
    racine: Option<PathBuf>,
    pub fichier: Result<(PathBuf, Trace), EtatFichier>,
}

pub(super) fn situer(etat: &Mutex<Etat>, donnees: &Path, video: &Id) -> Result<Lieux, Erreur> {
    let (atelier, fiche, sources) = {
        let mut etat = ouvrir(etat)?;
        let sources = etat.sources();
        let atelier = etat.atelier(donnees)?;
        (atelier.racine.clone(), atelier.video(video)?.clone(), sources)
    };
    let racine = sources.racine(&fiche.source).ok();
    let fichier = ouvrir_le_fichier(racine.as_deref(), depart(&fiche));
    Ok(Lieux { atelier, racine, fichier })
}

fn sans_son() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Cette vidéo n'a pas de son : il n'y a rien à écouter."))
}

pub(super) fn muette(mesures: &Mesures) -> bool {
    mesures.codec_son.is_none()
}

pub(crate) struct Ecoute {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    annonces: Arc<Annonces>,
    medias: Arc<Medias>,
    modele: Arc<Modele>,
    video: Id,
    langue: Option<Langue>,
}

struct Prete {
    origine: Origine,
    chemin: PathBuf,
    trace: Trace,
}

/// Le même travail est rendu à qui la redemande pendant qu'elle tourne.
pub(crate) fn ecouter(regie: &Regie, video: Id, langue: Option<Langue>) -> Result<Travail, Erreur> {
    let ecoute = Ecoute::de(regie, video.clone(), langue);
    let prete = ecoute.preparer()?;
    let connu = regie.medias.connaitre(vec![Demande { chemin: prete.chemin, trace: prete.trace, video: Some(video.clone()), affiche: false }]).pop().unwrap_or_default();
    if connu.en_ecriture {
        return Err(refus(CodeErreur::ChangeAilleurs, dit!("Cette vidéo est encore en train de s'écrire. Recommence quand son export est fini.")));
    }
    if connu.mesures.as_ref().is_some_and(muette) {
        return Err(sans_son());
    }
    let cle = format!("ecoute {video}");
    regie.travaux.lancer(GenreTravail::Ecoute, Some(video), Some(cle), move |suivi| ecoute.faire(suivi).map(|()| None))
}

impl Ecoute {
    pub(crate) fn de(regie: &Regie, video: Id, langue: Option<Langue>) -> Self {
        Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(&regie.medias), modele: Arc::clone(&regie.modele), video, langue }
    }

    /// Tout ce qui la ferait échouer pour rien, avant des minutes de calcul.
    fn preparer(&self) -> Result<Prete, Erreur> {
        let programmes = &self.medias.programmes;
        programmes.whisper()?;
        self.modele.pret()?;
        programmes.ffmpeg().and(programmes.ffprobe())?;
        let lieux = situer(&self.etat, &self.donnees, &self.video)?;
        modifiables(&lieux.atelier, &self.video)?;
        let (chemin, trace) = lieux.fichier.map_err(absent)?;
        let racine = lieux.racine.ok_or_else(|| absent(EtatFichier::SourceAbsente))?;
        Ok(Prete { origine: Origine { atelier: lieux.atelier, racine, video: self.video.clone() }, chemin, trace })
    }

    fn faire(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        // Les fichiers du moment où son tour arrive, pas ceux de la demande.
        let prete = self.preparer()?;
        let mesures = mesurer(&self.medias.programmes, &prete.chemin, suivi.arret).map_err(|e| e.dire(illisible()))?;
        if muette(&mesures) {
            return Err(sans_son());
        }
        let duree_s = mesures.duree_s.min(INSTANT_MAX_S);
        let entendu = entendre(&self.medias, &self.modele, &prete.chemin, &(0.0..duree_s), self.langue, Avancee { suivi, de: 0.0, a: 1.0 })?;
        suivi.noter("paroles_entendues", format!("{duree_s:.1} s, {} phrases", entendu.phrases.len()));
        self.finir(&prete, entendu, suivi.arret)
    }

    fn finir(&self, prete: &Prete, entendu: Entendu, arret: &AtomicBool) -> Result<(), Erreur> {
        let repere = repere(&prete.chemin).map_err(disque)?;
        // Après l'avoir relu : c'est bien le fichier écouté.
        if prete.chemin.metadata().map(|m| Trace::new(&m)).ok() != Some(prete.trace) {
            return Err(refus(CodeErreur::ChangeAilleurs, dit!("Cette vidéo a changé pendant l'écoute. Recommence quand elle est finie.")));
        }
        let Entendu { phrases, langue } = entendu;
        let paroles = Paroles { version: VERSION_PAROLES, revision: 0, video: self.video.clone(), repere, langue, modele: self.modele.attendu.nom.clone(), ecoutees_le: maintenant(), phrases };
        let ecrites = prete.origine.rouvrir(&self.etat, &self.donnees, |atelier| {
            // Relu sous le verrou : l'annulation d'un lot, qui le tient aussi, ne passe pas entre les deux.
            if arret.load(Ordering::Relaxed) { Err(arrete()) } else { self.ecrire(atelier, paroles) }
        });
        if ecrites.is_ok() {
            self.annonces.dire(Evenement::Videos { videos: Some(vec![self.video.clone()]) });
        }
        diffuser(&self.etat, &self.annonces);
        ecrites
    }

    fn ecrire(&self, atelier: &mut Atelier, paroles: Paroles) -> Result<(), Erreur> {
        let quoi = if poids(&atelier.racine, &chemin(&self.video)).is_some() { dit!("Paroles réécoutées") } else { dit!("Paroles écoutées") };
        inscrire(atelier, Entree::nouvelle(quoi, Some(self.video.clone()), Vec::new()), vec![Changement::Paroles(self.video.clone(), Geste::Tout(Some(Box::new(paroles))))]).map(drop)
    }
}

#[cfg(all(test, unix))]
impl Ecoute {
    /// La fin d'une écoute qui a entendu ceci. Sur le fil de l'essai : les coupures d'essai ne valent que sur le leur.
    pub(crate) fn finir_avec(&self, entendu: Entendu) -> Result<(), Erreur> {
        self.finir(&self.preparer()?, entendu, &AtomicBool::new(false))
    }
}
