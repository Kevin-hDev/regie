//! `FabriquerCouverture` : l'image se fait hors du verrou ; la fiche, relue, s'écrit juste avant le fichier.
use regie_langues::dit;
use super::{fabriquer, Depart};
use crate::atelier::Atelier;
use crate::auteur::auteur;
use crate::bibliotheque::fichier;
use crate::chemins::{lire_borne, reel, resoudre_dans};
use crate::couvertures::{self, Version, GARDEES};
use crate::erreurs::{change_ailleurs, disque, fichier_introuvable, ranger_plus_tard, refus};
use crate::etat::diffuser;
use crate::fabriques::origine::Origine;
use crate::fabriques::{Fabrication, Neuve, COUVERTURE};
use crate::historique::{self, inscrire, Changement, Defaire, Entree};
use crate::montages;
use crate::pose::fiche::depart as sans_la_musique;
use crate::reconnaitre::compose;
use crate::reperes::{empreinte, repere};
use crate::Regie;
use regie_formats::{Auteur, CodeErreur, DepartCouverture, Erreur, Evenement, Fabrique, Fait, Fiche, GenreTravail, Id, Piece, Rayon, Repere, Role};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

struct Demande {
    origine: Origine,
    /// La vidéo dont la couverture prend le nom. Relatif à la source, puis réel.
    video: String,
    chemin: PathBuf,
    instant_s: f64,
    /// Sinon, l'instant.
    image: Option<PathBuf>,
    element: Option<Id>,
}

pub(crate) fn pour(regie: &Regie, video: Id, depart: DepartCouverture) -> Result<Fait, Erreur> {
    let demande = preparer(regie, video, depart)?;
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    regie.travaux.sur_place(GenreTravail::Couverture, |suivi| demande.faire(regie, suivi.arret)).map(|action| Fait { action })
}

/// L'image de la bibliothèque.
fn dans_la_bibliotheque(atelier: &Atelier, id: &Id) -> Result<PathBuf, Erreur> {
    let element = atelier.elements.par_id.get(id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette image n'est plus dans la bibliothèque. Choisis-en une autre.")))?;
    if element.rayon != Rayon::Image {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Seule une image de la bibliothèque peut devenir une couverture.")));
    }
    let racine = dunce::canonicalize(&atelier.racine).map_err(disque)?;
    reel(&fichier(&racine, element)?).ok_or_else(fichier_introuvable)
}

fn preparer(regie: &Regie, video: Id, depart: DepartCouverture) -> Result<Demande, Erreur> {
    let mut etat = regie.etat()?;
    let sources = etat.sources();
    let (instant_s, image, element) = match depart {
        DepartCouverture::Instant { instant_s } => (instant_s, None, None),
        DepartCouverture::Fichier { lieu } => (0.0, Some(reel(&etat.autorisations.exiger(&lieu)?).ok_or_else(fichier_introuvable)?), None),
        DepartCouverture::Element { element } => (0.0, Some(dans_la_bibliotheque(etat.atelier(&regie.lieux.donnees)?, &element)?), Some(element)),
    };
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let fiche = atelier.video(&video)?;
    let racine = sources.racine(&fiche.source)?;
    let regardee = fiche.pieces.get(&Role::Regarder).map(|p| p.chemin.as_str()).ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Régie ne sait pas quelle vidéo prendre. Désigne d'abord la vidéo à regarder.")))?;
    // L'image est la même avec ou sans musique ; seul le nom du fichier en dépend. Sa vidéo de départ partie, il reste la version finale.
    let trouvee = [sans_la_musique(fiche), Some(regardee)].into_iter().flatten().find_map(|c| Some((c.to_owned(), resoudre_dans(&racine, c).ok()?)));
    let (relatif, chemin) = trouvee.ok_or_else(fichier_introuvable)?;
    Ok(Demande { origine: Origine { atelier: atelier.racine.clone(), racine, video }, video: relatif, chemin, instant_s, image, element })
}

/// Une couverture que l'utilisateur a choisie est à lui, même si Régie l'a fabriquée : elle ne la remplace plus.
fn a_remplacer(fiche: &Fiche) -> Option<Fabrique> {
    fiche.fabriques.get(&Role::Couverture).filter(|f| !couvertures::choisie(fiche, &f.chemin)).cloned()
}

/// Une IA garde ses dix dernières couvertures d'affilée : au-delà, les deux plus anciennes qui se suivent n'en font plus qu'une.
/// Leurs images s'effacent aussi au-delà de dix : une étape sans la sienne arrêterait « Annuler » avant la couverture de l'utilisateur.
/// L'image entre les deux s'oublie ; pas la même refaite par l'utilisateur, à laquelle « Annuler » doit revenir.
fn fondre(atelier: &Atelier, video: &Id) -> Result<(), Erreur> {
    let siennes = historique::recritures_d_une_ia(atelier, video, GARDEES, |d| matches!(d, Defaire::Couverture { .. }))?;
    if siennes.len() < GARDEES {
        return Ok(());
    }
    for paire in siennes.windows(2).rev() {
        let [seconde, premiere] = paire else { continue };
        let ([Defaire::Couverture { chemin: la, avant: milieu, apres: derniere, .. }], [Defaire::Couverture { chemin, avant, apres, devinee, .. }]) = (&seconde.defaire[..], &premiere.defaire[..]) else { continue };
        if la != chemin || milieu != apres || apres.as_ref().is_some_and(|v| couvertures::est_a_l_utilisateur(&atelier.racine, video, &v.empreinte)) {
            continue;
        }
        let ensemble = Defaire::Couverture { video: video.clone(), chemin: chemin.clone(), avant: avant.clone(), apres: derniere.clone(), devinee: devinee.clone() };
        return historique::fondre(atelier, premiere.clone(), seconde, if avant == derniere { Vec::new() } else { vec![ensemble] });
    }
    Ok(())
}

impl Demande {
    fn faire(&self, regie: &Regie, arret: &AtomicBool) -> Result<Option<Id>, Erreur> {
        let Origine { atelier, racine, video } = &self.origine;
        let jpeg = fabriquer(&regie.medias.programmes, &self.chemin, &self.image.as_deref().map_or(Depart::Instant(self.instant_s), Depart::Image), arret)?;
        let sources = regie.etat()?.sources();
        let ancienne = self.origine.rouvrir(&regie.etat, &regie.lieux.donnees, |atelier| {
            Ok(a_remplacer(atelier.video(video)?).and_then(|a| montages::a_remplacer(atelier, &sources, racine, a)))
        })?;
        // Les deux gardées avant que rien ne change : annuler rend l'une, rétablir rend l'autre.
        let avant = ancienne.as_ref().and_then(|a| Some((a, lire_borne(&resoudre_dans(racine, &a.chemin).ok()?, couvertures::OCTETS).ok()?)));
        let avant = avant.map(|(a, octets)| (a, empreinte(&octets), octets)).filter(|(a, lue, _)| a.empreintes.contains(lue));
        let avant = avant.map(|(a, lue, octets)| couvertures::garder(atelier, video, &octets).map(|_| Version { element: a.element.clone().filter(|_| a.empreintes.last() == Some(&lue)), empreinte: lue })).transpose()?;
        let ancienne = ancienne.map(|mut a| {
            couvertures::faire_place(atelier, video, &mut a.empreintes);
            a
        });
        let neuve = Version { empreinte: couvertures::garder_neuve(atelier, video, &jpeg)?, element: self.element.clone() };
        let fabrication = Fabrication { racine, depart: &self.video, terminaison: COUVERTURE, ancienne: ancienne.as_ref() };
        let en_cours = fabrication.commencer()?;
        File::create_new(en_cours.chemin()).and_then(|mut f| f.write_all(&jpeg)).map_err(disque)?;
        let repere = repere(en_cours.chemin()).map_err(disque)?;
        let dite = Neuve { empreinte: neuve.empreinte.clone(), depart: None, reglages: String::new(), element: self.element.clone() };
        let mut action = None;
        let installee = fabrication.installer(en_cours, dite, &regie.medias.cache, arret, |fabrique| {
            // Sous un autre nom, elle n'a rien remplacé.
            let avant = avant.clone().filter(|_| ancienne.as_ref().is_some_and(|a| a.chemin == fabrique.chemin));
            action = Some(self.origine.rouvrir(&regie.etat, &regie.lieux.donnees, |atelier| self.noter(atelier, fabrique, &repere, [avant, Some(neuve.clone())]))?);
            Ok(())
        });
        if action.is_some() {
            regie.annonces.dire(Evenement::Videos { videos: Some(vec![video.clone()]) });
        }
        diffuser(&regie.etat, &regie.annonces);
        installee.map(|_| action.flatten())
    }

    fn noter(&self, atelier: &mut Atelier, fabrique: Fabrique, repere: &Repere, [avant, apres]: [Option<Version>; 2]) -> Result<Option<Id>, Erreur> {
        let video = &self.origine.video;
        let mut fiche = atelier.video(video)?.clone();
        if couvertures::choisie(&fiche, &fabrique.chemin) {
            return Err(change_ailleurs());
        }
        let chemin = fabrique.chemin.clone();
        let montree = fiche.pieces.insert(Role::Couverture, Piece { chemin: chemin.clone(), repere: repere.clone(), choisi: false });
        fiche.ecartes.remove(&Role::Couverture);
        fiche.fabriques.insert(Role::Couverture, fabrique);
        // Une couverture choisie revient avec la fiche ; une couverture devinée n'est pas un choix, et n'y est pas gardée.
        let devinee = montree.filter(|p| !p.choisi && compose(&p.chemin) != compose(&chemin));
        // La même image au même endroit : il n'y a rien à rendre.
        let defaire = if avant == apres { Vec::new() } else { vec![Defaire::Couverture { video: video.clone(), chemin, avant, apres: apres.clone(), devinee }] };
        if auteur() == Auteur::Ia {
            fondre(atelier, video)?;
        }
        let action = inscrire(atelier, Entree::nouvelle(dit!("Couverture fabriquée"), Some(video.clone()), defaire), vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))])?;
        ranger_plus_tard(couvertures::borner(atelier, video, apres.as_ref().map(|v| v.empreinte.as_str())));
        Ok(action)
    }
}
