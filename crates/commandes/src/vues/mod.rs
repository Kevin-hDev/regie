//! Ce que les écrans montrent d'une vidéo : sa fiche, et l'état de son fichier à cet instant.
//! L'état se copie sous le verrou, les fichiers se regardent sans lui.
mod detail;

pub(crate) use detail::video;

use crate::controle::{pret, Examen, Regles};
use crate::etapes::{a_controler, a_ecrire, manquants, Constate};
use crate::etat::Racines;
use crate::fabriques::fraicheur::Lecture;
use crate::medias::{Connu, Demande};
use crate::montages::est_sortie;
use crate::pose;
use crate::reconnaitre::affichable;
use crate::sources::{dans_le_nuage, Trace};
use crate::{chemins, Regie};
use regie_formats::{Erreur, EtatFichier, EtatPose, EtatRetour, Evenement, Fiche, Id, ListeEtapes, Role, SortieVue, VideoVue};
use std::collections::BTreeMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};

/// Le fichier réel d'un rôle, s'il est là et dans sa source.
fn fichier_de(racine: &Path, fiche: &Fiche, role: Role) -> Option<(PathBuf, Metadata)> {
    let chemin = chemins::resoudre_dans(racine, &fiche.pieces.get(&role)?.chemin).ok()?;
    let infos = chemin.metadata().ok().filter(|m| m.is_file())?;
    Some((chemin, infos))
}

/// Désigné mais vide, un script reste à écrire. Absent ou hors d'atteinte, rien ne dit qu'il l'est.
fn ecrit(racine: Option<&Path>, fiche: &Fiche) -> bool {
    racine.and_then(|racine| fichier_de(racine, fiche, Role::Script)).is_none_or(|(_, infos)| infos.len() > 0)
}

/// Ce qui se voit d'un coup d'œil sur le disque, avant toute mesure.
struct Aspect {
    etat: EtatFichier,
    couverture: Option<(PathBuf, Trace)>,
    demande: Option<Demande>,
}

fn regarder(fiche: &Fiche, racine: Option<&Path>) -> Aspect {
    let sans = |etat| Aspect { etat, couverture: None, demande: None };
    let principal = [Role::Regarder, Role::Finale].into_iter().find(|r| fiche.pieces.contains_key(r));
    let Some(racine) = racine else { return sans(if principal.is_some() { EtatFichier::SourceAbsente } else { EtatFichier::Aucun }) };
    let couverture = fichier_de(racine, fiche, Role::Couverture).filter(|(chemin, infos)| affichable(chemin) && !dans_le_nuage(infos)).map(|(chemin, infos)| (chemin, Trace::new(&infos)));
    let Some(principal) = principal else { return Aspect { couverture, ..sans(EtatFichier::Aucun) } };
    let Some((chemin, infos)) = fichier_de(racine, fiche, principal) else { return Aspect { couverture, ..sans(EtatFichier::Introuvable) } };
    if dans_le_nuage(&infos) {
        return Aspect { couverture, ..sans(EtatFichier::DansLeNuage) };
    }
    let demande = Demande { chemin, trace: Trace::new(&infos), video: Some(fiche.id.clone()), affiche: couverture.is_none() };
    Aspect { etat: EtatFichier::Present, couverture, demande: Some(demande) }
}

fn assembler(regie: &Regie, examen: Examen<'_>, listes: &[ListeEtapes], aspect: Aspect, connu: Connu, montage: Option<&str>) -> VideoVue {
    let Examen { fiche, pose, racine, .. } = examen;
    let constate = Constate { pose, ecrit: a_ecrire(fiche, listes) && ecrit(racine, fiche), prete: a_controler(fiche, listes) && pret(regie, examen), montage: montage.is_some() };
    let refaite = || Some(Evenement::Videos { videos: Some(vec![fiche.id.clone()]) });
    VideoVue {
        id: fiche.id.clone(),
        titre: fiche.titre.clone(),
        source: fiche.source.clone(),
        dossier: fiche.dossier.clone(),
        etape: fiche.etape.clone(),
        fichier: if connu.en_ecriture { EtatFichier::EnEcriture } else { aspect.etat },
        mesures: connu.mesures,
        affiche: aspect.couverture.map(|(chemin, trace)| regie.medias.adresse_de(chemin, trace, refaite())).or(connu.affiche),
        retours_ouverts: fiche.retours.iter().filter(|r| r.etat == EtatRetour::Ouvert).count() as u32,
        sorties: fiche.sorties.iter().map(|(&reseau, s)| SortieVue { reseau, prevue_le: s.prevue_le.clone(), sortie_le: s.sortie_le.clone(), lien: s.lien.clone() }).collect(),
        manque: manquants(fiche, listes, constate),
        montage: montage.is_some(),
        hors_montages: est_sortie(fiche, montage),
        modifiee_le: fiche.modifiee_le.clone(),
    }
}

/// `montees` : celles qui ont un montage. `lecture` : `Vite` pour une liste, `Entiere` pour une seule vidéo.
fn voir(regie: &Regie, fiches: &[Fiche], montees: &BTreeMap<Id, String>, listes: &[ListeEtapes], regles: &Regles, racines: &mut Racines, lecture: Lecture) -> Vec<(VideoVue, EtatPose)> {
    let mut aspects: Vec<Aspect> = fiches.iter().map(|f| regarder(f, racines.de(&f.source))).collect();
    let places: Vec<bool> = aspects.iter().map(|a| a.demande.is_some()).collect();
    let mut connus = regie.medias.connaitre(aspects.iter_mut().filter_map(|a| a.demande.take()).collect()).into_iter();
    let connus = places.into_iter().map(|demande| if demande { connus.next().unwrap_or_default() } else { Connu::default() });
    let vues = fiches.iter().zip(aspects).zip(connus).map(|((fiche, aspect), connu)| {
        let racine = racines.de(&fiche.source);
        let montage = montees.get(&fiche.id).map(String::as_str);
        let pose = pose::fiche::etat(fiche, montage, racine, &regie.medias.cache, lecture);
        (assembler(regie, Examen { regles, fiche, racine, pose }, listes, aspect, connu, montage), pose)
    });
    vues.collect()
}

pub(crate) fn videos(regie: &Regie) -> Result<Vec<VideoVue>, Erreur> {
    let (fiches, montees, listes, regles, sources) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let listes = atelier.fiche.listes.clone();
        let regles = Regles::de(atelier, atelier.fiches.par_id.values().filter(|f| a_controler(f, &listes)));
        (atelier.fiches.par_id.values().cloned().collect::<Vec<_>>(), pose::fiche::traces(&atelier.montages), listes, regles, sources)
    };
    Ok(voir(regie, &fiches, &montees, &listes, &regles, &mut Racines::new(sources), Lecture::Vite).into_iter().map(|(vue, _)| vue).collect())
}
