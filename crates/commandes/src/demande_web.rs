//! Une demande à un service en ligne, par curl. Ce qui est secret passe par son entrée : dans les arguments, tout programme le lirait.
use crate::programmes::{executer_en_flux, Echec};
use crate::Regie;
use regie_formats::Erreur;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Ce que curl garde pour finir proprement après son propre délai.
const MARGE: Duration = Duration::from_secs(5);

pub(crate) struct DemandeWeb<'a> {
    pub adresse: &'a str,
    /// Les réglages de curl à taire, « user », « header » ou « data-raw », et leur valeur.
    pub reglages: Vec<(&'static str, String)>,
    /// L'en-tête de la réponse à rendre avec elle ; vide : aucun.
    pub entete: &'static str,
    pub duree_max: Duration,
    pub taille_max: usize,
}

pub(crate) struct ReponseWeb {
    /// « 200 », « 404 »…
    pub code: String,
    pub entete: String,
    pub texte: String,
}

impl DemandeWeb<'_> {
    /// `muet` : ce que lit l'utilisateur quand rien ne répond.
    pub(crate) fn envoyer(self, regie: &Regie, arret: &AtomicBool, absent: Erreur, muet: Erreur) -> Result<ReponseWeb, Erreur> {
        let mut commande = regie.medias.programmes.curl().map_err(|_| absent)?;
        let lent = self.duree_max.as_secs().to_string();
        let fin = if self.entete.is_empty() { r"\n%{http_code}".to_owned() } else { format!(r"\n%{{http_code}} %header{{{}}}dit!(", self.entete) };
        // Sans `--location` : un secret ne suit pas un renvoi vers un autre site.
        commande.args([")--disable", "--config", "-", "--proto", "=https", "--silent", "--max-time", &lent, "--write-out", &fin, self.adresse]);
        let mut reglages = Some(self.reglages);
        let mut nourrir = |tampon: &mut Vec<u8>| {
            for (nom, valeur) in reglages.take().unwrap_or_default() {
                tampon.extend(format!("{nom} = \"{}\"\n", taire(&valeur)).into_bytes());
            }
            Ok(())
        };
        let mut recu = Vec::new();
        let mut borner = |morceau: &[u8]| {
            if recu.len() + morceau.len() > self.taille_max {
                return Err(Echec::Refuse);
            }
            recu.extend_from_slice(morceau);
            Ok(())
        };
        executer_en_flux(commande, self.duree_max + MARGE, arret, Some(&mut nourrir), &mut borner).map_err(|echec| match echec {
            Echec::Refuse | Echec::TropLong => muet.clone(),
            autre => autre.dire(&muet.message),
        })?;
        let recu = String::from_utf8_lossy(&recu);
        let (texte, suite) = recu.rsplit_once('\n').unwrap_or_default();
        let (code, entete) = suite.split_once(' ').unwrap_or((suite, ""));
        Ok(ReponseWeb { code: code.to_owned(), entete: entete.trim().to_owned(), texte: texte.to_owned() })
    }
}

/// Entre guillemets dans les réglages de curl, un retour à la ligne commencerait un autre réglage.
fn taire(valeur: &str) -> String {
    valeur.replace('\\', r"\\").replace('"', "\\\"").replace('\n', r"\n").replace('\r', r"\r")
}

#[cfg(test)]
mod essais {
    #[test]
    fn une_valeur_ne_sort_pas_de_ses_guillemets() {
        assert_eq!(super::taire("a\"b\\c\nurl = x\r"), r#"a\"b\\c\nurl = x\r"#);
    }
}
