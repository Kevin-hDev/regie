//! « Ajouter » : des fichiers entrent dans un montage, mesurés, copiés s'il le faut, puis inscrits d'un seul geste annulable.
//! La demande est refusée tout de suite quand elle peut l'être ; le reste est un travail.
use super::apporter::{dossier, Apportes};
use super::copies::Preparation;
use super::garder::modifiables;
use super::poser::{composer, Ajoute};
use super::{de_la_bibliotheque, sans_montage};
use crate::atelier::Atelier;
use crate::chemins::resoudre_dans;
use crate::erreurs::{disque, fichier_introuvable, refus};
use crate::etat::{ouvrir, Sources};
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::horloge::nouvel_id;
use crate::medias::{illisible, mesurer, taille_vue};
use crate::noms::nettoyer;
use crate::pose::{fiche::depart, place};
use crate::reconnaitre::genre;
use crate::reperes::repere;
use crate::sources::{relatif, Depart, Ecart};
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::bornes::MEDIA_MAX_S;
use regie_formats::{AjoutMontage, CodeErreur, Erreur, Evenement, Fiche, Genre, GenreTravail, Id, MediaMontage, Mesures, OrigineMedia, Rayon, Travail};
use regie_langues::dit;
use std::path::{Path, PathBuf};

enum Trouve {
    /// Déjà dans un dossier de Régie : désigné, jamais copié.
    Designe { source: Id, relatif: String, depart: Depart },
    Apporte(Depart),
    Element(Box<Ajoute>),
}

struct Ajout {
    preparation: Preparation,
    video: Id,
    /// Le dossier de Régie au moment de la demande.
    atelier: PathBuf,
    trouves: Vec<Trouve>,
    /// La source de la vidéo et le dossier « médias » à côté d'elle, quand il y a à copier.
    dossier: Option<(Id, PathBuf)>,
    a_s: Option<f64>,
    remplace: Option<Id>,
}

pub(crate) fn ajouter(regie: &Regie, video: Id, ajouts: Vec<AjoutMontage>, copier: bool, a_s: Option<f64>, remplace: Option<Id>) -> Result<Travail, Erreur> {
    regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
    let ajout = Ajout::examiner(regie, video.clone(), ajouts, copier, a_s, remplace)?;
    regie.medias.travaux.lancer(GenreTravail::AjouterAuMontage, Some(video), None, move |suivi| ajout.faire(suivi).map(|()| None))
}

impl Ajout {
    fn examiner(regie: &Regie, video: Id, ajouts: Vec<AjoutMontage>, copier: bool, a_s: Option<f64>, remplace: Option<Id>) -> Result<Self, Erreur> {
        let preparation = Preparation::de(regie);
        let etat = &mut *regie.etat()?;
        let lieux = ajouts.iter().map(|a| match a {
            AjoutMontage::Lieu { lieu } => etat.autorisations.exiger(lieu).map(Some),
            _ => Ok(None),
        });
        let lieux = lieux.collect::<Result<Vec<_>, _>>()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let fiche = atelier.video(&video)?.clone();
        modifiables(&atelier.racine, &video)?.ok_or_else(sans_montage)?;
        let racines: Vec<(Id, PathBuf)> = atelier.fiche.sources.iter().filter_map(|s| Some((s.id.clone(), sources.racine(&s.id).ok()?))).collect();
        let trouver = |(ajout, lieu)| trouve(atelier, &racines, ajout, lieu, a_s.is_some() && remplace.is_none());
        let trouves = ajouts.into_iter().zip(lieux).map(trouver).collect::<Result<Vec<_>, _>>()?;
        let apportes: Vec<&Depart> = trouves.iter().filter_map(|t| if let Trouve::Apporte(depart) = t { Some(depart) } else { None }).collect();
        let dossier = if apportes.is_empty() {
            None
        } else if !copier {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier n'est pas dans un dossier de Régie. Copie-le, ou ajoute son dossier.")));
        } else {
            let parent = a_cote_de(&sources, &fiche)?;
            place::verifier(&[(&parent, apportes.iter().map(|d| d.trace.octets).sum())])?;
            Some((fiche.source.clone(), dossier(&parent)?))
        };
        Ok(Self { preparation, video, atelier: atelier.racine.clone(), trouves, dossier, a_s, remplace })
    }

    fn faire(self, suivi: &Suivi<'_>) -> Result<(), Erreur> {
        let Self { preparation, video, atelier, trouves, dossier, a_s, remplace } = self;
        // Tout est mesuré avant la première copie : un fichier refusé ne coûte rien.
        let mut mesures = Vec::with_capacity(trouves.len());
        for (rang, trouve) in trouves.iter().enumerate() {
            suivi.continuer()?;
            mesures.push(match trouve {
                Trouve::Designe { depart, .. } | Trouve::Apporte(depart) => Some(regarder(&preparation, depart, suivi)?),
                Trouve::Element(_) => None,
            });
            suivi.avancer((rang + 1) as f64 / (2 * trouves.len()) as f64);
        }
        let departs: Vec<&Depart> = trouves.iter().filter_map(|t| if let Trouve::Apporte(depart) = t { Some(depart) } else { None }).collect();
        let mut apportes = match &dossier {
            Some((_, dossier)) => Apportes::copier(dossier.clone(), &departs, suivi)?,
            None => Apportes::default(),
        };

        let mut etat = ouvrir(&preparation.etat)?;
        let sources = etat.sources();
        let ouvert = etat.atelier(&preparation.donnees)?;
        if ouvert.racine != atelier {
            return Err(refus(CodeErreur::ChangeAilleurs, dit!("Tu as changé de dossier de Régie pendant l'ajout. Ajoute à nouveau tes fichiers.")));
        }
        ouvert.video(&video)?;
        let avant = modifiables(&ouvert.racine, &video)?.ok_or_else(sans_montage)?;
        suivi.continuer()?;
        let mut ajoutes = Vec::with_capacity(trouves.len());
        let mut copie = 0;
        for (trouve, mesures) in trouves.iter().zip(mesures) {
            let (source, chemin, relatif, mesures) = match (trouve, mesures) {
                (Trouve::Element(ajoute), _) => {
                    ajoutes.push((**ajoute).clone());
                    continue;
                }
                (Trouve::Designe { source, relatif, depart }, Some(mesures)) => (source, depart.chemin.clone(), relatif.clone(), mesures),
                (Trouve::Apporte(depart), Some(mesures)) => {
                    let (source, _) = dossier.as_ref().ok_or_else(fichier_introuvable)?;
                    let chemin = apportes.nommer(copie, depart)?;
                    copie += 1;
                    let relatif = relatif(&sources.racine(source)?, &chemin).ok_or_else(indesignable)?;
                    (source, chemin, relatif, mesures)
                }
                _ => return Err(fichier_introuvable()),
            };
            if !ouvert.fiche.sources.iter().any(|s| s.id == *source) {
                return Err(refus(CodeErreur::SourceAbsente, dit!("Le dossier de cette vidéo n'est pas là. Branche le disque, ou désigne à nouveau le dossier.")));
            }
            let nom = relatif.rsplit('/').next().unwrap_or(&relatif).to_owned();
            let genre = match genre(&chemin) {
                Genre::Video if mesures.codec_video.is_none() => Genre::Son,
                genre => genre,
            };
            let origine = OrigineMedia::Fichier { source: source.clone(), repere: repere(&chemin).map_err(disque)?, chemin: relatif };
            let id = avant.medias.iter().find(|m| m.origine == origine).map_or_else(nouvel_id, |m| m.id.clone());
            ajoutes.push((MediaMontage { id, origine, nom, genre, mesures }, Rayon::Musique));
        }
        let (apres, nom) = composer(&avant, ajoutes, a_s, remplace.as_ref())?;
        let entree = Entree::nouvelle(nom, Some(video.clone()), Vec::new());
        let inscrite = inscrire(ouvert, entree, vec![Changement::Montage(video.clone(), Some(Box::new(apres)))]);
        if inscrite.is_ok() || en_suspens(ouvert) {
            apportes.garder();
        }
        inscrite?;
        drop(etat);
        preparation.medias.annoncer(Evenement::Videos { videos: Some(vec![video.clone()]) });
        // L'ajout est fait : une préparation qui ne part pas ne le défait pas, l'écran la redemandera.
        if let Err(panne) = preparation.lancer(video, None) {
            suivi.noter("preparation_non_lancee", format!("{:?}", panne.code));
        }
        Ok(())
    }
}

fn indesignable() -> Erreur {
    refus(CodeErreur::HorsLimites, dit!("Ce fichier ne peut pas être désigné."))
}

fn trouve(atelier: &Atelier, racines: &[(Id, PathBuf)], ajout: AjoutMontage, lieu: Option<PathBuf>, se_pose: bool) -> Result<Trouve, Erreur> {
    let (source, chemin) = match ajout {
        AjoutMontage::Element { element } => {
            // Sans place, un son de la bibliothèque repartirait aussitôt.
            if !se_pose {
                return Err(refus(CodeErreur::DemandeInvalide, dit!("Un son de la bibliothèque se pose à un instant : glisse-le sur les pistes.")));
            }
            let media = de_la_bibliotheque(atelier, &element)?;
            let rayon = atelier.elements.par_id.get(&element).map_or(Rayon::Musique, |e| e.rayon);
            return Ok(Trouve::Element(Box::new((media, rayon))));
        }
        AjoutMontage::Fichier { source, chemin } => {
            let racine = racines.iter().find(|(id, _)| *id == source).map(|(_, racine)| racine);
            let racine = match racine {
                Some(racine) => racine.clone(),
                None => return Err(refus(CodeErreur::SourceAbsente, dit!("Le dossier de cette vidéo n'est pas là. Branche le disque, ou désigne à nouveau le dossier."))),
            };
            (Some((source, racine.clone())), resoudre_dans(&racine, &chemin)?)
        }
        AjoutMontage::Lieu { .. } => {
            let chemin = dunce::canonicalize(lieu.ok_or_else(fichier_introuvable)?).map_err(|_| fichier_introuvable())?;
            // La plus proche : une source peut être dans une autre.
            let source = racines.iter().filter(|(_, racine)| chemin.starts_with(racine)).max_by_key(|(_, racine)| racine.as_os_str().len());
            (source.cloned(), chemin)
        }
    };
    let rien_d_autre = || refus(CodeErreur::DemandeInvalide, dit!("Un montage prend des vidéos, des photos et des sons, rien d'autre."));
    let sorte = Some(genre(&chemin)).filter(|g| matches!(g, Genre::Video | Genre::Son | Genre::Image)).ok_or_else(rien_d_autre)?;
    let mut depart = Depart::lire(chemin).map_err(|ecart| match ecart {
        Ecart::Absent => fichier_introuvable(),
        Ecart::PasUnFichier => rien_d_autre(),
        Ecart::EnLigne => refus(CodeErreur::FichierIllisible, dit!("Un de ces fichiers est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence.")),
    })?;
    if let Some((source, racine)) = source {
        let relatif = relatif(&racine, &depart.chemin).ok_or_else(indesignable)?;
        return Ok(Trouve::Designe { source, relatif, depart });
    }
    if sorte == Genre::Son {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Un son venu d'ailleurs entre d'abord dans la bibliothèque. Ajoute-le là, puis pose-le.")));
    }
    depart.nom = nettoyer(&depart.nom);
    Ok(Trouve::Apporte(depart))
}

/// Le dossier du fichier de la vidéo, sinon celui de la vidéo.
fn a_cote_de(sources: &Sources, fiche: &Fiche) -> Result<PathBuf, Erreur> {
    let film = depart(fiche).and_then(|chemin| sources.fichier(fiche, chemin).ok()).and_then(|chemin| chemin.parent().map(Path::to_owned));
    match film {
        Some(dossier) => Ok(dossier),
        None if fiche.dossier.is_empty() => sources.racine(&fiche.source),
        None => sources.fichier(fiche, &fiche.dossier),
    }
}

/// Mesuré sur l'original, sans le verrou.
fn regarder(preparation: &Preparation, depart: &Depart, suivi: &Suivi<'_>) -> Result<Mesures, Erreur> {
    let (programmes, chemin) = (&preparation.medias.programmes, &depart.chemin);
    let dire = |e: crate::programmes::Echec| e.dire(illisible());
    if genre(chemin) == Genre::Image {
        let (largeur, hauteur) = taille_vue(programmes, chemin, suivi.arret).map_err(dire)?;
        return Ok(Mesures { duree_s: 0.0, largeur: Some(largeur), hauteur: Some(hauteur), images_par_s: None, codec_video: None, codec_son: None });
    }
    let mesures = mesurer(programmes, chemin, suivi.arret).map_err(dire)?;
    if mesures.duree_s > MEDIA_MAX_S {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier dure plus de quatre heures. Coupe-le d'abord.")));
    }
    Ok(mesures)
}
