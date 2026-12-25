//! Faire venir le modèle, du réseau ou d'un fichier de l'utilisateur. Un seul à la fois : ils partagent la même clé.
use super::{octets, ARelire, Modele};
use crate::ecriture::{effacer, jusqu_au_disque, pas, retirer_temporaire};
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::fabriques::empreinte;
use crate::horloge::nouvel_id;
use crate::pose::place;
use crate::programmes::{arrete, curl_absent, executer_en_guettant, Echec};
use crate::sources::{dupliquer, Depart, Ecart};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatTravail, Evenement, GenreTravail, Travail};
use std::fs::{self, File};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const CLE: &str = "modele";
/// `--disable` ne vaut qu'en premier : le `.curlrc` de l'utilisateur pourrait changer tout le reste. Jamais autre chose que
/// `https`, même après un renvoi. Moins de 1 000 octets par seconde pendant une minute : la connexion est perdue.
const REGLES: [&str; 17] = ["--disable", "--proto", "=https", "--proto-redir", "=https", "--location", "--continue-at", "-", "--fail", "--silent", "--show-error", "--connect-timeout", "30", "--speed-limit", "1000", "--speed-time", "60"];
/// Une très mauvaise connexion y arrive ; arrêté là, il se reprend.
const DUREE_MAX: Duration = Duration::from_secs(24 * 3600);
const INTERROMPU: &str = "Le téléchargement s'est arrêté. Vérifie ta connexion, puis relance-le.";
const MAL_RECU: &str = "Le fichier reçu n'est pas le bon, Régie l'a effacé. Relance le téléchargement.";
const PAS_LE_MODELE: &str = "Ce fichier n'est pas le modèle attendu. Choisis ggml-large-v3-turbo.bin, ou télécharge-le.";

pub(crate) fn telecharger(regie: &Regie) -> Result<Travail, Erreur> {
    let modele = &regie.modele;
    if modele.pret().is_ok() {
        return Ok(Travail { id: nouvel_id(), genre: GenreTravail::Telechargement, video: None, etat: EtatTravail::Fini { adresse: None } });
    }
    if octets(&modele.partiel()) != modele.attendu.octets {
        modele.medias.programmes.curl()?;
    }
    modele.verifier_la_place(octets(&modele.partiel()) + octets(&modele.copie()))?;
    lancer(regie, Modele::telecharger)
}

pub(crate) fn choisir(regie: &Regie, lieu: &str) -> Result<Travail, Erreur> {
    let chemin = regie.etat()?.autorisations.exiger(lieu)?;
    let depart = Depart::lire(chemin).map_err(|ecart| match ecart {
        Ecart::Absent => fichier_introuvable(),
        Ecart::PasUnFichier => refus(CodeErreur::DemandeInvalide, PAS_LE_MODELE),
        Ecart::EnLigne => refus(CodeErreur::FichierIllisible, "Ce fichier est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence."),
    })?;
    if depart.trace.octets != regie.modele.attendu.octets {
        return Err(refus(CodeErreur::DemandeInvalide, PAS_LE_MODELE));
    }
    regie.modele.verifier_la_place(octets(&regie.modele.copie()))?;
    lancer(regie, move |modele, suivi| modele.copier(&depart, suivi))
}

fn lancer(regie: &Regie, faire: impl FnOnce(&Modele, &Suivi<'_>) -> Result<(), Erreur> + Send + 'static) -> Result<Travail, Erreur> {
    let modele = Arc::clone(&regie.modele);
    let fin = ARelire(Arc::clone(&modele.annonces));
    regie.travaux.lancer(GenreTravail::Telechargement, None, Some(CLE.into()), move |suivi| {
        let _fin = fin;
        faire(&modele, suivi).map(|()| None)
    })
}

impl Modele {
    /// `deja` : ce qui est déjà sur le disque, le reste d'une copie coupée compris. Il s'efface dès le départ du travail.
    fn verifier_la_place(&self, deja: u64) -> Result<(), Erreur> {
        fs::create_dir_all(&self.dossier).map_err(disque)?;
        place::verifier(&[(&self.dossier, self.attendu.octets.saturating_sub(deja))])
    }

    fn telecharger(&self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        // Celui qu'on vient d'arrêter a pu finir quand même.
        if self.pret().is_ok() {
            return Ok(());
        }
        effacer(&self.copie()).map_err(disque)?;
        let partiel = self.partiel();
        if octets(&partiel) > self.attendu.octets {
            effacer(&partiel).map_err(disque)?;
        }
        // Complet, le redemander serait refusé : il n'en reste rien à envoyer.
        if octets(&partiel) < self.attendu.octets {
            self.recevoir(&partiel, suivi)?;
        }
        self.installer(&partiel, MAL_RECU, suivi)
    }

    fn recevoir(&self, partiel: &Path, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let mut commande = self.medias.programmes.curl()?;
        // Le nom seul, depuis son dossier : sous Windows, un accent dans le nom du compte se perdrait en route.
        commande.current_dir(&self.dossier).args(REGLES).args(["--max-filesize", &self.attendu.octets.to_string(), "--output"]).arg(partiel.file_name().unwrap_or_default());
        commande.args(["--url", &self.attendu.adresse]);
        let mut commence = octets(partiel) > 0;
        let recu = executer_en_guettant(commande, DUREE_MAX, suivi.arret, &mut |_| {
            let la = octets(partiel);
            if la > 0 && !commence {
                commence = true;
                self.annonces.dire(Evenement::OutilEcoute);
            }
            suivi.avancer(la as f64 / self.attendu.octets as f64);
            // Le serveur en envoie trop : la vérification le dira.
            if la > self.attendu.octets { Err(Echec::Refuse) } else { Ok(()) }
        });
        match recu {
            Err(Echec::Arrete) => Err(arrete()),
            Err(Echec::Absent) => Err(curl_absent()),
            Err(Echec::Disque(panne)) => Err(disque(panne)),
            Err(Echec::Refuse | Echec::TropLong) if octets(partiel) <= self.attendu.octets => {
                self.verifier_la_place(octets(partiel))?;
                Err(refus(CodeErreur::SourceAbsente, INTERROMPU))
            }
            _ => Ok(()),
        }
    }

    fn copier(&self, depart: &Depart, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let copie = self.copie();
        // Le reste d'une copie coupée par un arrêt brutal.
        effacer(&copie).map_err(disque)?;
        let mut lus = 0;
        let posee = dupliquer(depart, &copie, |morceau| {
            lus += morceau.len() as u64;
            suivi.avancer(lus as f64 / self.attendu.octets as f64);
            suivi.continuer()
        });
        let posee = posee.and_then(|()| self.installer(&copie, PAS_LE_MODELE, suivi));
        if posee.is_err() {
            retirer_temporaire(&copie);
        }
        posee
    }

    /// Taille, empreinte, puis son nom. `phrase` : ce qu'on dit d'un fichier qui n'est pas le bon, et qui s'efface.
    fn installer(&self, recu: &Path, phrase: &str, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let bon = octets(recu) == self.attendu.octets && empreinte(recu, suivi.arret).map_err(|e| e.dire(phrase))? == self.attendu.empreinte;
        if !bon {
            effacer(recu).map_err(disque)?;
            return Err(refus(CodeErreur::FichierIllisible, phrase));
        }
        // Jusqu'au disque : sous son nom, plus personne ne le revérifie.
        File::options().write(true).open(recu).and_then(|f| jusqu_au_disque(&f)).and_then(|()| pas()).and_then(|()| fs::rename(recu, self.fichier(""))).map_err(disque)?;
        // Ce que l'autre chemin a commencé ne sert plus à rien, et pèserait autant que lui.
        [self.partiel(), self.copie()].iter().for_each(|f| retirer_temporaire(f));
        Ok(())
    }
}
