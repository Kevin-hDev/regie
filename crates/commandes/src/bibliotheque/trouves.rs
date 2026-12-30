//! Les sons des dossiers reliés que la bibliothèque n'a pas encore : les montrer par pages, puis copier ceux qu'on prend.
use regie_langues::dit;
use super::ajouter::recevoir_tous;
use super::examiner::absent;
use super::fichiers::plat;
use crate::chemins::{resoudre, resoudre_dans};
use crate::erreurs::refus;
use crate::fiches::fichiers;
use crate::medias::Demande;
use crate::noms::nettoyer;
use crate::recherche::plie;
use crate::reconnaitre::{compose, genre, rayon_propose, titre};
use crate::sources::{Fichier, Lus, Retires, Trace};
use crate::Regie;
use regie_formats::bornes::SONS_PAGE;
use regie_formats::{AjoutElements, CodeErreur, Erreur, Genre, Rayon, SonDesigne, SonTrouve, SonsRetires, SonsTrouves, Source};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// Même taille et même nom. Le titre compte aussi : son nom déjà pris, un son se range sous « pluie 2.wav ».
fn deja_la(ranges: &HashSet<(u64, String)>, son: &Fichier) -> bool {
    [plat(&nettoyer(son.nom())), plat(&titre(son.souche()))].into_iter().any(|nom| ranges.contains(&(son.octets, nom)))
}

/// Ce qu'on a lu sur le disque : ceux qui restent, et ceux que l'utilisateur a retirés.
fn partages(lus: &Lus, source: &Source) -> (Vec<Fichier>, Vec<Fichier>) {
    let retires = Retires::de(source);
    lus.fichiers.iter().cloned().partition(|f| !retires.couvre(&f.chemin))
}

pub(crate) fn lister(regie: &Regie, rayon: Option<Rayon>, recherche: &str, depuis: u32) -> Result<SonsTrouves, Erreur> {
    let mots = plie(recherche);
    let retenu = |source: &Source, son: &Fichier| {
        let texte = plie(&format!("{}/{}", source.nom, son.chemin));
        mots.split_whitespace().all(|mot| texte.contains(mot)) && rayon.is_none_or(|r| r == rayon_propose(&source.nom, son))
    };
    let mut trouves = Vec::new();
    let (mut tronque, mut en_lecture) = (false, false);
    let mut ecartes = Vec::new();
    let (racines, ranges, pieces) = {
        let mut etat = regie.etat()?;
        let lieux = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let ranges: HashSet<_> = atelier.elements.par_id.values().flat_map(|e| [(e.octets, plat(&e.fichier)), (e.octets, plat(&e.titre))]).collect();
        let sons = |c: &&str| genre(Path::new(c)) == Genre::Son;
        let pieces: HashSet<_> = atelier.fiches.par_id.values().flat_map(|f| fichiers(f).filter(sons).map(|c| (f.source.clone(), compose(c).into_owned()))).collect();
        let suivies = atelier.fiche.sources.clone();
        let racines: BTreeMap<_, _> = suivies.iter().filter_map(|s| Some((s.id.clone(), lieux.racine(&s.id).ok()?))).collect();
        for source in suivies.into_iter().filter(|s| racines.contains_key(&s.id)) {
            let Some(lus) = etat.sons.de(&source.id) else {
                en_lecture = true;
                continue;
            };
            tronque |= lus.tronque;
            let (montres, retires) = partages(lus, &source);
            ecartes.push((source.clone(), retires));
            trouves.push((source, montres));
        }
        (racines, ranges, pieces)
    };
    let libre = |source: &Source, son: &Fichier| !deja_la(&ranges, son) && !pieces.contains(&(source.id.clone(), compose(&son.chemin).into_owned()));
    let gardes: Vec<(&Source, &Fichier)> = trouves.iter().flat_map(|(source, sons)| sons.iter().map(move |son| (source, son))).filter(|(source, son)| retenu(source, son) && libre(source, son)).collect();
    let total = gardes.len() as u32;
    // Seuls comptent ceux que « Remettre » ferait revoir dans cette liste.
    let retires = ecartes.iter().filter_map(|(source, sons)| {
        let n = sons.iter().filter(|son| retenu(source, son) && libre(source, son)).count() as u32;
        (n > 0).then(|| SonsRetires { source: source.id.clone(), nom: source.nom.clone(), sons: n })
    }).collect();
    let page = gardes.into_iter().skip(depuis as usize).take(SONS_PAGE);
    let sons = page.filter_map(|(source, son)| Some(montrer(regie, source, racines.get(&source.id)?, son))).collect();
    Ok(SonsTrouves { sons, total, tronque, en_lecture, retires })
}

/// Avec de quoi l'écouter et sa durée, si le fichier est là, entier, et toujours dans son dossier.
fn montrer(regie: &Regie, source: &Source, racine: &Path, son: &Fichier) -> SonTrouve {
    let reel = resoudre_dans(racine, &son.chemin).ok().and_then(|reel| Some((Fichier::lire(racine, &reel).filter(|f| !f.nuage && f.genre == Genre::Son)?, reel)));
    let (adresse, mesures) = reel.map_or((None, None), |(vu, chemin)| {
        let trace = Trace { octets: vu.octets, modifie: vu.modifie };
        let connu = regie.medias.connaitre(vec![Demande { chemin: chemin.clone(), trace, video: None, affiche: false }]).pop().unwrap_or_default();
        // Sans annonce : un son qui s'écrit change à chaque lecture, et l'annonce en ferait faire une autre, sans fin.
        (Some(regie.medias.adresse_de(chemin, trace, None)), connu.mesures)
    });
    let dossier = son.parent().rsplit('/').next().filter(|d| !d.is_empty()).unwrap_or(&source.nom).to_owned();
    SonTrouve { source: source.id.clone(), chemin: son.chemin.clone(), titre: titre(son.souche()), dossier, rayon: rayon_propose(&source.nom, son), octets: son.octets, mesures, adresse }
}

pub(crate) fn prendre(regie: &Regie, rayon: Rayon, sons: &[SonDesigne]) -> Result<AjoutElements, Erreur> {
    let (racines, atelier, connus) = {
        let mut etat = regie.etat()?;
        let lieux = etat.sources();
        let suivies = etat.atelier(&regie.lieux.donnees)?.fiche.sources.clone();
        // Seulement ce que Régie a vu elle-même en lisant les dossiers.
        if !sons.iter().all(|s| suivies.iter().any(|suivie| suivie.id == s.source && !Retires::de(suivie).couvre(&s.chemin)) && etat.sons.contient(&s.source, &s.chemin)) {
            return Err(refus(CodeErreur::Introuvable, dit!("Ce son n'est plus dans tes dossiers. Relis-les, puis recommence.")));
        }
        let racines = sons.iter().map(|s| lieux.racine(&s.source)).collect::<Result<Vec<_>, _>>()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (racines, atelier.racine.clone(), atelier.elements.par_id.clone())
    };
    let (mut chemins, mut partis) = (Vec::new(), Vec::new());
    for (son, racine) in sons.iter().zip(&racines) {
        match resoudre(racine, &son.chemin) {
            Ok(chemin) => chemins.push(chemin),
            Err(e) if e.code == CodeErreur::Introuvable => partis.push((son.chemin.rsplit('/').next().unwrap_or_default().to_owned(), absent())),
            Err(e) => return Err(e),
        }
    }
    recevoir_tous(regie, rayon, chemins, partis, atelier, connus)
}
