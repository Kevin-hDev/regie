//! Le dossier de preuve d'un élément, en un fichier `.zip` à envoyer : un texte, et les preuves sous leur vrai nom.
use super::dossier::{Dossier, Piece};
use super::fichiers::{present, preuve};
use super::noms::nettoyer;
use super::zip::Zip;
use super::{connu, usages};
use crate::chemins::lire_borne;
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas, remettre_au_disque, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::horloge::maintenant;
use crate::reperes::empreinte;
use crate::sources::nommer_libre;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::PREUVE_OCTETS;
use regie_formats::{CodeErreur, Element, Erreur, Exporte, GenreTravail, Id, Reclamation, VideoLiee};
use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};

/// Pour qui ouvrira le texte avec un vieux programme de Windows, qui peut sinon mal lire les accents. Sur Mac, elle ne change rien.
const EN_UTF8: &str = "\u{feff}";

struct Matiere {
    racine: PathBuf,
    element: Element,
    videos: Vec<VideoLiee>,
    reclamations: Vec<(Reclamation, Option<String>)>,
}

pub(crate) fn exporter(regie: &Regie, id: &Id, lieu: &str) -> Result<Exporte, Erreur> {
    let (dossier, matiere) = {
        let mut etat = regie.etat()?;
        let dossier = etat.autorisations.exiger(lieu)?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let element = connu(atelier, id)?.clone();
        let titre = |r: &Reclamation| r.video.as_ref().and_then(|v| atelier.fiches.par_id.get(v)).map(|f| f.titre.clone());
        let reclamations = element.reclamations.iter().map(|r| (r.clone(), titre(r))).collect();
        let videos = usages::relever(atelier.fiches.par_id.values()).remove(id).unwrap_or_default();
        (dossier, Matiere { racine: atelier.racine.clone(), element, videos, reclamations })
    };
    if !dossier.is_dir() {
        return Err(refus(CodeErreur::DemandeInvalide, "Choisis un dossier où ranger les preuves."));
    }
    regie.travaux.sur_place(GenreTravail::Copie, |suivi| {
        effacer_les_restes(&dossier).map_err(disque)?;
        let a_cote = nom_a_cote(&dossier);
        let nom = matiere.ecrire(&a_cote, suivi).and_then(|()| {
            let nom = nettoyer(&format!("Preuves - {}.zip", matiere.element.titre));
            pas().and_then(|()| nommer_libre(&a_cote, &nom, &dossier)).map_err(disque)
        });
        retirer_temporaire(&a_cote);
        Ok(Exporte { nom: nom?.file_name().unwrap_or_default().to_string_lossy().into_owned() })
    })
}

impl Matiere {
    fn ecrire(&self, a_cote: &Path, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let mut zip = Zip::new(File::create_new(a_cote).map_err(disque)?);
        let (mut pris, mut pieces) = (BTreeSet::new(), Vec::with_capacity(self.element.preuves.len()));
        for (rang, connue) in self.element.preuves.iter().enumerate() {
            suivi.continuer()?;
            let place = preuve(&self.racine, &self.element.id, connue);
            if present(place.clone(), connue.octets).is_some_and(|p| p.en_ligne) {
                return Err(refus(CodeErreur::FichierIllisible, "Une de ses preuves est restée en ligne. Télécharge-la sur cet ordinateur, puis recommence."));
            }
            // Une à la fois : elles font un gigaoctet au plus, et 50 Mo chacune.
            let contenu = place.ok().and_then(|p| lire_borne(&p, PREUVE_OCTETS).ok());
            let range = contenu.as_ref().map(|_| format!("preuves/{}", libre(&nettoyer(&connue.nom), &mut pris)));
            if let (Some(contenu), Some(range)) = (&contenu, &range) {
                pas().and_then(|()| zip.ajouter(range, &connue.ajoutee_le, contenu)).map_err(disque)?;
            }
            let intacte = contenu.is_some_and(|c| empreinte(&c) == connue.empreinte);
            pieces.push(Piece { preuve: connue, range, intacte });
            suivi.avancer((rang + 1) as f64 / (self.element.preuves.len() + 1) as f64);
        }
        let le = maintenant();
        let texte = Dossier { element: &self.element, pieces: &pieces, videos: &self.videos, reclamations: &self.reclamations, le: &le }.ecrire();
        zip.ajouter("Dossier de preuve.txt", &le, format!("{EN_UTF8}{texte}").as_bytes()).map_err(disque)?;
        zip.finir().and_then(|fichier| remettre_au_disque(&fichier)).map_err(disque)
    }
}

/// « facture.pdf », « facture 2.pdf »… Mac et Windows ne distinguent pas les majuscules : ouverts, l'un écraserait l'autre.
fn libre(nom: &str, pris: &mut BTreeSet<String>) -> String {
    let (souche, extension) = nom.rsplit_once('.').map_or((nom, String::new()), |(s, e)| (s, format!(".{e}")));
    let mut essai = nom.to_owned();
    let mut numero = 1;
    while !pris.insert(essai.to_lowercase()) {
        numero += 1;
        essai = format!("{souche} {numero}{extension}");
    }
    essai
}
