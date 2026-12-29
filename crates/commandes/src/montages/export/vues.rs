//! Des images d'un montage, pour une IA. La page les dessine comme celles d'un export ; Régie garde le fichier parmi les
//! copies : la même demande sur le même montage ne redessine rien.
use super::recevoir::Reception;
use super::preparer::{adresses, situer_les_medias, Provisoire};
use super::{attendre::Suite, cours::DESSIN, provisoires};
use crate::couverture::entete::{self, Format};
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::montages::{copies, dessus, garder::modifiables, prets::nommer_la_copie, sans_montage, vue::Ouvert};
use crate::pose::Avancee;
use crate::programmes::arrete;
use crate::reperes::empreinte;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::{IA_IMAGE_S, IMAGES_BANDE_PX};
use regie_formats::{CodeErreur, Erreur, EtatTravail, Evenement, ExportEnCours, GenreTravail, Id, Montage};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 1 } else { IA_IMAGE_S });
const PAS_PRETE: &str = "L'image n'est pas prête. Redemande-la dans un instant.";
const PAS_DESSINEE: &str = "L'image n'a pas pu être dessinée. Redemande-la ; si ça recommence, dis à l'utilisateur de relancer Régie.";

/// La réponse, obtenue sans rien tenir de Régie. `false` : sans attendre.
pub(crate) type Attente = Box<dyn FnOnce(bool) -> Result<Value, Erreur> + Send>;

pub(crate) fn voir(regie: &Regie, video: Id, instants: &[f64]) -> Result<Attente, Erreur> {
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    let (mut ouvert, rangs) = {
        let etat = &mut *regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        atelier.video(&video)?;
        let mut montage = modifiables(&atelier.racine, &video)?.ok_or_else(sans_montage)?;
        if montage.duree_s() <= 0.0 {
            return Err(refus(CodeErreur::DemandeInvalide, "Ajoute une image, une vidéo, un texte ou un son avant de demander une image."));
        }
        let rangs = rangs(&montage, instants)?;
        // Seuls les fichiers qu'on verra sur ces images comptent : ni les sons, ni le reste.
        montage.pistes.clear();
        let format = montage.format;
        montage.dessus.retain(|d| rangs.iter().any(|n| (format.image_de(d.debut_s)..format.image_de(d.debut_s + d.duree_s)).contains(n)));
        let vus: BTreeSet<Id> = rangs.iter().filter_map(|&n| media_a(&montage, n)).chain(montage.dessus.iter().filter_map(dessus::media).cloned()).collect();
        montage.medias.retain(|m| vus.contains(&m.id));
        (Ouvert::new(atelier, montage, sources), rangs)
    };
    let situes = situer_les_medias(&mut ouvert)?;
    let montage = &ouvert.montage;
    let cadre = montage.format.proportions.cadre(if rangs.len() == 1 { 1080 } else { 360 });
    let instants: Vec<f64> = rangs.iter().map(|&n| montage.format.instant_de(n)).collect();
    let vu = serde_json::to_string(&(montage.format, &montage.plans, &montage.dessus, &montage.sous_titres, &montage.medias, &instants, cadre)).map_err(|e| disque(e.into()))?;
    let fichiers: String = situes.iter().map(|s| nommer_la_copie("image montage 1", s)).collect();
    let cle = empreinte(format!("{vu}{fichiers}").as_bytes());
    let medias = Arc::clone(&regie.medias);
    let rendu = move |image: PathBuf| json!({ "image": image, "instants": instants });
    if let Some(deja) = medias.copies.trouver(&cle, "jpg") {
        medias.copies.servi(&deja);
        return Ok(Box::new(move |_| Ok(rendu(deja))));
    }
    let dessin = Dessin { video: video.clone(), ouvert, instants: rangs, cadre, cle: cle.clone(), medias: Arc::clone(&medias), vues: Arc::clone(&regie.vues), dossier: provisoires(&regie.lieux.donnees) };
    let travail = regie.travaux.lancer(GenreTravail::ImagesMontage, Some(video.clone()), Some(format!("images {video} {cle}")), move |suivi| dessin.faire(suivi).map(|()| None))?;
    let travaux = Arc::clone(&regie.travaux);
    Ok(Box::new(move |patienter| match travaux.attendre_la_fin(&travail.id, if patienter { PATIENCE } else { Duration::ZERO }) {
        Some(EtatTravail::Fini { .. }) => medias.copies.trouver(&cle, "jpg").map(rendu).ok_or_else(|| refus(CodeErreur::Interne, PAS_DESSINEE)),
        Some(EtatTravail::Echec { message }) => Err(refus(CodeErreur::Interne, &message)),
        Some(EtatTravail::Arrete) => Err(arrete()),
        _ => Err(refus(CodeErreur::Occupe, PAS_PRETE)),
    }))
}

/// Les images du montage que ces instants désignent, dans l'ordre, chacune une fois. La fin désigne la dernière.
fn rangs(montage: &Montage, instants: &[f64]) -> Result<Vec<i64>, Erreur> {
    let (format, duree_s) = (montage.format, montage.duree_s());
    if instants.iter().any(|&s| s > duree_s + 1e-9) {
        return Err(refus(CodeErreur::DemandeInvalide, &format!("Le montage dure {} s : aucun instant au-delà.", (duree_s * 1000.0).round() / 1000.0)));
    }
    let derniere = format.image_de(duree_s).max(1) - 1;
    Ok(instants.iter().map(|&s| format.image_de(s).min(derniere)).collect::<BTreeSet<_>>().into_iter().collect())
}

fn media_a(montage: &Montage, image: i64) -> Option<Id> {
    let mut fin = 0;
    montage.plans.iter().find(|p| {
        fin += montage.format.image_de(p.duree_s);
        image < fin
    }).map(|p| p.media.clone())
}

struct Dessin {
    video: Id,
    ouvert: Ouvert,
    instants: Vec<i64>,
    cadre: (u32, u32),
    cle: String,
    medias: Arc<Medias>,
    vues: Arc<Reception>,
    dossier: PathBuf,
}

impl Dessin {
    fn faire(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        copies::faire(&self.medias, &self.video, &mut self.ouvert, Avancee { suivi, de: 0.0, a: DESSIN.0 })?;
        let situes = situer_les_medias(&mut self.ouvert)?;
        let montage = &self.ouvert.montage;
        let (adresses, _) = adresses(&self.medias, montage, situes)?;
        let (largeur, hauteur) = self.cadre;
        let images = self.instants.len() as u32;
        let instants = self.instants.iter().map(|&n| montage.format.instant_de(n)).collect();
        let a_dessiner = ExportEnCours { montage: montage.clone(), medias: adresses, largeur, hauteur, images_par_s: montage.format.images_par_s, images, debit: 0, codec: String::new(), instants: Some(instants) };
        // Un travail de ce genre à la fois : la place est libre.
        let _prise = self.vues.prendre()?;
        let dossier = Provisoire(self.dossier.join(suivi.id().as_str()));
        std::fs::create_dir_all(&dossier.0).map_err(disque)?;
        let octets_max = u64::from(images) * u64::from(largeur) * u64::from(hauteur + IMAGES_BANDE_PX) * 3;
        let image = self.recevoir(a_dessiner, &dossier.0, octets_max, suivi)?;
        if !est_la_planche(&image, images, self.cadre) {
            return Err(refus(CodeErreur::Interne, PAS_DESSINEE));
        }
        self.medias.copies.fabriquer(&self.cle, "jpg", |a_cote| std::fs::copy(&image, a_cote).map(drop)).map_err(disque)?;
        Ok(())
    }

    fn recevoir(&self, a_dessiner: ExportEnCours, dossier: &Path, octets_max: u64, suivi: &Suivi<'_>) -> Result<PathBuf, Erreur> {
        let _seance = self.vues.ouvrir(suivi.id().clone(), a_dessiner, dossier.to_owned(), octets_max);
        self.medias.annoncer(Evenement::Export { travail: suivi.id().clone() });
        match self.vues.suite(suivi) {
            Ok(Suite::Fichier(chemin)) => Ok(chemin),
            Err(e) if e.code == CodeErreur::Arrete => Err(e),
            Ok(Suite::ACoder { .. }) | Err(_) => Err(refus(CodeErreur::Interne, PAS_DESSINEE)),
        }
    }
}

/// Un JPEG d'une image à sa taille, ou une planche de ces images, chacune avec sa bande : rien d'autre n'est gardé.
fn est_la_planche(chemin: &Path, images: u32, (largeur, hauteur): (u32, u32)) -> bool {
    let lu = std::fs::File::open(chemin).and_then(|f| entete::lire(&mut BufReader::new(f)));
    lu.ok().flatten().is_some_and(|e| {
        e.format == Format::Jpeg && if images == 1 {
            (e.largeur, e.hauteur) == (largeur, hauteur)
        } else {
            (1..=images).any(|colonnes| e.largeur == colonnes * (largeur + IMAGES_BANDE_PX) - IMAGES_BANDE_PX && e.hauteur == images.div_ceil(colonnes) * (hauteur + IMAGES_BANDE_PX))
        }
    })
}
