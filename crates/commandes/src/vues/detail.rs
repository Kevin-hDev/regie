//! Une vidéo ouverte : ses fichiers, et l'adresse de ceux qui se regardent ou s'écoutent.
use super::voir;
use crate::bibliotheque::Morceaux;
use crate::chemins::resoudre_dans;
use crate::controle::{ouvrir, Examen, Regles};
use crate::erreurs::video_introuvable;
use crate::etat::Racines;
use crate::fabriques::fraicheur::Lecture;
use crate::fiches::fichiers;
use crate::horloge::date_de;
use crate::pose::fiche::depart;
use crate::reconnaitre::{affichable, compose};
use crate::sources::{relever, Fichier, Trace, ENTREES_MAX, NIVEAUX_MAX};
use crate::Regie;
use regie_formats::{Decoupe, Erreur, Fiche, FichierVu, Genre, Id, MusiqueVue, Role, VideoDetail};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Au-delà, la liste ne se parcourt plus à l'œil.
const FICHIERS_MAX: usize = 500;

pub(crate) fn video(regie: &Regie, id: &Id) -> Result<VideoDetail, Erreur> {
    let (fiche, montees, listes, regles, sources, decoupe, aux_autres, morceaux) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let fiche = atelier.fiches.par_id.get(id).cloned().ok_or_else(video_introuvable)?;
        let decoupe = atelier.fiche.sources.iter().find(|s| s.id == fiche.source).map_or(Decoupe::Dossier, |s| s.decoupe);
        let dossier = compose(&fiche.dossier);
        let voisines = atelier.fiches.par_id.values().filter(|f| f.source == fiche.source && f.id != fiche.id && compose(&f.dossier) == dossier);
        let aux_autres: HashSet<String> = voisines.flat_map(fichiers).map(|c| compose(c).into_owned()).collect();
        let morceaux = Morceaux::de(atelier, &fiche);
        let regles = Regles::de(atelier, [&fiche]);
        (fiche, atelier.montages.get_key_value(id).map(|(id, _)| id.clone()).into_iter().collect(), atelier.fiche.listes.clone(), regles, sources, decoupe, aux_autres, morceaux)
    };
    let mut racines = Racines::new(sources);
    let (vue, pose) = voir(regie, std::slice::from_ref(&fiche), &montees, &listes, &regles, &mut racines, Lecture::Entiere).pop().ok_or_else(video_introuvable)?;
    let (fichiers, tronque) = racines.de(&fiche.source).map_or_else(Default::default, |racine| lister(regie, racine, &fiche, decoupe, &aux_autres));
    let musique = MusiqueVue { morceaux: morceaux.voir(regie), credits: morceaux.credits(), retires: morceaux.retires, depart: depart(&fiche).map(str::to_owned), pose };
    let controle = ouvrir(regie, Examen { regles: &regles, fiche: &fiche, racine: racines.de(&fiche.source), pose });
    Ok(VideoDetail { vue, fiche, fichiers, tronque, musique, controle })
}

/// Les fichiers qui ont un rôle, puis les autres dans l'ordre des noms.
fn lister(regie: &Regie, racine: &Path, fiche: &Fiche, decoupe: Decoupe, aux_autres: &HashSet<String>) -> (Vec<FichierVu>, bool) {
    // Un sous-dossier est à la vidéo, tout entier ; en vrac, elle ne partage que le dossier où elle est posée.
    let niveaux = if decoupe == Decoupe::Dossier && !fiche.dossier.is_empty() { NIVEAUX_MAX } else { 1 };
    let depart = if fiche.dossier.is_empty() { Some(racine.to_owned()) } else { resoudre_dans(racine, &fiche.dossier).ok() };
    let releve = depart.and_then(|d| relever(racine, &d, niveaux, ENTREES_MAX).ok()).unwrap_or_default();
    let mut roles: HashMap<String, Role> = HashMap::new();
    // Un fichier peut avoir deux rôles ; le premier dans l'ordre du contrat est celui qu'on montre.
    fiche.pieces.iter().for_each(|(role, p)| {
        roles.entry(compose(&p.chemin).into_owned()).or_insert(*role);
    });
    let mut retenus: Vec<(Option<Role>, Fichier)> = releve.fichiers.into_iter().map(|f| (roles.remove(compose(&f.chemin).as_ref()), f)).filter(|(role, f)| role.is_some() || !aux_autres.contains(compose(&f.chemin).as_ref())).collect();
    // Désignés à la main, rangés ailleurs dans la source.
    retenus.extend(roles.into_iter().filter_map(|(chemin, role)| Some((Some(role), Fichier::lire(racine, &resoudre_dans(racine, &chemin).ok()?)?))));
    retenus.sort_by(|(a, f), (b, g)| (a.is_none(), a, &f.chemin).cmp(&(b.is_none(), b, &g.chemin)));
    let tronque = releve.tronque || retenus.len() > FICHIERS_MAX;
    retenus.truncate(FICHIERS_MAX);
    (retenus.into_iter().map(|(role, f)| montrer(regie, racine, role, f)).collect(), tronque)
}

fn montrer(regie: &Regie, racine: &Path, role: Option<Role>, fichier: Fichier) -> FichierVu {
    let se_montre = match fichier.genre {
        Genre::Video | Genre::Son => true,
        Genre::Image => affichable(Path::new(&fichier.chemin)),
        Genre::Texte | Genre::Autre => false,
    };
    // Le relevé ne suit pas les liens et part d'une racine réelle : le chemin l'est aussi.
    // Rien à relire ailleurs : seul le détail donne ces adresses, et une vidéo en cours d'export le ferait relire sans fin.
    let trace = Trace { octets: fichier.octets, modifie: fichier.modifie };
    let adresse = (se_montre && !fichier.nuage).then(|| regie.medias.adresse_de(racine.join(&fichier.chemin), trace, None));
    FichierVu { nom: fichier.nom().to_owned(), genre: fichier.genre, octets: fichier.octets, modifie_le: date_de(fichier.modifie), role, adresse, chemin: fichier.chemin }
}
