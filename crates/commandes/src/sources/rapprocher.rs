//! Mettre en face les fiches d'une source et ce qu'il y a sur le disque. Ne décide que de ce qui est sûr, n'écrit rien.
use super::copies;
use super::fil::suivre;
use super::proposition::{a_des_videos, unites, Unite};
use super::releve::{lignee, relever, Fichier, ENTREES_MAX, NIVEAUX_MAX};
use super::reperes::Reperes;
use super::terrain::Terrain;
use crate::chemins::resoudre_dans;
use crate::fabriques::nom_du_son;
use crate::fiches;
use crate::montages::{self, Monte};
use crate::horloge::{maintenant, nouvel_id};
use crate::noms::nettoyer;
use crate::reconnaitre::{compose, genre, roles};
use regie_formats::{Decoupe, Erreur, Etape, Fiche, Genre, Id, Piece, Role, Source, VERSION_FICHE};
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
    /// Fichiers des montages retrouvés ailleurs.
    pub montes: Vec<Monte>,
}

fn noms(montes: &[Monte]) -> HashSet<Cow<'_, str>> {
    montes.iter().map(|m| compose(&m.chemin)).collect()
}

/// Le nom de la vidéo dont ce son est l'export, d'après le sien.
fn son_exporte(fichier: &Fichier) -> Option<&str> {
    nom_du_son(fichier.souche()).filter(|_| fichier.genre == Genre::Son)
}

/// Les rôles reconnus sans la version finale de Régie ni les sons exportés, qui, plus récents, passeraient pour la vidéo à regarder.
/// Sa couverture n'est pas écartée : tant que la fiche la montre, elle garde sa place (`redeviner`), et une fois annulée,
/// une image posée sous le même nom est celle de l'utilisateur.
/// Le fichier d'un montage ne prend aucun rôle que la fiche ne lui a pas déjà donné. `fiche` : rien pour une vidéo nouvelle, dont
/// aucun fichier ne vient de Régie.
fn reconnus<'f>(dossier: &str, fichiers: &[&'f Fichier], fiche: Option<&Fiche>, montes: &HashSet<Cow<'_, str>>) -> BTreeMap<Role, &'f Fichier> {
    let siens: HashSet<_> = fiche.iter().flat_map(|f| &f.fabriques).filter(|(role, _)| **role != Role::Couverture).map(|(_, f)| compose(&f.chemin)).collect();
    let deja: HashSet<_> = fiche.iter().flat_map(|f| f.pieces.values()).map(|p| compose(&p.chemin)).collect();
    let libre = |f: &&Fichier| {
        let chemin = compose(&f.chemin);
        let exporte = fiche.is_some() && son_exporte(f).is_some();
        !siens.contains(&chemin) && (!montes.contains(&chemin) && !exporte || deja.contains(&chemin))
    };
    roles(dossier, &fichiers.iter().copied().filter(libre).collect::<Vec<_>>())
}

/// Les rôles que l'utilisateur n'a ni choisis ni vidés suivent ce qu'on reconnaît aujourd'hui dans le dossier.
/// Un rôle qu'on ne reconnaît plus garde son fichier : rien n'est retiré d'une fiche.
fn redeviner(fiche: &mut Fiche, unite: &Unite<'_>, reconnus: &BTreeMap<Role, &Fichier>, reperes: &mut Reperes, montes: &HashSet<Cow<'_, str>>) {
    // Ce que Régie a fabriqué, ou dont un montage se sert, garde sa place tant que le fichier est là : un voisin ne la prend pas.
    let tenu = |piece: &Piece| {
        let chemin = compose(&piece.chemin);
        (montes.contains(&chemin) || fiche.fabriques.values().any(|f| compose(&f.chemin) == chemin)) && unite.fichiers.iter().any(|f| compose(&f.chemin) == chemin)
    };
    let gardes: HashSet<Role> = fiche.pieces.iter().filter(|(_, p)| tenu(p)).map(|(role, _)| *role).collect();
    for (role, reconnu) in reconnus {
        let fige = gardes.contains(role) || fiche.ecartes.contains(role) || fiche.pieces.get(role).is_some_and(|p| p.choisi || p.chemin == reconnu.chemin);
        if !fige {
            fiche.pieces.insert(*role, Piece { chemin: reconnu.chemin.clone(), repere: reperes.ou_inconnu(reconnu), choisi: false });
        }
    }
}

/// Ce que Régie regarderait d'elle-même dans le sous-dossier d'une vidéo, tel qu'il est maintenant.
pub(crate) fn a_regarder(atelier: &Path, racine: &Path, fiche: &Fiche, montes: &[Monte]) -> Result<Option<Piece>, Erreur> {
    let mut releve = relever(racine, &resoudre_dans(racine, &fiche.dossier)?, NIVEAUX_MAX, ENTREES_MAX)?;
    copies::ecarter(&mut releve, atelier, &fiche.source);
    let reconnu = reconnus(&fiche.dossier, &releve.fichiers.iter().collect::<Vec<_>>(), Some(fiche), &noms(montes)).remove(&Role::Regarder);
    Ok(reconnu.map(|f| Piece { chemin: f.chemin.clone(), repere: Reperes::new(racine.into()).ou_inconnu(f), choisi: false }))
}

pub(super) fn nouvelle(source: &Id, unite: &Unite<'_>, reperes: &mut Reperes) -> Fiche {
    let pieces: BTreeMap<Role, Piece> = unite.pieces.iter().map(|(role, f)| (*role, Piece { chemin: f.chemin.clone(), repere: reperes.ou_inconnu(f), choisi: false })).collect();
    let le = maintenant();
    Fiche {
        version: VERSION_FICHE, id: nouvel_id(), revision: 0, titre: unite.titre.clone(), source: source.clone(), dossier: unite.dossier.to_owned(),
        pieces, ecartes: Default::default(), etape: Etape::ATrier, retours: Vec::new(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), sorties: Default::default(), idee: None, accroche: None, hors_montages: None, creee_le: le.clone(), modifiee_le: le,
    }
}

fn memes_fichiers(a: &Fiche, b: &Fiche) -> bool {
    let nus = |f: &Fiche| f.pieces.iter().map(|(role, p)| (*role, p.chemin.clone(), p.choisi)).collect::<Vec<_>>();
    a.dossier == b.dossier && nus(a) == nus(b)
}

/// `places` : combien de vidéos l'atelier peut encore recevoir.
pub(crate) fn rapprocher(source: &Source, fiches: &[&Fiche], montes: &[Monte], terrain: &Terrain<'_>, reperes: &mut Reperes, places: usize) -> Rapproche {
    let mut montes = montes.to_vec();
    let ignores: HashSet<_> = source.ignores.iter().map(|i| compose(i)).collect();
    // Un dossier ignoré l'est avec tout ce qu'il contient.
    let ignore = |chemin: &str| lignee(&compose(chemin)).any(|c| ignores.contains(c));
    // Une source de sons n'a pas de fiches, mais un montage peut s'y servir.
    if source.de_sons() {
        return Rapproche { montes: montages::retrouver(&mut montes, &[], terrain, reperes, ignore), ..Default::default() };
    }
    let est_un_son = |f: &Fiche| f.pieces.get(&Role::Regarder).is_some_and(|p| genre(Path::new(&p.chemin)) == Genre::Son);
    // Ce que la source était à l'ajout le reste : une vidéo n'écarte pas les podcasts, des vidéos parties n'y font pas entrer les musiques.
    let sons = if fiches.is_empty() { !a_des_videos(terrain.releve) } else { fiches.iter().any(|f| est_un_son(f)) };
    let mut rendu = Rapproche { podcast: sons, ..Default::default() };
    let mut suivies = suivre(fiches, source.decoupe, terrain, reperes, &mut rendu, ignore);
    let renommes: Vec<_> = suivies.iter().zip(fiches).filter(|(s, a)| source.decoupe == Decoupe::Dossier && s.dossier != a.dossier).map(|(s, a)| (s.id.clone(), a.dossier.clone(), s.dossier.clone())).collect();
    rendu.montes = montages::retrouver(&mut montes, &renommes, terrain, reperes, ignore);
    let montes = noms(&montes);
    let connus = suivies.iter().map(|f| Cow::Owned(compose(&f.dossier).into_owned())).chain(ignores.iter().cloned()).filter(|d| !d.is_empty()).collect();
    let (trouvees, _) = unites(terrain.releve, source.decoupe, sons, &connus);
    match source.decoupe {
        Decoupe::Dossier => {
            let par_dossier: HashMap<&str, &Unite<'_>> = trouvees.iter().map(|u| (u.dossier, u)).collect();
            for fiche in &mut suivies {
                if let Some(unite) = par_dossier.get(fiche.dossier.as_str()) {
                    let roles = reconnus(unite.dossier, &unite.fichiers, Some(fiche), &montes);
                    redeviner(fiche, unite, &roles, reperes, &montes);
                }
            }
        }
        Decoupe::Fichier => {
            let par_video: HashMap<_, &Unite<'_>> = trouvees.iter().filter_map(|u| Some((compose(&u.pieces.get(&Role::Regarder)?.chemin), u))).collect();
            for fiche in &mut suivies {
                // La vidéo, elle, ne change jamais toute seule : seul ce qui porte son nom vient la rejoindre.
                let unite = fiches::fichiers(fiche).find_map(|c| par_video.get(&compose(c)).copied());
                if let Some(unite) = unite {
                    let pris_ailleurs = |role: &Role, f: &Fichier| montes.contains(&compose(&f.chemin)) && fiche.pieces.get(role).is_none_or(|p| p.chemin != f.chemin);
                    let autour = unite.pieces.iter().filter(|(role, f)| **role != Role::Regarder && !pris_ailleurs(role, f)).map(|(role, f)| (*role, *f)).collect();
                    redeviner(fiche, unite, &autour, reperes, &montes);
                }
            }
        }
    }
    let dossiers: HashSet<_> = suivies.iter().map(|f| compose(&f.dossier)).collect();
    let pris: HashSet<_> = suivies.iter().flat_map(fiches::fichiers).map(compose).chain(montes.iter().cloned()).collect();
    let titres: HashSet<_> = suivies.iter().map(|f| nettoyer(&f.titre)).collect();
    // Parmi des podcasts, le son exporté de l'un d'eux porte son titre : ce n'en est pas un de plus.
    let connu = |f: &Fichier| ignore(&f.chemin) || pris.contains(&compose(&f.chemin)) || son_exporte(f).is_some_and(|nom| titres.contains(compose(nom).as_ref()));
    let deja = |unite: &Unite<'_>| {
        let dossier = compose(unite.dossier);
        match source.decoupe {
            // Un sous-dossier où l'on n'a fait que déplacer des vidéos déjà suivies n'en est pas une nouvelle.
            Decoupe::Dossier => ignore(unite.dossier) || dossiers.contains(&dossier) || unite.fichiers.iter().filter(|f| f.media()).all(|f| pris.contains(&compose(&f.chemin))),
            Decoupe::Fichier => unite.fichiers.iter().filter(|f| f.media()).any(|f| connu(f)),
        }
    };
    let neuves: Vec<&Unite<'_>> = trouvees.iter().filter(|u| !deja(u)).collect();
    rendu.en_trop = neuves.len().saturating_sub(places);
    rendu.nouvelles = neuves.into_iter().take(places).map(|u| {
        let libres = reconnus(u.dossier, &u.fichiers, None, &montes);
        // En vrac, l'unité est déjà écartée en entier.
        match source.decoupe {
            Decoupe::Dossier => nouvelle(&source.id, &Unite { pieces: libres, dossier: u.dossier, titre: u.titre.clone(), fichiers: Vec::new() }, reperes),
            Decoupe::Fichier => nouvelle(&source.id, u, reperes),
        }
    }).collect();
    for (suivie, avant) in suivies.into_iter().zip(fiches).filter(|(suivie, avant)| suivie != **avant) {
        if memes_fichiers(&suivie, avant) { rendu.reperes_seuls.push(suivie) } else { rendu.changees.push(suivie) }
    }
    rendu
}
