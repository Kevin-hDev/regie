//! D'un montage à une vidéo finie. La page dessine les images ; Régie les reçoit, mélange le son, assemble, contrôle, puis nomme.
mod attendre;
mod copie;
mod cours;
mod installer;
mod preparer;
mod recevoir;
pub(crate) mod restes;
mod secours;
pub(crate) mod son_seul;
mod sons;
mod srt;
mod vues;

pub use recevoir::statut_de_l_envoi;
pub(crate) use recevoir::Reception;
pub(crate) use vues::voir as voir_images;

use crate::erreurs::refus;
use crate::pose::{coudre, place, ACoudre, Avancee, Images, SorteSon};
use crate::journal::Ligne;
use crate::travaux::Suivi;
use crate::Regie;
use attendre::Suite;
use cours::DESSIN;
use preparer::{situer_les_medias, Preparation};
use recevoir::plus_attendu;
use regie_formats::bornes::DEBIT_SON;
use regie_formats::{CodeErreur, Erreur, EtatTravail, Evenement, ExportEnCours, Fait, GenreTravail, Id, QualiteExport, TailleExport, Travail};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Les images reçues, le temps d'un export. Vidé à l'ouverture de Régie.
const PROVISOIRES: &str = "exports";

pub(crate) fn provisoires(donnees: &Path) -> PathBuf {
    donnees.join(PROVISOIRES)
}

fn deja_en_cours() -> Erreur {
    refus(CodeErreur::Occupe, dit!("Un export est déjà en cours. Attends la fin, ou arrête-le."))
}

fn pas_dessinee() -> &'static str {
    dit!("La vidéo n'a pas pu être dessinée jusqu'au bout. Recommence, ou choisis une taille plus petite.")
}

struct Export {
    prepare: Preparation,
    taille: TailleExport,
    images_par_s: u32,
    qualite: QualiteExport,
    /// Le plus long d'une ligne du fichier `.srt`, s'il en faut un.
    srt: Option<u8>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn lancer(regie: &Regie, video: Id, nom: &str, taille: TailleExport, images_par_s: u32, qualite: QualiteExport, srt: bool, dossier: Option<&str>) -> Result<Travail, Erreur> {
    let mut export = preparer(regie, &video, nom, taille, images_par_s, qualite, srt)?;
    export.prepare.livraison.choisir(regie, dossier)?;
    let cle = format!("export {video}");
    regie.travaux.lancer(GenreTravail::Export, Some(video), Some(cle), move |suivi| export.faire(suivi).map(|()| None))
}

fn preparer(regie: &Regie, video: &Id, nom: &str, taille: TailleExport, images_par_s: u32, qualite: QualiteExport, srt: bool) -> Result<Export, Erreur> {
    let mut prepare = Preparation::de(regie, video, nom)?;
    situer_les_medias(&mut prepare.ouvert)?;
    let srt = srt.then_some(prepare.ligne);
    Ok(Export { prepare, taille, images_par_s, qualite, srt })
}

/// Sur le fil de l'essai : les coupures et la place d'essai ne valent que sur le leur.
#[cfg(all(test, unix))]
pub(crate) fn sur_place(regie: &Regie, video: &Id, nom: &str) -> Result<(), Erreur> {
    let export = preparer(regie, video, nom, TailleExport::P720, 30, QualiteExport::Legere, true)?;
    regie.travaux.sur_place(GenreTravail::Export, |suivi| export.faire(suivi))
}

/// La page va dessiner : ce qu'il lui faut. Refusé tant que les fichiers se préparent.
pub(crate) fn commencer(regie: &Regie, travail: &Id, secours: bool) -> Result<ExportEnCours, Erreur> {
    let en_route = || regie.travaux.liste().iter().any(|t| t.id == *travail && matches!(t.genre, GenreTravail::Export | GenreTravail::ImagesMontage) && matches!(t.etat, EtatTravail::EnAttente | EtatTravail::EnCours { .. }));
    let attendu = match regie.export.commencer(travail, secours)? {
        None => regie.vues.commencer(travail, secours)?,
        export => export,
    };
    attendu.ok_or_else(|| if en_route() { refus(CodeErreur::Occupe, dit!("Cet export n'attend pas d'images en ce moment.")) } else { plus_attendu() })
}

/// `panne` : ce que la page dit de son échec, pour les traces seulement.
pub(crate) fn finir(regie: &Regie, travail: &Id, images: u32, panne: Option<String>) -> Result<Fait, Erreur> {
    if !regie.export.finir(travail, images, panne.is_none()) && !regie.vues.finir(travail, images, panne.is_none()) {
        return Err(plus_attendu());
    }
    if panne.is_some() {
        regie.journal.noter(Ligne { op: travail, evenement: "export_panne", action: None, detail: panne });
    }
    Ok(Fait { action: None })
}

impl Export {
    fn faire(mut self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let etape = |de, a| Avancee { suivi, de, a };
        let (adresses, prets) = self.prepare.copier(etape(0.0, DESSIN.0))?;
        let a_dessiner = self.a_dessiner(adresses);
        let (cadre, images) = ((a_dessiner.largeur, a_dessiner.hauteur), a_dessiner.images);
        let duree_s = f64::from(images) / f64::from(self.images_par_s);
        let dossier = self.prepare.dossier(suivi)?;
        // Un codage dépasse parfois son débit : un cinquième de plus.
        let image_octets = (f64::from(a_dessiner.debit) * duree_s / 8.0 * 1.2) as u64;
        self.verifier_la_place(&dossier.0, image_octets, duree_s)?;

        let image = self.recevoir(a_dessiner, &dossier.0, image_octets + place::MARGE, suivi)?;
        let Preparation { ouvert, livraison, .. } = &self.prepare;
        let sons = sons::rassembler(&ouvert.montage, &prets);
        let en_cours = livraison.commencer()?;
        let voulue = ACoudre { image: Some(Images { fichier: &image, nombre: images, cadre }), sorte: SorteSon::M4a, sons: &sons.pistes, morceaux: &sons.morceaux, parle: &sons.parle, duree_s, provisoires: &dossier.0, sortie: en_cours.chemin() };
        let posee = coudre(&livraison.medias.programmes, &voulue, etape(DESSIN.1, 0.99))?;
        suivi.noter("export_mesure", format!("{} × {}, {images} images, {:.1} s, {:.1} LUFS, {:.1} dB", cadre.0, cadre.1, posee.duree_s, posee.lufs, posee.crete_db));
        livraison.installer(en_cours, posee.empreinte, self.srt.and_then(|ligne| srt::texte(&ouvert.montage, ligne)), suivi)
    }

    fn a_dessiner(&self, medias: BTreeMap<Id, String>) -> ExportEnCours {
        let montage = &self.prepare.ouvert.montage;
        let (largeur, hauteur) = self.taille.cadre(montage.format.proportions);
        let images = (self.prepare.duree_s * f64::from(self.images_par_s)).round().max(1.0) as u32;
        let (debit, codec) = (self.taille.debit(self.qualite, self.images_par_s), self.taille.codec(self.images_par_s).to_owned());
        ExportEnCours { montage: montage.clone(), medias, largeur, hauteur, images_par_s: self.images_par_s, images, debit, codec, instants: None }
    }

    /// Avant de dessiner : manquer de place au bout de dix minutes les ferait perdre.
    fn verifier_la_place(&self, dossier: &Path, image: u64, duree_s: f64) -> Result<(), Erreur> {
        let son = (duree_s * f64::from(DEBIT_SON) / 8.0) as u64;
        let video = self.prepare.livraison.dossier()?;
        let besoins = [(dossier, image + place::du_brouillon(duree_s)), (video.as_path(), image + son)];
        match place::manque(&besoins) {
            0 => Ok(()),
            manque => Err(refus(CodeErreur::Disque, &dit!("Il manque {} Go sur ce disque. Libère de la place, puis recommence.", place::en_go(manque)))),
        }?;
        self.prepare.livraison.verifier_la_place_de_la_copie(image + son, &besoins)
    }

    /// Toutes les images, dans un seul fichier. La page qui recommence, ou qui passe au secours, repart de la première.
    fn recevoir(&self, a_dessiner: ExportEnCours, dossier: &Path, octets_max: u64, suivi: &Suivi<'_>) -> Result<PathBuf, Erreur> {
        let reception = &*self.prepare.prise.0;
        let _seance = reception.ouvrir(suivi.id().clone(), a_dessiner.clone(), dossier.to_owned(), octets_max);
        self.prepare.livraison.medias.annoncer(Evenement::Export { travail: suivi.id().clone() });
        loop {
            match reception.suite(suivi)? {
                Suite::Fichier(chemin) => return Ok(chemin),
                Suite::ACoder { tour, sortie } => {
                    if secours::coder(&self.prepare.livraison.medias.programmes, reception, &a_dessiner, tour, &sortie, suivi)? {
                        return Ok(sortie);
                    }
                }
            }
        }
    }
}
