//! Mettre en face les fiches d'une source et ce qu'il y a sur le disque. Ne décide que de ce qui est sûr, n'écrit rien.
use super::fil::suivre;
use super::proposition::{a_des_videos, unites, Unite};
use super::releve::{lignee, relever, Fichier, ENTREES_MAX, NIVEAUX_MAX};
use super::reperes::Reperes;
use super::terrain::Terrain;
use crate::chemins::resoudre_dans;
use crate::fiches;
use crate::horloge::{maintenant, nouvel_id};
use crate::reconnaitre::{compose, genre, roles};
use regie_formats::{Decoupe, Erreur, Etape, Fabrique, Fiche, Genre, Id, Piece, Role, Source, VERSION_FICHE};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

#[derive(Default)]
pub(crate) struct Rapproche {
    /// Un fichier a changé de place ou de rôle.
    pub changees: Vec<Fiche>,
    /// Seul le contenu d'un fichier a changé : rien que l'utilisateur ait à voir.
    pub reperes_seuls: Vec<Fiche>,
    pub nouvelles: Vec<Fiche>,
    /// Vidéos nouvelles restées dehors, faute de place dans l'atelier.
    pub en_trop: usize,
    pub retrouvees: u32,
    pub introuvables: u32,
    /// Fichiers des fiches qui sont là, retrouvés compris.
    pub presents: u32,
    /// Ses vidéos sont des sons.
    pub podcast: bool,
}

/// Les rôles reconnus sans la version finale de Régie, qui, plus récente, passerait pour la vidéo à regarder.
/// Sa couverture n'est pas écartée : tant que la fiche la montre, elle garde sa place (`redeviner`), et une fois annulée,
/// une image posée sous le même nom est celle de l'utilisateur.
fn reconnus<'f>(dossier: &str, fichiers: &[&'f Fichier], fabriques: &BTreeMap<Role, Fabrique>) -> BTreeMap<Role, &'f Fichier> {
    let siens: HashSet<_> = fabriques.iter().filter(|(role, _)| **role != Role::Couverture).map(|(_, f)| compose(&f.chemin)).collect();
    roles(dossier, &fichiers.iter().copied().filter(|f| !siens.contains(&compose(&f.chemin))).collect::<Vec<_>>())
}

/// Les rôles que l'utilisateur n'a ni choisis ni vidés suivent ce qu'on reconnaît aujourd'hui dans le dossier.
/// Un rôle qu'on ne reconnaît plus garde son fichier : rien n'est retiré d'une fiche.
fn redeviner(fiche: &mut Fiche, unite: &Unite<'_>, reconnus: &BTreeMap<Role, &Fichier>, reperes: &mut Reperes) {
    // Ce que Régie a fabriqué garde sa place tant que le fichier est là : un export voisin ne la prend pas.
    let fabrique = |piece: &Piece| {
        let chemin = compose(&piece.chemin);
        fiche.fabriques.values().any(|f| compose(&f.chemin) == chemin) && unite.fichiers.iter().any(|f| compose(&f.chemin) == chemin)
    };
    let gardes: HashSet<Role> = fiche.pieces.iter().filter(|(_, p)| fabrique(p)).map(|(role, _)| *role).collect();
    for (role, reconnu) in reconnus {
        let fige = gardes.contains(role) || fiche.ecartes.contains(role) || fiche.pieces.get(role).is_some_and(|p| p.choisi || p.chemin == reconnu.chemin);
        if !fige {
            fiche.pieces.insert(*role, Piece { chemin: reconnu.chemin.clone(), repere: reperes.ou_inconnu(reconnu), choisi: false });
        }
    }
}

/// Ce que Régie regarderait d'elle-même dans le sous-dossier d'une vidéo, tel qu'il est maintenant.
pub(crate) fn a_regarder(racine: &Path, fiche: &Fiche) -> Result<Option<Piece>, Erreur> {
    let releve = relever(racine, &resoudre_dans(racine, &fiche.dossier)?, NIVEAUX_MAX, ENTREES_MAX)?;
    let reconnu = reconnus(&fiche.dossier, &releve.fichiers.iter().collect::<Vec<_>>(), &fiche.fabriques).remove(&Role::Regarder);
    Ok(reconnu.map(|f| Piece { chemin: f.chemin.clone(), repere: Reperes::new(racine.into()).ou_inconnu(f), choisi: false }))
}

pub(super) fn nouvelle(source: &Id, unite: &Unite<'_>, reperes: &mut Reperes) -> Fiche {
    let pieces: BTreeMap<Role, Piece> = unite.pieces.iter().map(|(role, f)| (*role, Piece { chemin: f.chemin.clone(), repere: reperes.ou_inconnu(f), choisi: false })).collect();
    let le = maintenant();
    Fiche {
        version: VERSION_FICHE, id: nouvel_id(), revision: 0, titre: unite.titre.clone(), source: source.clone(), dossier: unite.dossier.to_owned(),
        pieces, ecartes: Default::default(), etape: Etape::ATrier, retours: Vec::new(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), sorties: Default::default(), idee: None, accroche: None, creee_le: le.clone(), modifiee_le: le,
    }
}

fn memes_fichiers(a: &Fiche, b: &Fiche) -> bool {
    let nus = |f: &Fiche| f.pieces.iter().map(|(role, p)| (*role, p.chemin.clone(), p.choisi)).collect::<Vec<_>>();
    a.dossier == b.dossier && nus(a) == nus(b)
}

/// `places` : combien de vidéos l'atelier peut encore recevoir.
pub(crate) fn rapprocher(source: &Source, fiches: &[&Fiche], terrain: &Terrain<'_>, reperes: &mut Reperes, places: usize) -> Rapproche {
    if source.de_sons() {
        return Rapproche::default();
    }
    let est_un_son = |f: &Fiche| f.pieces.get(&Role::Regarder).is_some_and(|p| genre(Path::new(&p.chemin)) == Genre::Son);
    // Ce que la source était à l'ajout le reste : une vidéo n'écarte pas les podcasts, des vidéos parties n'y font pas entrer les musiques.
    let sons = if fiches.is_empty() { !a_des_videos(terrain.releve) } else { fiches.iter().any(|f| est_un_son(f)) };
    let mut rendu = Rapproche { podcast: sons, ..Default::default() };
    let ignores: HashSet<_> = source.ignores.iter().map(|i| compose(i)).collect();
    // Un dossier ignoré l'est avec tout ce qu'il contient.
    let ignore = |chemin: &str| lignee(&compose(chemin)).any(|c| ignores.contains(c));
    let mut suivies = suivre(fiches, source.decoupe, terrain, reperes, &mut rendu, ignore);
    let connus = suivies.iter().map(|f| Cow::Owned(compose(&f.dossier).into_owned())).chain(ignores.iter().cloned()).filter(|d| !d.is_empty()).collect();
    let (trouvees, _) = unites(terrain.releve, source.decoupe, sons, &connus);
    match source.decoupe {
        Decoupe::Dossier => {
            let par_dossier: HashMap<&str, &Unite<'_>> = trouvees.iter().map(|u| (u.dossier, u)).collect();
            for fiche in &mut suivies {
                if let Some(unite) = par_dossier.get(fiche.dossier.as_str()) {
                    redeviner(fiche, unite, &reconnus(unite.dossier, &unite.fichiers, &fiche.fabriques), reperes);
                }
            }
        }
        Decoupe::Fichier => {
            let par_video: HashMap<_, &Unite<'_>> = trouvees.iter().filter_map(|u| Some((compose(&u.pieces.get(&Role::Regarder)?.chemin), u))).collect();
            for fiche in &mut suivies {
                // La vidéo, elle, ne change jamais toute seule : seul ce qui porte son nom vient la rejoindre.
                let unite = fiches::fichiers(fiche).find_map(|c| par_video.get(&compose(c)).copied());
                if let Some(unite) = unite {
                    let autour = unite.pieces.iter().filter(|(role, _)| **role != Role::Regarder).map(|(role, f)| (*role, *f)).collect();
                    redeviner(fiche, unite, &autour, reperes);
                }
            }
        }
    }
    let dossiers: HashSet<_> = suivies.iter().map(|f| compose(&f.dossier)).collect();
    let pris: HashSet<_> = suivies.iter().flat_map(fiches::fichiers).map(compose).collect();
    let deja = |unite: &Unite<'_>| {
        let dossier = compose(unite.dossier);
        match source.decoupe {
            // Un sous-dossier où l'on n'a fait que déplacer des vidéos déjà suivies n'en est pas une nouvelle.
            Decoupe::Dossier => ignore(unite.dossier) || dossiers.contains(&dossier) || unite.fichiers.iter().filter(|f| f.media()).all(|f| pris.contains(&compose(&f.chemin))),
            Decoupe::Fichier => unite.fichiers.iter().filter(|f| f.media()).any(|f| ignore(&f.chemin) || pris.contains(&compose(&f.chemin))),
        }
    };
    let neuves: Vec<&Unite<'_>> = trouvees.iter().filter(|u| !deja(u)).collect();
    rendu.en_trop = neuves.len().saturating_sub(places);
    rendu.nouvelles = neuves.into_iter().take(places).map(|u| nouvelle(&source.id, u, reperes)).collect();
    for (suivie, avant) in suivies.into_iter().zip(fiches).filter(|(suivie, avant)| suivie != **avant) {
        if memes_fichiers(&suivie, avant) { rendu.reperes_seuls.push(suivie) } else { rendu.changees.push(suivie) }
    }
    rendu
}
