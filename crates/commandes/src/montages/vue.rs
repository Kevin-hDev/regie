//! Un montage tel que la page le reçoit.
use super::prets::{bande_vue, chercher, Original, Situe, SonPret};
use super::garder::{ouvrir, Lecture};
use super::voix::{parlantes, passages, Parle};
use super::reprendre::la_derniere_lisible;
use crate::bibliotheque::fichier;
use crate::chemins::resoudre_dans;
use crate::atelier::Atelier;
use crate::chemins::lire_borne;
use crate::etat::{Racines, Sources};
use crate::medias::Medias;
use crate::sources::{dans_le_nuage, Trace};
use crate::Regie;
use regie_formats::bornes::MONTAGE_MAX_S;
use regie_formats::{Element, Erreur, EtatFichier, Id, MediaMontage, MediaVu, Montage, MontageLu, MontageVu, OrigineMedia, SonVu, VERSION_MONTAGE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Un niveau toutes les 10 ms, pour le plus long montage et la plus lente des vitesses.
const NIVEAUX_MAX: u64 = (MONTAGE_MAX_S * 200.0) as u64;

/// Un montage lu sous le verrou, et de quoi trouver ses fichiers une fois le verrou rendu.
pub(super) struct Ouvert {
    pub montage: Montage,
    racine: PathBuf,
    elements: BTreeMap<Id, Element>,
    racines: Racines,
}

impl Ouvert {
    pub(super) fn new(atelier: &Atelier, montage: Montage, sources: Sources) -> Self {
        let elements = montage.medias.iter().filter_map(|m| Some((m.id.clone(), atelier.elements.par_id.get(&m.id)?.clone()))).collect();
        Self { montage, racine: atelier.racine.clone(), elements, racines: Racines::new(sources) }
    }

    /// Dans l'ordre des médias : le fichier de départ de chacun, `None` s'il n'est pas lisible ici.
    pub(super) fn situer_tous(&mut self) -> Vec<Option<Situe>> {
        self.situations().into_iter().map(Result::ok).collect()
    }

    fn situations(&mut self) -> Vec<Result<Situe, EtatFichier>> {
        // Une fois pour toutes : la bibliothèque se cherche depuis un chemin réel.
        let racine = dunce::canonicalize(&self.racine).unwrap_or_else(|_| self.racine.clone());
        let Self { montage, elements, racines, .. } = self;
        montage.medias.iter().map(|m| situer(m, &racine, elements.get(&m.id), racines)).collect()
    }
}

pub(crate) fn voir(regie: &Regie, video: &Id) -> Result<MontageLu, Erreur> {
    let mut ouvert = {
        let etat = &mut *regie.etat()?;
        let (donnees, sources) = (&regie.lieux.donnees, etat.sources());
        let atelier = etat.atelier(donnees)?;
        atelier.video(video)?;
        let montage = match ouvrir(&atelier.racine, video)? {
            Lecture::Aucun => return Ok(MontageLu::Aucun {}),
            Lecture::TropRecent => return Ok(MontageLu::TropRecent {}),
            Lecture::Illisible => return Ok(MontageLu::Illisible { sauvegarde: la_derniere_lisible(etat, donnees, video)?.map(|(nom, _)| nom) }),
            Lecture::Lu(montage) => montage,
        };
        Ouvert::new(atelier, *montage, sources)
    };
    Ok(MontageLu::Ouvert { vu: Box::new(montrer(&regie.medias, &mut ouvert)) })
}

/// Le montage avec ce qui est déjà prêt : ce qui ne l'est pas n'est pas là.
fn montrer(medias: &Medias, ouvert: &mut Ouvert) -> MontageVu {
    let situations = ouvert.situations();
    let montage = &ouvert.montage;
    let (mut vus, mut sons, mut a_preparer) = (BTreeMap::new(), Vec::new(), 0);
    // Les niveaux prêts, par média et vitesse : la voix s'y cherche.
    let mut niveaux = Vec::new();
    for (media, situation) in montage.medias.iter().zip(situations) {
        let mut vu = MediaVu { fichier: EtatFichier::Present, legere: None, original: None, bande: None, panne: None };
        match situation {
            Err(etat) => vu.fichier = etat,
            Ok(situe) => {
                let pret = chercher(&medias.copies, montage, media, &situe);
                a_preparer += u32::from(!pret.complet && pret.panne.is_none());
                vu.legere = pret.legere.map(|p| medias.adresse(p));
                vu.original = match pret.original {
                    Original::Pas => None,
                    Original::Depart => Some(medias.adresse_de(situe.0.clone(), situe.1, None)),
                    Original::Copie(chemin) => Some(medias.adresse(chemin)),
                };
                vu.bande = pret.bande.map(|p| bande_vue(medias, p, media));
                vu.panne = pret.panne;
                for son in pret.sons {
                    if let Ok(octets) = lire_borne(&son.niveaux, NIVEAUX_MAX) {
                        niveaux.push((media.id.clone(), son.vitesse, son.garder_hauteur, octets));
                    }
                    let SonPret { vitesse, garder_hauteur, wav, niveaux } = son;
                    sons.push(SonVu { media: media.id.clone(), vitesse, garder_hauteur, adresse: medias.adresse(wav), niveaux: medias.adresse(niveaux) });
                }
            }
        }
        vus.insert(media.id.clone(), vu);
    }
    let parties = parlantes(montage);
    let parle: Vec<Parle<'_>> = parties.iter().filter_map(|partie| {
        let meme = |(media, vitesse, garder, _): &&(Id, f64, bool, Vec<u8>)| *media == partie.morceau && *vitesse == partie.vitesse && (*vitesse == 1.0 || *garder == partie.garder_hauteur);
        Some(Parle { partie, niveaux: &niveaux.iter().find(meme)?.3, duree_s: montage.media(&partie.morceau)?.mesures.duree_s })
    }).collect();
    let voix = passages(&parle, montage.duree_s());
    let lecture_seule = montage.version > VERSION_MONTAGE;
    MontageVu { montage: montage.clone(), medias: vus, sons, voix, a_preparer, lecture_seule }
}

pub(super) fn situer(media: &MediaMontage, atelier: &Path, element: Option<&Element>, racines: &mut Racines) -> Result<Situe, EtatFichier> {
    let chemin: Option<PathBuf> = match &media.origine {
        OrigineMedia::Fichier { source, chemin, .. } => match racines.de(source) {
            None => return Err(EtatFichier::SourceAbsente),
            Some(racine) => resoudre_dans(racine, chemin).ok(),
        },
        OrigineMedia::Bibliotheque {} => element.and_then(|e| fichier(atelier, e).ok()),
    };
    match chemin.and_then(|c| Some((c.metadata().ok()?, c))).filter(|(infos, _)| infos.is_file()) {
        None => Err(EtatFichier::Introuvable),
        Some((infos, _)) if dans_le_nuage(&infos) => Err(EtatFichier::DansLeNuage),
        Some((infos, chemin)) => Ok((chemin, Trace::new(&infos))),
    }
}
