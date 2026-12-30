//! Où va la vidéo exportée, et sous quel nom. Elle n'y paraît qu'entière et contrôlée ; la fiche est écrite avant.
use super::copie::{self, Voulue};
use super::srt;
use crate::annonces::Annonces;
use crate::atelier::Atelier;
use crate::erreurs::disque;
use crate::etat::{diffuser, Etat, Sources};
use crate::fabriques::origine::Origine;
use crate::fabriques::{ajouter_version, EnCours, Fabrication, Neuve, Terminaison, FINALE, SON_M4A, SON_WAV};
use crate::historique::{inscrire, Changement, Entree};
use crate::medias::Medias;
use crate::montages::a_remplacer;
use crate::noms::nettoyer;
use crate::pose::fiche::{a_cote, depart};
use crate::pose::SorteSon;
use crate::programmes::arrete;
use crate::travaux::Suivi;
use crate::reconnaitre::compose;
use crate::reperes::repere;
use crate::sources::noter_les_copies;
use crate::Regie;
use regie_formats::{ChoixMusique, Erreur, Evenement, Fabrique, Fiche, Id, Piece, Repere, Role};
use regie_langues::dit;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

pub(super) struct Livraison {
    etat: Arc<Mutex<Etat>>,
    donnees: PathBuf,
    annonces: Arc<Annonces>,
    pub medias: Arc<Medias>,
    pub origine: Origine,
    /// La vidéo dont la finale prend le dossier et le nom, celui que l'utilisateur a choisi : elle n'existe pas forcément.
    modele: String,
    /// La vraie vidéo de départ, s'il y en a une.
    depart: Option<String>,
    /// L'empreinte du montage à l'instant du clic : ce qui change ensuite rend la version « à refaire ».
    pub reglages: String,
    /// Ceux de la bibliothèque qu'on entend.
    pub sons: BTreeSet<Id>,
    /// Le dossier choisi pour l'export, qui en reçoit une copie.
    copie: Option<PathBuf>,
}

impl Livraison {
    pub(super) fn new(regie: &Regie, atelier: &Atelier, sources: &Sources, fiche: &Fiche, nom: &str, reglages: String, sons: BTreeSet<Id>) -> Result<Self, Erreur> {
        let origine = Origine { atelier: atelier.racine.clone(), racine: sources.racine(&fiche.source)?, video: fiche.id.clone() };
        let nom = format!("{}.mp4", nettoyer(nom));
        let modele = match a_cote(fiche, sources) {
            "" => nom,
            dossier => format!("{dossier}/{nom}"),
        };
        let depart = depart(fiche).map(str::to_owned);
        Ok(Self { etat: Arc::clone(&regie.etat), donnees: regie.lieux.donnees.clone(), annonces: Arc::clone(&regie.annonces), medias: Arc::clone(&regie.medias), origine, modele, depart, reglages, sons, copie: None })
    }

    fn fabrication<'f>(&'f self, ancienne: Option<&'f Fabrique>) -> Fabrication<'f> {
        Fabrication { racine: &self.origine.racine, depart: &self.modele, terminaison: FINALE, ancienne }
    }

    pub(super) fn dossier(&self) -> Result<PathBuf, Erreur> {
        self.fabrication(None).dossier()
    }

    pub(super) fn commencer(&self) -> Result<EnCours, Erreur> {
        self.fabrication(None).commencer()
    }

    pub(super) fn choisir(&mut self, regie: &Regie, dossier: Option<&str>) -> Result<(), Erreur> {
        let sans_choix = self.dossier()?;
        self.copie = dossier.map(|lieu| copie::choisie(regie, lieu, &sans_choix)).transpose()?.flatten();
        Ok(())
    }

    /// `deja` : ce que l'export écrit avant la copie.
    pub(super) fn verifier_la_place_de_la_copie(&self, octets: u64, deja: &[(&std::path::Path, u64)]) -> Result<(), Erreur> {
        let Some(dossier) = &self.copie else { return Ok(()) };
        copie::verifier_la_place(dossier, &self.dossier()?, octets, deja)
    }

    fn copier(&self, fait: &std::path::Path, terminaison: Terminaison, sous_titres: Option<&str>, suivi: &Suivi<'_>) {
        let Some(dossier) = &self.copie else { return };
        // Notée dans les projets suivis qui la contiennent : leur relecture ne la prendra pas pour une vidéo de plus.
        let noter = |places: &[(&std::path::Path, u64)]| {
            let sources = crate::etat::ouvrir(&self.etat)?.sources();
            // Hors de tout projet, rien à noter : la copie ne dépend pas de l'atelier.
            if !sources.contiennent(places) {
                return Ok(());
            }
            self.origine.rouvrir(&self.etat, &self.donnees, |atelier| noter_les_copies(atelier, &sources, places))
        };
        let nom = self.modele.rsplit('/').next().unwrap_or(&self.modele);
        let mut copie = copie::copier(dossier, &Voulue { donnees: &self.donnees, fait, nom, terminaison, sous_titres }, suivi.arret, &noter);
        // « Montrer dans le Finder » n'ouvre que ce que l'utilisateur a désigné : la copie en fait partie.
        if let Some(lieu) = &mut copie.lieu {
            match crate::etat::ouvrir(&self.etat).and_then(|mut etat| etat.autorisations.ajouter(&[PathBuf::from(&*lieu)])) {
                Ok(mut rendus) => *lieu = rendus.pop().unwrap_or_default(),
                Err(panne) => suivi.noter("copie_non_montrable", format!("{:?}", panne.code)),
            }
        }
        // Avec la sorte de la panne du disque, jamais le message du système.
        let detail = crate::erreurs::detail().map_or(String::new(), |sorte| format!(" {sorte:?}"));
        suivi.noter("copie_export", if copie.panne.is_some() { format!("ratee{detail}") } else { "faite".into() });
        suivi.copie(copie);
    }

    /// `sous_titres` : le texte du `.srt` à poser ensuite à côté d'elle, sous le nom qu'elle a pu prendre. Sans lui, celui d'avant part.
    pub(super) fn installer(&self, en_cours: EnCours, empreinte: String, sous_titres: Option<String>, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let arret = suivi.arret;
        let repere = repere(en_cours.chemin()).map_err(disque)?;
        let sources = crate::etat::ouvrir(&self.etat)?.sources();
        let ancienne = self.origine.rouvrir(&self.etat, &self.donnees, |atelier| Ok(self.remplacable(atelier, &sources)))?;
        let neuve = Neuve { empreinte, depart: self.depart.clone(), reglages: self.reglages.clone(), element: None };
        let mut notee = false;
        let installee = self.fabrication(ancienne.as_ref()).installer(en_cours, neuve, &self.medias.cache, arret, |mut fabrique| {
            if let Some(texte) = &sous_titres {
                ajouter_version(&mut fabrique.sous_titres, crate::reperes::empreinte(texte.as_bytes()));
            }
            self.origine.rouvrir(&self.etat, &self.donnees, |atelier| {
                // Relu sous le verrou : l'annulation d'un lot, qui le tient aussi, ne passe pas entre les deux.
                if arret.load(Ordering::Relaxed) { Err(arrete()) } else { self.noter(atelier, fabrique, &repere) }
            })?;
            notee = true;
            Ok(())
        });
        // Même si le fichier n'a pas pu prendre sa place : la fiche, elle, a changé.
        if notee {
            self.annonces.dire(Evenement::Videos { videos: Some(vec![self.origine.video.clone()]) });
        }
        diffuser(&self.etat, &self.annonces);
        let finale = installee?;
        let video = self.origine.racine.join(&finale.chemin);
        let pose = match &sous_titres {
            Some(texte) => srt::poser(&video, texte, &finale.sous_titres),
            None => srt::retirer(&video, &finale.sous_titres),
        };
        // L'export raté ne laisse pas de copie que rien ne nommerait.
        pose?;
        self.copier(&video, FINALE, sous_titres.as_deref(), suivi);
        Ok(())
    }

    /// Le son seul, sous un nom libre. La fiche n'en garde rien : l'exporter ne finit pas la vidéo. Rend sa place.
    pub(super) fn installer_le_son(&self, en_cours: EnCours, empreinte: String, sorte: SorteSon, suivi: &Suivi<'_>) -> Result<PathBuf, Erreur> {
        let arret = suivi.arret;
        let terminaison = match sorte {
            SorteSon::M4a => SON_M4A,
            SorteSon::Wav => SON_WAV,
        };
        let neuve = Neuve { empreinte, depart: self.depart.clone(), reglages: self.reglages.clone(), element: None };
        let pose = Fabrication { terminaison, ..self.fabrication(None) }.installer(en_cours, neuve, &self.medias.cache, arret, |_| {
            if arret.load(Ordering::Relaxed) { Err(arrete()) } else { Ok(()) }
        })?;
        self.annonces.dire(Evenement::Videos { videos: Some(vec![self.origine.video.clone()]) });
        diffuser(&self.etat, &self.annonces);
        let son = self.origine.racine.join(pose.chemin);
        self.copier(&son, terminaison, None, suivi);
        Ok(son)
    }

    /// La version d'avant, si elle porte le nom demandé et qu'aucun montage ne la lit. Sinon la neuve prend un numéro.
    fn remplacable(&self, atelier: &Atelier, sources: &Sources) -> Option<Fabrique> {
        let ancienne = atelier.video(&self.origine.video).ok()?.fabriques.get(&Role::Finale)?.clone();
        let tige = |chemin: &str| compose(chemin.rsplit_once('.').map_or(chemin, |(tige, _)| tige)).into_owned();
        let rang = tige(&ancienne.chemin).strip_prefix(&tige(&self.modele))?.strip_prefix("-finale")?.to_owned();
        if !rang.is_empty() && !rang.strip_prefix('-').is_some_and(|n| n.bytes().all(|o| o.is_ascii_digit())) {
            return None;
        }
        a_remplacer(atelier, sources, &self.origine.racine, ancienne)
    }

    fn noter(&self, atelier: &mut Atelier, fabrique: Fabrique, repere: &Repere) -> Result<(), Erreur> {
        let mut fiche = atelier.video(&self.origine.video)?.clone();
        let choisie = fiche.pieces.remove(&Role::Finale).filter(|p| p.choisi);
        let la_meme = choisie.as_ref().is_some_and(|p| compose(&p.chemin) == compose(&fabrique.chemin));
        fiche.pieces.insert(Role::Finale, Piece { chemin: fabrique.chemin.clone(), repere: repere.clone(), choisi: la_meme });
        fiche.ecartes.remove(&Role::Finale);
        fiche.fabriques.insert(Role::Finale, fabrique);
        (fiche.musique.choix, fiche.musique.deja) = (ChoixMusique::DejaDedans, self.sons.clone());
        let entree = Entree::nouvelle(dit!("Vidéo exportée"), Some(fiche.id.clone()), Vec::new());
        inscrire(atelier, entree, vec![Changement::Fiche(fiche.id.clone(), Some(Box::new(fiche)))]).map(drop)
    }
}
