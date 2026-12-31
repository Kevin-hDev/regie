//! Les sous-titres d'un montage, écrits d'après ce qu'on y entend : travail du registre. Le verrou n'est tenu que pour lire et
//! poser : pendant les minutes qu'il dure, le montage peut changer.
mod passages;

use super::garder::modifiables;
use super::prets::Situe;
use super::vue::Ouvert;
use crate::annonces::Annonces;
use crate::erreurs::refus;
use crate::etat::{diffuser, ouvrir, Etat};
use crate::fabriques::origine::Origine;
use crate::medias::Medias;
use crate::modele_ecoute::Modele;
use crate::paroles::{entendre, raccourcir};
use crate::pose::Avancee;
use crate::programmes::arrete;
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use passages::a_ecouter;
use regie_formats::{ChangementMontage, CodeErreur, Erreur, EtatFichier, Evenement, GenreTravail, GesteMontage, Id, Langue, Montage, Phrase, Travail};
use regie_langues::dit;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub(crate) struct Ecriture {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    annonces: Arc<Annonces>,
    medias: Arc<Medias>,
    modele: Arc<Modele>,
    video: Id,
    garder_corrigees: bool,
}

struct Prete {
    origine: Origine,
    langue: Option<Langue>,
    medias: Vec<AEcouter>,
}

struct AEcouter {
    media: Id,
    nom: String,
    situe: Situe,
    plages: Vec<Range<f64>>,
}

/// Ce qui a été dit dans ces plages d'un média, en temps de ce média.
struct Ecoute {
    media: Id,
    plages: Vec<Range<f64>>,
    phrases: Vec<Phrase>,
}

/// Le même travail est rendu à qui le redemande pendant qu'il tourne.
pub(crate) fn ecrire_les_sous_titres(regie: &Regie, video: Id, garder_corrigees: bool) -> Result<Travail, Erreur> {
    let ecriture = Ecriture::de(regie, video.clone(), garder_corrigees);
    ecriture.preparer()?;
    let cle = format!("sous-titres {video}");
    regie.travaux.lancer(GenreTravail::SousTitres, Some(video), Some(cle), move |suivi| ecriture.faire(suivi).map(|()| None))
}

impl Ecriture {
    pub(crate) fn de(regie: &Regie, video: Id, garder_corrigees: bool) -> Self {
        Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(&regie.medias), modele: Arc::clone(&regie.modele), video, garder_corrigees }
    }

    /// Tout ce qui le ferait échouer pour rien, avant des minutes de calcul.
    fn preparer(&self) -> Result<Prete, Erreur> {
        let programmes = &self.medias.programmes;
        programmes.whisper()?;
        self.modele.pret()?;
        programmes.ffmpeg()?;
        let (origine, langue, mut ouvert) = {
            let etat = &mut *ouvrir(&self.etat)?;
            let (sources, langue) = (etat.sources(), etat.reglages.preferences.langue_parlee);
            let atelier = etat.atelier(&self.donnees)?;
            let racine = sources.racine(&atelier.video(&self.video)?.source)?;
            let montage = modifiables(&atelier.racine, &self.video)?.ok_or_else(super::sans_montage)?;
            (Origine { atelier: atelier.racine.clone(), racine, video: self.video.clone() }, langue, Ouvert::new(atelier, montage, sources))
        };
        let mut plages = a_ecouter(&ouvert.montage);
        if plages.is_empty() {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Il n'y a rien à écouter dans ce montage : aucun plan n'a de son, et aucune voix n'y est posée.")));
        }
        ouvert.montage.medias.retain(|m| plages.contains_key(&m.id));
        let situations = ouvert.situations();
        let medias = ouvert.montage.medias.into_iter().zip(situations).map(|(media, situation)| {
            let situe = situation.map_err(|etat| match etat {
                EtatFichier::DansLeNuage => refus(CodeErreur::FichierIllisible, &dit!("« {} » est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.", media.nom)),
                _ => refus(CodeErreur::Introuvable, &dit!("Il manque « {} ». Retrouve-le dans le montage, puis recommence.", media.nom)),
            })?;
            Ok(AEcouter { plages: plages.remove(&media.id).unwrap_or_default(), media: media.id, nom: media.nom, situe })
        });
        Ok(Prete { origine, langue, medias: medias.collect::<Result<_, Erreur>>()? })
    }

    pub(crate) fn faire(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        // Le montage du moment où son tour arrive, pas celui de la demande.
        let Prete { origine, langue, medias } = self.preparer()?;
        let total_s: f64 = medias.iter().flat_map(|m| &m.plages).map(|p| p.end - p.start).sum();
        let mut fait_s = 0.0;
        let mut ecoutes = Vec::with_capacity(medias.len());
        for AEcouter { media, nom, situe: (chemin, trace), plages } in medias {
            let mut phrases = Vec::new();
            for plage in &plages {
                let de = fait_s / total_s;
                fait_s += plage.end - plage.start;
                phrases.extend(raccourcir(entendre(&self.medias, &self.modele, &chemin, plage, langue, Avancee { suivi, de, a: fait_s / total_s })?.phrases));
            }
            if chemin.metadata().map(|m| Trace::new(&m)).ok() != Some(trace) {
                return Err(refus(CodeErreur::ChangeAilleurs, &dit!("« {} » a changé pendant l'écoute. Recommence quand il est fini.", nom)));
            }
            ecoutes.push(Ecoute { media, plages, phrases });
        }
        suivi.noter("sous_titres_entendus", format!("{total_s:.1} s, {} sous-titres", ecoutes.iter().map(|e| e.phrases.len()).sum::<usize>()));
        self.poser(&origine, &ecoutes, suivi.arret)
    }

    /// Sur le montage du moment, en un seul geste.
    fn poser(&self, origine: &Origine, ecoutes: &[Ecoute], arret: &AtomicBool) -> Result<(), Erreur> {
        let pose = origine.rouvrir(&self.etat, &self.donnees, |atelier| {
            // Relu sous le verrou : l'annulation d'un lot, qui le tient aussi, ne passe pas entre les deux.
            if arret.load(Ordering::Relaxed) {
                return Err(arrete());
            }
            let montage = modifiables(&atelier.racine, &self.video)?.ok_or_else(super::sans_montage)?;
            // Un média retiré entre-temps n'a plus besoin de ses phrases.
            let restants = ecoutes.iter().filter(|e| montage.media(&e.media).is_some());
            let changements: Vec<_> = restants.map(|e| ChangementMontage::PoserPhrases { media: e.media.clone(), phrases: e.avec_celles_d_avant(&montage, self.garder_corrigees) }).collect();
            super::changer(atelier, &self.video, montage.revision, GesteMontage::SousTitres, false, &changements)
        });
        if pose.as_ref().is_ok_and(|p| p.action.is_some()) {
            self.annonces.dire(Evenement::Videos { videos: Some(vec![self.video.clone()]) });
        }
        diffuser(&self.etat, &self.annonces);
        pose.map(drop)
    }
}

impl Ecoute {
    /// Ce qui n'a pas été réécouté reste, et ce que l'utilisateur a corrigé s'il le demande : les neuves lui laissent la place.
    fn avec_celles_d_avant(&self, montage: &Montage, garder_corrigees: bool) -> Vec<Phrase> {
        let avant = montage.sous_titres.medias.iter().find(|m| m.media == self.media).map_or(&[][..], |m| &m.phrases);
        let reecoutee = |phrase: &Phrase| self.plages.iter().any(|plage| phrase.debut_s < plage.end && plage.start < phrase.fin_s);
        let gardees: Vec<&Phrase> = avant.iter().filter(|p| garder_corrigees && p.corrigee || !reecoutee(p)).collect();
        let libre = |neuve: &&Phrase| !gardees.iter().any(|g| neuve.debut_s < g.fin_s && g.debut_s < neuve.fin_s);
        self.phrases.iter().filter(libre).chain(gardees.iter().copied()).cloned().collect()
    }
}
