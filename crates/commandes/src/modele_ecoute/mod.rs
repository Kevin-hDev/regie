//! Le modèle qui écoute les paroles : un gros fichier, téléchargé ou choisi, qui ne prend son nom qu'une fois vérifié.
mod recevoir;

pub(crate) use recevoir::{choisir, telecharger};

use crate::annonces::Annonces;
use crate::ecriture;
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatModele, EtatTravail, Evenement, Fait, GenreTravail, ModeleEcoute, OutilEcoute, Travail};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Où prendre le modèle, et à quoi le reconnaître.
pub struct ModeleAttendu {
    /// Celui de son fichier.
    pub nom: String,
    pub octets: u64,
    /// SHA-256, en minuscules.
    pub empreinte: String,
    pub adresse: String,
    /// La page d'où il vient, pour qui veut savoir ce qu'il télécharge.
    pub source: String,
    pub licence: String,
}

/// Celui dont Régie se sert. L'empreinte est celle qu'annonce sa page : le changer, c'est changer les quatre premiers ensemble.
impl Default for ModeleAttendu {
    fn default() -> Self {
        Self {
            nom: "ggml-large-v3-turbo.bin".into(),
            octets: 1_624_555_275,
            empreinte: "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69".into(),
            adresse: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin".into(),
            source: "https://huggingface.co/ggerganov/whisper.cpp".into(),
            licence: "MIT".into(),
        }
    }
}

pub(crate) struct Modele {
    pub attendu: ModeleAttendu,
    dossier: PathBuf,
    medias: Arc<Medias>,
    annonces: Arc<Annonces>,
}

/// Lâché, il fait relire l'état du modèle aux écrans : quoi qu'il soit arrivé au travail, arrêt et échec compris.
struct ARelire(Arc<Annonces>);

impl Drop for ARelire {
    fn drop(&mut self) {
        self.0.dire(Evenement::OutilEcoute);
    }
}

/// Zéro : absent.
fn octets(fichier: &Path) -> u64 {
    fichier.metadata().ok().filter(|m| m.is_file()).map_or(0, |m| m.len())
}

impl Modele {
    pub(crate) fn new(attendu: ModeleAttendu, donnees: &Path, medias: Arc<Medias>, annonces: Arc<Annonces>) -> Self {
        Self { attendu, dossier: donnees.join("modeles"), medias, annonces }
    }

    fn fichier(&self, suite: &str) -> PathBuf {
        self.dossier.join(format!("{}{suite}", self.attendu.nom))
    }

    fn partiel(&self) -> PathBuf {
        self.fichier(".partiel")
    }

    /// À part du téléchargement commencé, qui peut encore servir si le fichier choisi n'est pas le bon.
    fn copie(&self) -> PathBuf {
        self.fichier(".copie")
    }

    /// Vérifié avant de prendre ce nom, il ne se relit plus : 1,6 Go à chaque ouverture. Sa taille dit s'il a été abîmé depuis.
    pub(crate) fn pret(&self) -> Result<PathBuf, Erreur> {
        let place = self.fichier("");
        (octets(&place) == self.attendu.octets).then_some(place).ok_or_else(|| refus(CodeErreur::Introuvable, "Il manque le modèle qui écoute. Télécharge-le dans Réglages, puis recommence."))
    }

    fn etat(&self) -> EtatModele {
        match octets(&self.partiel()) {
            _ if self.pret().is_ok() => EtatModele::Pret,
            commence if (1..=self.attendu.octets).contains(&commence) => EtatModele::Commence { octets: commence },
            _ => EtatModele::Absent,
        }
    }

    pub(crate) fn outil(&self) -> OutilEcoute {
        let ModeleAttendu { nom, octets, source, licence, .. } = &self.attendu;
        let modele = ModeleEcoute { nom: nom.clone(), octets: *octets, source: source.clone(), licence: licence.clone(), etat: self.etat() };
        OutilEcoute { programme: self.medias.programmes.whisper.is_some(), telechargeable: self.medias.programmes.curl.is_some(), modele }
    }
}

/// Un travail lancé entre le refus et l'effacement ne trouve plus son modèle, et le dit : rien de faux ne s'écrit.
pub(crate) fn effacer(regie: &Regie) -> Result<Fait, Erreur> {
    let s_en_sert = |t: &Travail| matches!(t.genre, GenreTravail::Ecoute | GenreTravail::Telechargement) && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. });
    if regie.travaux.liste().iter().any(s_en_sert) {
        return Err(refus(CodeErreur::Occupe, "Une écoute ou un téléchargement est en cours. Arrête-le, puis efface le modèle."));
    }
    let modele = &regie.modele;
    let _fin = ARelire(Arc::clone(&modele.annonces));
    [modele.fichier(""), modele.partiel(), modele.copie()].iter().try_for_each(|f| ecriture::effacer(f)).map_err(disque)?;
    Ok(Fait { action: None })
}
