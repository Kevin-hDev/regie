//! Garder le fil d'une fiche quand ses fichiers changent de nom ou de place : par le chemin, puis par le repère.
use super::rapprocher::Rapproche;
use super::releve::{lignee, Fichier};
use super::reperes::Reperes;
use super::terrain::{Place, Terrain};
use crate::horloge::instant;
use crate::reconnaitre::compose;
use regie_formats::{Decoupe, Fiche, Piece, Repere, Role};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::SystemTime;

pub(crate) type Noms<'n> = HashSet<Cow<'n, str>>;

/// Un fichier que sa fiche ne trouve plus à son chemin.
pub(crate) struct Perdu<'f> {
    pub fiche: usize,
    pub chemin: &'f str,
    pub repere: &'f Repere,
}

/// La fiche et le chemin qu'elle a noté, puis le fichier qui y répond.
type Retrouve<'f, 't> = ((usize, &'f str), &'t Fichier);

/// Un repère ne désigne un fichier que s'il n'y en a qu'un sur le disque, et que personne d'autre ne le réclame. Une copie dans un
/// dossier laissé de côté ne compte pas : une vidéo rangée ailleurs perdrait sa fiche, et en recevrait une neuve.
pub(crate) fn par_repere<'f, 't>(perdus: &[Perdu<'f>], terrain: &Terrain<'t>, reperes: &mut Reperes, pris: &Noms<'_>, ignore: impl Fn(&str) -> bool) -> HashMap<(usize, &'f str), &'t Fichier> {
    let mut reclames: HashMap<&str, Vec<Retrouve<'f, 't>>> = HashMap::new();
    // Tous les fichiers vides se ressemblent, et un repère inconnu ne ressemble à rien.
    let cherches = || perdus.iter().filter(|p| p.repere.octets > 0 && !p.repere.bouts.is_empty());
    // Chaque fichier des tailles cherchées est regardé une seule fois : des milliers de fiches peuvent chercher la même.
    let tailles: BTreeSet<u64> = cherches().map(|p| p.repere.octets).collect();
    let mut par_bouts: HashMap<Repere, Vec<&'t Fichier>> = HashMap::new();
    for fichier in tailles.iter().flat_map(|octets| terrain.de_taille(*octets)).copied().filter(|f| !ignore(&f.chemin)) {
        if let Some(repere) = reperes.de(fichier) {
            par_bouts.entry(repere).or_default().push(fichier);
        }
    }
    for perdu in cherches() {
        if let Some([seul]) = par_bouts.get(perdu.repere).map(Vec::as_slice) {
            if !pris.contains(&compose(&seul.chemin)) {
                reclames.entry(&seul.chemin).or_default().push(((perdu.fiche, perdu.chemin), *seul));
            }
        }
    }
    reclames.into_values().filter(|qui| qui.len() == 1).flatten().collect()
}

/// Le dossier d'une fiche a changé de nom ou de place si tout ce qu'on a retrouvé est dans un même dossier, qui n'est à personne
/// et ne touche à celui de personne.
fn dossier_renomme<'t>(dossier: &str, trouves: &HashMap<&str, &'t Fichier>, occupes: &Noms<'_>) -> Option<&'t str> {
    let mut neufs = trouves.iter().filter_map(|(avant, f)| {
        let reste = avant.strip_prefix(dossier).filter(|r| r.starts_with('/'));
        reste.and_then(|r| f.chemin.strip_suffix(r)).or_else(|| if dossier.contains('/') { Some(f.parent()).filter(|p| !p.is_empty()) } else { f.chemin.split_once('/').map(|(tete, _)| tete) })
    });
    let neuf = neufs.next()?;
    let dedans = format!("{}/", compose(neuf));
    let libre = !lignee(&compose(neuf)).any(|d| occupes.contains(d)) && !occupes.iter().any(|o| o.starts_with(&dedans));
    (libre && neufs.all(|autre| autre == neuf)).then_some(neuf)
}

/// Un fichier là où on l'attend : son repère est repris s'il a pu changer.
// ponytail: réécrit à la même taille juste avant une retouche de la fiche, il garde son vieux repère ; noter la date du fichier dans la fiche si cela gêne.
fn rafraichir(piece: &mut Piece, fichier: &Fichier, fiche_du: Option<SystemTime>, reperes: &mut Reperes) {
    piece.chemin.clone_from(&fichier.chemin);
    let douteux = piece.repere.octets != fichier.octets || piece.repere.bouts.is_empty() || fiche_du.is_none_or(|le| fichier.modifie > le);
    if douteux {
        if let Some(repere) = reperes.de(fichier) {
            piece.repere = repere;
        }
    }
}

/// Un fichier fabriqué suit sa vidéo de départ quand leur dossier change de nom ou de place. Déplacé seul, il est perdu : Régie
/// ne le remplacera plus, elle en refera un autre à côté de la vidéo.
fn suivre_les_fabriques(fiche: &mut Fiche, avant: &Fiche, ailleurs: &HashMap<&str, &Fichier>, terrain: &Terrain<'_>) {
    let nom = |chemin: &str| chemin.rsplit('/').next().unwrap_or(chemin).to_owned();
    for fabrique in fiche.fabriques.values_mut() {
        let depart = fabrique.depart.as_deref().or_else(|| Some(avant.pieces.get(&Role::Regarder)?.chemin.as_str()));
        // La vidéo de départ n'a plus de rôle quand c'est sa version finale qui se regarde : l'une ou l'autre dit où est le dossier.
        let Some(depart) = depart else { continue };
        let Some(dossier) = [depart, &fabrique.chemin].iter().find_map(|c| ailleurs.get(*c)).map(|f| f.parent()) else { continue };
        let la_bas = |chemin: &str| terrain.fichier(&if dossier.is_empty() { nom(chemin) } else { format!("{dossier}/{}", nom(chemin)) });
        let partis = [depart, &fabrique.chemin].iter().all(|c| matches!(terrain.place(c), Place::Absente));
        if let (true, Some(neuf), Some(sien)) = (partis, la_bas(depart), la_bas(&fabrique.chemin)) {
            fabrique.depart = fabrique.depart.is_some().then(|| neuf.chemin.clone());
            fabrique.chemin.clone_from(&sien.chemin);
        }
    }
}

/// Les fiches, dans le même ordre, avec leurs chemins d'aujourd'hui. Un fichier absent reste noté tel quel.
pub(super) fn suivre(fiches: &[&Fiche], decoupe: Decoupe, terrain: &Terrain<'_>, reperes: &mut Reperes, rendu: &mut Rapproche, ignore: impl Fn(&str) -> bool) -> Vec<Fiche> {
    let mut places: HashMap<&str, Place<'_>> = HashMap::new();
    let mut perdus = Vec::new();
    for (rang, fiche) in fiches.iter().enumerate() {
        let distinctes: BTreeMap<&str, &Repere> = fiche.pieces.values().map(|p| (p.chemin.as_str(), &p.repere)).collect();
        for (chemin, repere) in distinctes {
            match places.entry(chemin).or_insert_with(|| terrain.place(chemin)) {
                Place::Absente => perdus.push(Perdu { fiche: rang, chemin, repere }),
                _ => rendu.presents += 1,
            }
        }
    }
    let pris: Noms<'_> = places.iter().filter_map(|(chemin, place)| match place {
        Place::Relevee(fichier) => Some(compose(&fichier.chemin)),
        Place::HorsReleve => Some(compose(chemin)),
        Place::Absente => None,
    }).collect();
    let retrouves = par_repere(&perdus, terrain, reperes, &pris, ignore);
    let mut occupes: Noms<'_> = fiches.iter().filter_map(|f| terrain.dossier(&f.dossier)).map(compose).collect();
    let mut absents: HashMap<usize, Vec<&str>> = HashMap::new();
    perdus.iter().for_each(|p| absents.entry(p.fiche).or_default().push(p.chemin));

    let mut suivies = Vec::with_capacity(fiches.len());
    for (rang, avant) in fiches.iter().enumerate() {
        let mut fiche = (*avant).clone();
        let absents = absents.get(&rang).map_or(&[][..], Vec::as_slice);
        let mut ailleurs: HashMap<&str, &Fichier> = absents.iter().filter_map(|c| Some((*c, *retrouves.get(&(rang, *c))?))).collect();
        if decoupe == Decoupe::Dossier && !fiche.dossier.is_empty() {
            if let Some(ecrit) = terrain.dossier(&avant.dossier) {
                ecrit.clone_into(&mut fiche.dossier);
            } else if let Some(neuf) = dossier_renomme(&avant.dossier, &ailleurs, &occupes) {
                // Le reste du dossier a suivi, même ce que son repère ne suffit pas à reconnaître.
                for chemin in absents {
                    let reste = chemin.strip_prefix(avant.dossier.as_str()).filter(|r| r.starts_with('/'));
                    if let Some(fichier) = reste.and_then(|r| terrain.fichier(&format!("{neuf}{r}"))) {
                        ailleurs.entry(chemin).or_insert(fichier);
                    }
                }
                occupes.insert(compose(neuf));
                neuf.clone_into(&mut fiche.dossier);
            }
        }
        rendu.retrouvees += ailleurs.len() as u32;
        rendu.presents += ailleurs.len() as u32;
        rendu.introuvables += (absents.len() - ailleurs.len()) as u32;
        let fiche_du = instant(&avant.modifiee_le);
        for (role, piece) in &mut fiche.pieces {
            let en_place = || match places.get(piece.chemin.as_str()) {
                Some(Place::Relevee(fichier)) => Some(*fichier),
                _ => None,
            };
            let Some(fichier) = ailleurs.get(piece.chemin.as_str()).copied().or_else(en_place) else { continue };
            if decoupe == Decoupe::Fichier && *role == Role::Regarder {
                fichier.parent().clone_into(&mut fiche.dossier);
            }
            rafraichir(piece, fichier, fiche_du, reperes);
        }
        suivre_les_fabriques(&mut fiche, avant, &ailleurs, terrain);
        suivies.push(fiche);
    }
    suivies
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::sources::releve::Releve;
    use std::cell::Cell;
    use std::path::Path;

    #[test]
    fn chaque_fichier_n_est_regarde_qu_une_fois_quel_que_soit_le_nombre_de_perdus() {
        let dossier = tempfile::tempdir().unwrap();
        let fichiers = (0..50).map(|i| {
            let chemin = format!("f{i:02}");
            std::fs::write(dossier.path().join(&chemin), format!("contenu {i:02}")).unwrap();
            Fichier { genre: crate::reconnaitre::genre(Path::new(&chemin)), chemin, octets: 10, modifie: SystemTime::UNIX_EPOCH, nuage: false }
        });
        let releve = Releve { fichiers: fichiers.collect(), tronque: false };
        let terrain = Terrain::new(dossier.path(), &releve);
        let mut reperes = Reperes::new(dossier.path().to_owned());
        let voulus: Vec<Repere> = releve.fichiers.iter().map(|f| reperes.de(f).unwrap()).collect();
        let perdus: Vec<Perdu<'_>> = voulus.iter().enumerate().map(|(fiche, repere)| Perdu { fiche, chemin: "avant", repere }).collect();
        let regardes = Cell::new(0);
        let retrouves = par_repere(&perdus, &terrain, &mut reperes, &Noms::new(), |_| {
            regardes.set(regardes.get() + 1);
            false
        });
        assert_eq!((retrouves.len(), retrouves[&(7, "avant")].chemin.as_str(), regardes.get()), (50, "f07", 50));
    }
}
