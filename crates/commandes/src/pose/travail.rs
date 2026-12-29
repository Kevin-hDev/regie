//! La pose, travail du registre : elle prépare, fabrique, puis écrit la fiche et le fichier. Le verrou n'est tenu que pour lire
//! et écrire la fiche, relue à chaque fois : elle a pu changer pendant les minutes que dure une pose.
use regie_langues::dit;
use super::preparer::{preparer, Prete};
use super::{poser, Demande};
use crate::annonces::Annonces;
use crate::atelier::Atelier;
use crate::erreurs::{disque, refus};
use crate::etat::{diffuser, ouvrir, Etat};
use crate::fabriques::{EnCours, Fabrication, Neuve, FINALE, FINALE_SON};
use crate::historique::{inscrire, Changement, Entree};
use crate::medias::Medias;
use crate::montages::a_remplacer;
use crate::programmes::arrete;
use crate::reconnaitre::{compose, genre};
use crate::reperes::repere;
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Evenement, Fabrique, Genre, GenreTravail, Id, Piece, Repere, Role, Travail};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub(crate) struct Pose {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    annonces: Arc<Annonces>,
    medias: Arc<Medias>,
    video: Id,
}

/// Le même travail est rendu à qui le redemande pendant qu'il tourne.
pub(crate) fn lancer(regie: &Regie, video: Id) -> Result<Travail, Erreur> {
    let pose = Pose::de(regie, video.clone());
    pose.preparer()?;
    pose.medias.programmes.ffmpeg().and(pose.medias.programmes.ffprobe())?;
    let cle = format!("pose {video}");
    regie.travaux.lancer(GenreTravail::PoserMusique, Some(video), Some(cle), move |suivi| pose.faire(suivi).map(|()| None))
}

fn fabrication<'f>(prete: &'f Prete, ancienne: Option<&'f Fabrique>) -> Fabrication<'f> {
    let terminaison = if genre(Path::new(&prete.depart)) == Genre::Son { FINALE_SON } else { FINALE };
    Fabrication { racine: &prete.origine.racine, depart: &prete.depart, terminaison, ancienne }
}

impl Pose {
    pub(crate) fn de(regie: &Regie, video: Id) -> Self {
        Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(&regie.medias), video }
    }

    fn preparer(&self) -> Result<Prete, Erreur> {
        preparer(&self.etat, &self.donnees, &self.medias.cache, &self.video)
    }

    fn faire(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        // Les réglages du moment où son tour arrive, pas ceux de la demande.
        let prete = self.preparer()?;
        let en_cours = fabrication(&prete, None).commencer()?;
        let demande = Demande { depart: &prete.chemin, pistes: &prete.pistes, morceaux: &prete.morceaux, parle: &[], provisoires: &self.medias.cache.dossier, sortie: en_cours.chemin() };
        let posee = poser(&self.medias.programmes, &demande, suivi)?;
        suivi.noter("musique_mesuree", format!("{:.1} s, {:.1} LUFS, {:.1} dB", posee.duree_s, posee.lufs, posee.crete_db));
        self.installer(&prete, en_cours, posee.empreinte, suivi.arret)
    }

    fn installer(&self, prete: &Prete, en_cours: EnCours, empreinte: String, arret: &AtomicBool) -> Result<(), Erreur> {
        // `poser` surveille le sien depuis qu'elle a commencé ; ici, depuis que ses réglages ont été relevés.
        if prete.chemin.metadata().map(|m| Trace::new(&m)).ok() != Some(prete.trace) {
            return Err(refus(CodeErreur::ChangeAilleurs, dit!("Cette vidéo a changé pendant la pose de la musique. Recommence quand elle est finie.")));
        }
        let repere = repere(en_cours.chemin()).map_err(disque)?;
        let sources = ouvrir(&self.etat)?.sources();
        let ancienne = prete.origine.rouvrir(&self.etat, &self.donnees, |atelier| {
            Ok(atelier.video(&self.video)?.fabriques.get(&Role::Finale).cloned().and_then(|a| a_remplacer(atelier, &sources, &prete.origine.racine, a)))
        })?;
        let neuve = Neuve { empreinte, depart: Some(prete.depart.clone()), reglages: prete.reglages.clone(), element: None };
        let mut notee = false;
        let installee = fabrication(prete, ancienne.as_ref()).installer(en_cours, neuve, &self.medias.cache, arret, |fabrique| {
            prete.origine.rouvrir(&self.etat, &self.donnees, |atelier| {
                // Relu sous le verrou : l'annulation d'un lot, qui le tient aussi, ne passe pas entre les deux.
                if arret.load(Ordering::Relaxed) { Err(arrete()) } else { self.noter(atelier, prete, fabrique, &repere) }
            })?;
            notee = true;
            Ok(())
        });
        // Même si le fichier n'a pas pu prendre sa place : la fiche, elle, a changé.
        if notee {
            self.annonces.dire(Evenement::Videos { videos: Some(vec![self.video.clone()]) });
        }
        diffuser(&self.etat, &self.annonces);
        installee.map(drop)
    }

    fn noter(&self, atelier: &mut Atelier, prete: &Prete, fabrique: Fabrique, repere: &Repere) -> Result<(), Erreur> {
        let mut fiche = atelier.video(&self.video)?.clone();
        let choisie = fiche.pieces.remove(&Role::Finale).filter(|p| p.choisi);
        let la_meme = choisie.as_ref().is_some_and(|p| compose(&p.chemin) == compose(&fabrique.chemin));
        fiche.pieces.insert(Role::Finale, Piece { chemin: fabrique.chemin.clone(), repere: repere.clone(), choisi: la_meme });
        fiche.ecartes.remove(&Role::Finale);
        if let Some(depart) = fiche.pieces.get_mut(&Role::Regarder).filter(|p| p.chemin == prete.depart) {
            depart.repere = prete.repere.clone();
        }
        fiche.fabriques.insert(Role::Finale, fabrique);
        let quoi = if choisie.is_some() { dit!("Musique posée à la place de ta version finale") } else { dit!("Musique posée") };
        // Rien ne s'inscrit quand aucun choix de l'utilisateur ne change : une pose ne s'annule pas, elle se refait.
        inscrire(atelier, Entree::nouvelle(quoi, Some(self.video.clone()), Vec::new()), vec![Changement::Fiche(self.video.clone(), Some(Box::new(fiche)))]).map(drop)
    }
}

#[cfg(test)]
impl Pose {
    /// La fin d'une pose, avec ce contenu pour version finale. Sur le fil de l'essai : les coupures d'essai ne valent que sur le leur.
    pub(crate) fn finir_avec(&self, contenu: &str) -> Result<(), Erreur> {
        self.finir_apres(contenu, || {})
    }

    /// `pendant` : ce qui arrive une fois les réglages relevés.
    pub(crate) fn finir_apres(&self, contenu: &str, pendant: impl FnOnce()) -> Result<(), Erreur> {
        let prete = self.preparer()?;
        let en_cours = fabrication(&prete, None).commencer()?;
        std::fs::write(en_cours.chemin(), contenu).map_err(disque)?;
        pendant();
        self.installer(&prete, en_cours, crate::reperes::empreinte(contenu.as_bytes()), &AtomicBool::new(false))
    }
}
