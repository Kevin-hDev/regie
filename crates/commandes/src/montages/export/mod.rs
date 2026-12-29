//! D'un montage à une vidéo finie. La page dessine les images ; Régie les reçoit, mélange le son, assemble, contrôle, puis nomme.
mod attendre;
mod cours;
mod installer;
mod recevoir;
mod secours;
mod sons;
mod srt;
mod vues;

pub use recevoir::statut_de_l_envoi;
pub(crate) use recevoir::Reception;
pub(crate) use vues::voir as voir_images;

use super::changer::servis;
use super::copies;
use super::garder::{modifiables, trace};
use super::prets::{chercher, Original, Situe, SonPret};
use super::vue::Ouvert;
use crate::erreurs::{disque, refus};
use crate::fabriques::fraicheur::reglages_du_montage;
use crate::medias::Medias;
use crate::pose::{coudre, place, ACoudre, Avancee};
use crate::journal::Ligne;
use crate::travaux::Suivi;
use crate::Regie;
use attendre::Suite;
use cours::DESSIN;
use installer::Livraison;
use recevoir::{plus_attendu, Prise};
use regie_formats::bornes::DEBIT_SON;
use regie_formats::{CodeErreur, Erreur, EtatFichier, EtatTravail, Evenement, ExportEnCours, Fait, GenreTravail, Id, Montage, OrigineMedia, QualiteExport, TailleExport, Travail};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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

/// Ce qu'il faut à l'export, pris à l'instant du clic : ce que l'utilisateur change ensuite n'y entre pas.
struct Export {
    /// Sans ses pistes coupées ni ses médias inutiles.
    ouvert: Ouvert,
    /// Celle de l'aperçu, pistes coupées comprises.
    duree_s: f64,
    livraison: Livraison,
    prise: Prise,
    provisoires: PathBuf,
    taille: TailleExport,
    images_par_s: u32,
    qualite: QualiteExport,
    /// Le plus long d'une ligne du fichier `.srt`, s'il en faut un.
    srt: Option<u8>,
}

pub(crate) fn lancer(regie: &Regie, video: Id, nom: &str, taille: TailleExport, images_par_s: u32, qualite: QualiteExport, srt: bool) -> Result<Travail, Erreur> {
    let export = preparer(regie, &video, nom, taille, images_par_s, qualite, srt)?;
    let cle = format!("export {video}");
    regie.travaux.lancer(GenreTravail::Export, Some(video), Some(cle), move |suivi| export.faire(suivi).map(|()| None))
}

fn preparer(regie: &Regie, video: &Id, nom: &str, taille: TailleExport, images_par_s: u32, qualite: QualiteExport, srt: bool) -> Result<Export, Erreur> {
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    let prise = regie.export.prendre()?;
    // Le précédent a rendu sa place juste avant d'être rayé de la liste.
    if regie.travaux.en_route(GenreTravail::Export) {
        return Err(deja_en_cours());
    }
    let (ouvert, livraison, srt, duree_s) = {
        let etat = &mut *regie.etat()?;
        let (sources, srt) = (etat.sources(), srt.then_some(etat.reglages.preferences.sous_titres_caracteres));
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let fiche = atelier.video(video)?;
        let mut montage = modifiables(&atelier.racine, video)?.ok_or_else(super::sans_montage)?;
        // Avant de retirer les pistes coupées : elles gardent leur place, le fichier dure ce que dure l'aperçu.
        let duree_s = montage.duree_s();
        if duree_s <= 0.0 {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Ajoute une image, une vidéo ou un son avant d'exporter.")));
        }
        let reglages = reglages_du_montage(&trace(&montage)?);
        montage.pistes.retain(|p| !p.coupee);
        let servis = servis(&montage);
        montage.medias.retain(|m| servis.contains(&m.id));
        let sons = montage.medias.iter().filter(|m| matches!(m.origine, OrigineMedia::Bibliotheque {})).map(|m| m.id.clone()).collect();
        let livraison = Livraison::new(regie, atelier, &sources, fiche, nom, reglages, sons)?;
        (Ouvert::new(atelier, montage, sources), livraison, srt, duree_s)
    };
    let mut export = Export { ouvert, duree_s, livraison, prise, provisoires: provisoires(&regie.lieux.donnees), taille, images_par_s, qualite, srt };
    situer_les_medias(&mut export.ouvert)?;
    Ok(export)
}

/// Sur le fil de l'essai : les coupures et la place d'essai ne valent que sur le leur.
#[cfg(test)]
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
        let medias = Arc::clone(&self.livraison.medias);
        situer_les_medias(&mut self.ouvert)?;
        copies::faire(&medias, &self.livraison.origine.video.clone(), &mut self.ouvert, etape(0.0, DESSIN.0))?;
        let (a_dessiner, prets) = self.rassembler()?;
        let (cadre, images) = ((a_dessiner.largeur, a_dessiner.hauteur), a_dessiner.images);
        let duree_s = f64::from(images) / f64::from(self.images_par_s);
        let dossier = Provisoire(self.provisoires.join(suivi.id().as_str()));
        std::fs::create_dir_all(&dossier.0).map_err(disque)?;
        // Un codage dépasse parfois son débit : un cinquième de plus.
        let image_octets = (f64::from(a_dessiner.debit) * duree_s / 8.0 * 1.2) as u64;
        self.verifier_la_place(&dossier.0, image_octets, duree_s)?;

        let image = self.recevoir(a_dessiner, &dossier.0, image_octets + place::MARGE, suivi)?;
        let sons = sons::rassembler(&self.ouvert.montage, &prets);
        let en_cours = self.livraison.commencer()?;
        let voulue = ACoudre { image: &image, sons: &sons.pistes, morceaux: &sons.morceaux, parle: &sons.parle, duree_s, images, cadre, provisoires: &dossier.0, sortie: en_cours.chemin() };
        let posee = coudre(&medias.programmes, &voulue, etape(DESSIN.1, 0.99))?;
        suivi.noter("export_mesure", format!("{} × {}, {images} images, {:.1} s, {:.1} LUFS, {:.1} dB", cadre.0, cadre.1, posee.duree_s, posee.lufs, posee.crete_db));
        self.livraison.installer(en_cours, posee.empreinte, self.srt.and_then(|ligne| srt::texte(&self.ouvert.montage, ligne)), suivi.arret)
    }

    /// Ce que la page reçoit, et les sons déjà prêts de chaque média.
    fn rassembler(&mut self) -> Result<(ExportEnCours, Vec<(Id, SonPret)>), Erreur> {
        let situes = situer_les_medias(&mut self.ouvert)?;
        let montage = &self.ouvert.montage;
        let (adresses, sons) = adresses(&self.livraison.medias, montage, situes)?;
        let (largeur, hauteur) = self.taille.cadre(montage.format.proportions);
        let images = (self.duree_s * f64::from(self.images_par_s)).round().max(1.0) as u32;
        let (debit, codec) = (self.taille.debit(self.qualite, self.images_par_s), self.taille.codec(self.images_par_s).to_owned());
        Ok((ExportEnCours { montage: montage.clone(), medias: adresses, largeur, hauteur, images_par_s: self.images_par_s, images, debit, codec, instants: None }, sons))
    }

    /// Avant de dessiner : manquer de place au bout de dix minutes les ferait perdre.
    fn verifier_la_place(&self, dossier: &Path, image: u64, duree_s: f64) -> Result<(), Erreur> {
        let son = (duree_s * f64::from(DEBIT_SON) / 8.0) as u64;
        match place::manque(&[(dossier, image + place::du_brouillon(duree_s)), (&self.livraison.dossier()?, image + son)]) {
            0 => Ok(()),
            manque => {
                let go = format!("{:.1}", (manque as f64 / 1e8).ceil() / 10.0).replace('.', regie_langues::virgule());
                Err(refus(CodeErreur::Disque, &dit!("Il manque {} Go sur ce disque. Libère de la place, puis recommence.", go)))
            }
        }
    }

    /// Toutes les images, dans un seul fichier. La page qui recommence, ou qui passe au secours, repart de la première.
    fn recevoir(&self, a_dessiner: ExportEnCours, dossier: &Path, octets_max: u64, suivi: &Suivi<'_>) -> Result<PathBuf, Erreur> {
        let reception = &*self.prise.0;
        let _seance = reception.ouvrir(suivi.id().clone(), a_dessiner.clone(), dossier.to_owned(), octets_max);
        self.livraison.medias.annoncer(Evenement::Export { travail: suivi.id().clone() });
        loop {
            match reception.suite(suivi)? {
                Suite::Fichier(chemin) => return Ok(chemin),
                Suite::ACoder { tour, sortie } => {
                    if secours::coder(&self.livraison.medias.programmes, reception, &a_dessiner, tour, &sortie, suivi)? {
                        return Ok(sortie);
                    }
                }
            }
        }
    }
}

/// Les fichiers du montage, tous là et lisibles sans rien télécharger.
fn situer_les_medias(ouvert: &mut Ouvert) -> Result<Vec<Situe>, Erreur> {
    let situations = ouvert.situations();
    ouvert.montage.medias.iter().zip(situations).map(|(media, situation)| situation.map_err(|etat| match etat {
        EtatFichier::DansLeNuage => refus(CodeErreur::FichierIllisible, &dit!("« {} » est resté en ligne. Télécharge-le sur cet ordinateur, puis exporte.", media.nom)),
        _ => refus(CodeErreur::Introuvable, &dit!("Il manque « {} ». Retrouve-le dans le montage, puis exporte.", media.nom)),
    })).collect()
}

/// L'adresse du fichier que la page lit pour chaque média, et les sons prêts.
#[allow(clippy::type_complexity)]
fn adresses(medias: &Medias, montage: &Montage, situes: Vec<Situe>) -> Result<(BTreeMap<Id, String>, Vec<(Id, SonPret)>), Erreur> {
    let (mut adresses, mut sons) = (BTreeMap::new(), Vec::new());
    for (media, situe) in montage.medias.iter().zip(situes) {
        let pret = chercher(&medias.copies, montage, media, &situe);
        if !pret.complet {
            return Err(refus(CodeErreur::FichierIllisible, &dit!("« {} » ne se lit pas : ce fichier est abîmé, ou pas fini d'écrire. Remplace-le dans le montage, puis exporte.", media.nom)));
        }
        match pret.original {
            Original::Pas => {}
            Original::Depart => drop(adresses.insert(media.id.clone(), medias.adresse_de(situe.0, situe.1, None))),
            Original::Copie(chemin) => drop(adresses.insert(media.id.clone(), medias.adresse(chemin))),
        }
        sons.extend(pret.sons.into_iter().map(|son| (media.id.clone(), son)));
    }
    Ok((adresses, sons))
}

/// Ce qui ne sert que pendant l'export : fini, raté ou arrêté, il n'en reste rien.
struct Provisoire(PathBuf);

impl Drop for Provisoire {
    fn drop(&mut self) {
        crate::ecriture::vider_les_provisoires(&self.0);
    }
}
