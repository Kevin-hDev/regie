//! « Monter » : la vidéo devient le premier plan de son montage, et la musique que Régie y posait en devient les pistes. Aucun fichier
//! ne bouge.
use super::garder::lire;
use super::temps::{calee, caler_le_son};
use super::{de_la_bibliotheque, vide, MontageResume};
use crate::atelier::Atelier;
use crate::chemins::resoudre_dans;
use crate::erreurs::{change_ailleurs, disque, refus};
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::nouvel_id;
use crate::pose::fiche::depart;
use crate::pose::regarder_le_depart;
use crate::reperes::repere;
use crate::Regie;
use regie_formats::bornes::{CADENCES, PHOTO_S};
use regie_formats::{CadragePlan, ChoixMusique, CodeErreur, Couleurs, Coupe, Erreur, Evenement, Fait, Fiche, FormatMontage, Genre, GenreTravail, Id, MediaMontage, Mesures, ModeCadrage, Montage, Musique, OrigineMedia, PisteMontage, Plan, Proportions, Rayon, Volume};
use regie_langues::dit;
use std::collections::BTreeSet;
use std::path::Path;

/// Largeur sur hauteur.
const RAPPORTS: [(Proportions, f64); 4] = [(Proportions::Vertical, 9.0 / 16.0), (Proportions::Portrait, 4.0 / 5.0), (Proportions::Carre, 1.0), (Proportions::Horizontal, 16.0 / 9.0)];

pub(crate) fn monter(regie: &Regie, video: Id) -> Result<Fait, Erreur> {
    let donnees = &regie.lieux.donnees;
    let (fiche, sources) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(donnees)?;
        let fiche = atelier.video(&video)?.clone();
        if super::est_sortie(&fiche, atelier.montages.get(&video).map(MontageResume::trace)) {
            let fait = super::sortir::remettre(atelier, &video)?;
            etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
            return Ok(fait);
        }
        if lire(&atelier.racine, &video)?.is_some() {
            return Ok(Fait { action: None });
        }
        (fiche, sources)
    };
    // Mesuré sans le verrou : un disque lent n'arrête pas le reste de Régie.
    let film = depart(&fiche).map(|chemin| le_film(regie, &sources.racine(&fiche.source)?, &fiche, chemin)).transpose()?;

    let etat = &mut *regie.etat()?;
    let atelier = etat.atelier(donnees)?;
    let mut actuelle = atelier.video(&video)?.clone();
    if lire(&atelier.racine, &video)?.is_some() {
        return Ok(Fait { action: None });
    }
    if (&actuelle.source, depart(&actuelle)) != (&fiche.source, depart(&fiche)) {
        return Err(change_ailleurs());
    }
    let mut montage = vide(video.clone());
    if let Some(film) = film {
        montage.format = FormatMontage { fond: montage.format.fond, ..le_plus_proche(&film.mesures, montage.format) };
        montage.plans.push(premier_plan(&film, montage.format));
        montage.medias.push(film);
    }
    let mut changements = Vec::new();
    // Une musique que l'utilisateur a choisi de ne pas poser ne doit pas s'entendre pour autant.
    if actuelle.musique.choix == ChoixMusique::Ici {
        poser_les_pistes(atelier, &mut montage, std::mem::take(&mut actuelle.musique))?;
        changements.push(Changement::Fiche(video.clone(), Some(Box::new(actuelle))));
    }
    changements.push(Changement::Montage(video.clone(), Some(Box::new(montage))));
    let action = inscrire(atelier, Entree::nouvelle(dit!("Montage créé"), Some(video.clone()), Vec::new()), changements)?;
    etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
    Ok(Fait { action })
}

fn le_film(regie: &Regie, racine: &Path, fiche: &Fiche, relatif: &str) -> Result<MediaMontage, Erreur> {
    let chemin = resoudre_dans(racine, relatif)?;
    regarder_le_depart(&chemin)?;
    let illisible = || dit!("Ce fichier ne se lit pas : il est abîmé, ou pas fini d'écrire.");
    // Quelqu'un regarde l'écran : un lot de mesures en route ne le fait pas attendre.
    let mesures = regie.travaux.sans_attendre(GenreTravail::Mesurer, |suivi| regie.medias.mesurer_un(&chemin, suivi.arret).map_err(|e| e.dire(illisible())))?;
    if mesures.codec_video.is_none() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier n'a pas d'image. Désigne d'abord la vidéo à regarder.")));
    }
    let origine = OrigineMedia::Fichier { source: fiche.source.clone(), chemin: relatif.into(), repere: repere(&chemin).map_err(disque)? };
    let nom = relatif.rsplit('/').next().unwrap_or(relatif).into();
    Ok(MediaMontage { id: nouvel_id(), origine, nom, genre: Genre::Video, mesures })
}

/// Sans mesure, celui de départ.
fn le_plus_proche(mesures: &Mesures, depart: FormatMontage) -> FormatMontage {
    let ecart = |rapport: f64, propose: f64| (rapport / propose).ln().abs();
    let rapport = mesures.largeur.zip(mesures.hauteur).filter(|(l, h)| *l > 0 && *h > 0).map(|(l, h)| f64::from(l) / f64::from(h));
    let proportions = rapport.and_then(|r| RAPPORTS.into_iter().min_by(|(_, a), (_, b)| ecart(r, *a).total_cmp(&ecart(r, *b)))).map_or(depart.proportions, |(p, _)| p);
    let loin = |cadence: u32, mesuree: f64| (f64::from(cadence) - mesuree).abs();
    let images_par_s = mesures.images_par_s.and_then(|m| CADENCES.into_iter().min_by(|a, b| loin(*a, m).total_cmp(&loin(*b, m)))).unwrap_or(depart.images_par_s);
    FormatMontage { proportions, images_par_s, ..depart }
}

pub(super) fn premier_plan(film: &MediaMontage, format: FormatMontage) -> Plan {
    let cadrage = CadragePlan { mode: ModeCadrage::Remplir, zoom: 1.0, rotation: 0.0, x: 0.0, y: 0.0, opacite: 1.0, miroir: false, coupe: Coupe::default() };
    let duree_s = if film.genre == Genre::Image { PHOTO_S } else { film.mesures.duree_s };
    Plan {
        id: nouvel_id(),
        media: film.id.clone(),
        debut_s: 0.0,
        duree_s: calee(format, duree_s),
        vitesse: 1.0,
        garder_hauteur: true,
        cadrage,
        mouvement: None,
        couleurs: Couleurs::default(),
        transition: None,
        volume: Volume::Constant(0.0),
        fondu_debut_s: 0.0,
        fondu_fin_s: 0.0,
        muet: false,
        compte_comme_voix: true,
    }
}

fn poser_les_pistes(atelier: &Atelier, montage: &mut Montage, musique: Musique) -> Result<(), Erreur> {
    for id in musique.elements() {
        montage.medias.push(de_la_bibliotheque(atelier, id)?);
    }
    for mut piste in musique.pistes {
        piste.parties.iter_mut().for_each(|partie| caler_le_son(montage.format, partie));
        let rayons: BTreeSet<Rayon> = piste.parties.iter().filter_map(|p| atelier.elements.par_id.get(&p.morceau)).map(|e| e.rayon).collect();
        // Mélangée, ou à une autre vitesse, elle ne peut être que de la musique : les deux autres sortes ne s'étirent pas.
        let sorte = rayons.first().copied().filter(|_| rayons.len() == 1 && piste.parties.iter().all(|p| p.vitesse == 1.0)).unwrap_or(Rayon::Musique);
        montage.pistes.push(PisteMontage { id: piste.id, sorte, coupee: piste.coupee, parties: piste.parties });
    }
    super::changer::ranger(montage);
    Ok(())
}
