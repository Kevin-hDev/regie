//! D'un fichier à ses phrases : FFmpeg en tire le son, whisper l'écoute. Les deux fichiers de passage ne restent jamais.
use regie_langues::dit;
use super::instants::decaler;
use super::lire::{lire, Entendu};
use super::son::{extraire, OCTETS_PAR_S};
use crate::chemins::lire_borne;
use crate::ecriture::{effacer, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::modele_ecoute::Modele;
use crate::pose::{place, Avancee};
use crate::programmes::{arrete, executer_en_guettant, whisper_absent, Echec};
use regie_formats::{CodeErreur, Erreur, Langue};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SON: &str = "ecoute.wav";
/// whisper ajoute lui-même `.json`.
const RESULTAT: &str = "ecoute";
/// Trois cents octets par bout de mot : douze heures de paroles en font cinquante millions.
const RESULTAT_OCTETS: u64 = 128 * 1024 * 1024;
fn ratee() -> &'static str {
    dit!("L'écoute n'a pas abouti. Recommence. Si elle échoue encore, efface le modèle dans Réglages, puis télécharge-le à nouveau.")
}

/// Trente fois la durée écoutée : un ordinateur sans carte graphique écoute plus lentement qu'on ne parle.
fn duree_max(duree_s: f64) -> Duration {
    Duration::from_secs_f64(1800.0 + 30.0 * duree_s)
}

/// À côté du modèle, sous un nom fixe : il n'y a qu'une écoute à la fois, et la suivante retire ce qu'un arrêt brutal a laissé.
struct Passage {
    son: PathBuf,
    resultat: PathBuf,
}

impl Passage {
    fn ouvrir(dossier: &Path) -> Result<Self, Erreur> {
        let passage = Self { son: dossier.join(SON), resultat: dossier.join(format!("{RESULTAT}.json")) };
        // Le résultat d'une autre vidéo se lirait comme celui de celle-ci.
        effacer(&passage.son).and_then(|()| effacer(&passage.resultat)).map_err(disque)?;
        Ok(passage)
    }
}

impl Drop for Passage {
    fn drop(&mut self) {
        retirer_temporaire(&self.son);
        retirer_temporaire(&self.resultat);
    }
}

/// `plage` : ce qu'on écoute du fichier. Les instants rendus sont ceux du fichier.
pub(crate) fn entendre(medias: &Medias, modele: &Modele, fichier: &Path, plage: &Range<f64>, langue: Option<Langue>, etape: Avancee<'_>) -> Result<Entendu, Erreur> {
    let (duree_s, arret) = (plage.end - plage.start, etape.suivi.arret);
    let place = modele.pret()?;
    let (Some(dossier), Some(nom)) = (place.parent(), place.file_name()) else { return Err(refus(CodeErreur::Interne, ratee())) };
    // D'abord : ce qu'une écoute coupée a laissé s'efface là, et rend sa place.
    let passage = Passage::ouvrir(dossier)?;
    place::verifier(&[(dossier, (duree_s * OCTETS_PAR_S) as u64)])?;
    let silences = extraire(&medias.programmes, fichier, plage, &passage.son, arret).map_err(|e| e.dire(dit!("Le son de cette vidéo ne se lit pas : il est abîmé, ou pas fini d'écrire. Vérifie-la dans un autre lecteur.")))?;
    let mut commande = medias.programmes.whisper()?;
    // Des noms seuls, depuis leur dossier : sous Windows, un accent dans le nom du compte se perdrait en route.
    commande.current_dir(dossier).arg("-m").arg(nom).args(["-l", langue.map_or("auto", Langue::code), "-f", SON, "-ojf", "-of", RESULTAT, "-np", "-pp"]);
    let ecoutee = executer_en_guettant(commande, duree_max(duree_s), arret, &mut |plaintes| {
        if let Some(part) = avancee(plaintes) {
            etape.avancer(part);
        }
        Ok(())
    });
    ecoutee.map_err(|echec| match echec {
        Echec::Arrete => arrete(),
        Echec::Absent => whisper_absent(),
        Echec::TropLong => refus(CodeErreur::Interne, dit!("Cet ordinateur met trop de temps à écouter cette vidéo. Ferme les autres programmes, puis recommence, ou essaie une vidéo plus courte.")),
        Echec::Disque(panne) => disque(panne),
        Echec::Refuse => refus(CodeErreur::FichierIllisible, ratee()),
    })?;
    let octets = lire_borne(&passage.resultat, RESULTAT_OCTETS).map_err(|_| refus(CodeErreur::FichierIllisible, ratee()))?;
    let mut entendu = lire(&octets, &silences, duree_s).ok_or_else(|| refus(CodeErreur::FichierIllisible, ratee()))?;
    entendu.phrases.iter_mut().for_each(|phrase| decaler(phrase, plage.start));
    Ok(entendu)
}

/// La dernière ligne `progress =  15%`.
fn avancee(plaintes: &[u8]) -> Option<f64> {
    let plaintes = String::from_utf8_lossy(plaintes);
    let (_, reste) = plaintes.rsplit_once("progress =")?;
    Some(reste.split_once('%')?.0.trim().parse::<f64>().ok()? / 100.0)
}

#[cfg(test)]
mod essais {
    use super::avancee;

    #[test]
    fn l_avancee_se_lit_dans_la_derniere_ligne_entiere() {
        for (plaintes, attendu) in [
            ("whisper_print_progress_callback: progress =   5%\nwhisper_print_progress_callback: progress =  15%\n", Some(0.15)),
            ("progress = 100%", Some(1.0)),
            // Coupée au milieu du nombre : on attend la suite.
            ("progress =   5%\nprogress =  1", None),
            ("ggml_metal_init: found device", None),
            ("progress = beaucoup%", None),
        ] {
            assert_eq!(avancee(plaintes.as_bytes()), attendu, "{plaintes}");
        }
    }
}
