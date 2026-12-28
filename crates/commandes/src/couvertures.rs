//! `couvertures/<vidéo>/<empreinte>.jpg` : les dernières images fabriquées pour une vidéo, pour y revenir. Le nom dit celles d'une IA.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::auteur::{auteur, DE_L_IA};
use crate::chemins::{lire_borne, lire_morceau, morceau, poids, Sorte};
use crate::ecriture::{ecrire, effacer};
use crate::erreurs::{disque, ranger_plus_tard, refus};
use crate::etat::Sources;
use crate::fiches::noms;
use crate::historique::place_libre;
use crate::reconnaitre::compose;
use crate::reperes::{empreinte, repere};
use regie_formats::bornes::{FABRIQUE_VERSIONS, TEXTE_OCTETS};
use regie_formats::{Auteur, CodeErreur, Erreur, Fiche, Id, Piece, Role};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const DOSSIER: &str = "couvertures";
/// À l'utilisateur, et autant à une IA.
pub(crate) const GARDEES: usize = 10;
/// Une image de 1080 sur 1920 en pèse cent fois moins. La même borne que ce qu'une annulation sait rendre.
pub(crate) const OCTETS: u64 = TEXTE_OCTETS as u64;

/// Ce que la couverture portait à un moment.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Version {
    pub empreinte: String,
    /// L'image de la bibliothèque dont elle est partie.
    #[serde(default)]
    pub element: Option<Id>,
}

fn chemin(video: &Id, empreinte: &str, d_une_ia: bool) -> String {
    format!("{DOSSIER}/{video}/{empreinte}{}.jpg", if d_une_ia { DE_L_IA } else { "" })
}

/// Vrai si elle est gardée, et à l'utilisateur.
pub(crate) fn est_a_l_utilisateur(atelier: &Path, video: &Id, empreinte: &str) -> bool {
    poids(atelier, &chemin(video, empreinte, false)).is_some()
}

/// Où cette image est gardée, ou le serait. Sous les deux noms, elle est à l'utilisateur.
pub(crate) fn place(atelier: &Path, video: &Id, empreinte: &str) -> String {
    let [sienne, d_une_ia] = [false, true].map(|d_une_ia| chemin(video, empreinte, d_une_ia));
    if !est_a_l_utilisateur(atelier, video, empreinte) && poids(atelier, &d_une_ia).is_some() { d_une_ia } else { sienne }
}

fn est_une_empreinte(texte: &str) -> bool {
    texte.len() == 64 && texte.bytes().all(|o| matches!(o, b'0'..=b'9' | b'a'..=b'f'))
}

/// L'empreinte que ce nom annonce, et s'il dit qu'une IA a fait l'image.
fn annoncee(nom: &str) -> Option<(&str, bool)> {
    let nom = nom.strip_suffix(".jpg")?;
    let lue = nom.strip_suffix(DE_L_IA).map_or((nom, false), |empreinte| (empreinte, true));
    est_une_empreinte(lue.0).then_some(lue)
}

/// L'empreinte que ce nom annonce, si c'est celui que Régie donne à une image gardée.
pub(crate) fn empreinte_annoncee(relatif: &str) -> Option<&str> {
    let [DOSSIER, video, nom] = relatif.split('/').collect::<Vec<_>>()[..] else { return None };
    annoncee(nom).map(|(empreinte, _)| empreinte).filter(|_| Id::try_from(video.to_owned()).is_ok())
}

/// `None` : plus gardée, ou son contenu n'est pas celui que son nom annonce.
pub(crate) fn lire(atelier: &Path, video: &Id, version: &str) -> Result<Option<Vec<u8>>, Erreur> {
    if !est_une_empreinte(version) {
        return Ok(None);
    }
    Ok(lire_morceau(atelier, &place(atelier, video, version), OCTETS)?.filter(|octets| empreinte(octets) == version))
}

/// Garde l'image en place et rend son empreinte. Si rien ne dit déjà de qui elle est, elle est à l'utilisateur.
pub(crate) fn garder(atelier: &Path, video: &Id, octets: &[u8]) -> Result<String, Erreur> {
    garder_de(atelier, video, octets, None)
}

/// Celle qui vient d'être faite.
pub(crate) fn garder_neuve(atelier: &Path, video: &Id, octets: &[u8]) -> Result<String, Erreur> {
    garder_de(atelier, video, octets, Some(auteur()))
}

/// Sans retirer les plus anciennes : l'une d'elles est peut-être celle qu'on s'apprête à rendre.
fn garder_de(atelier: &Path, video: &Id, octets: &[u8], auteur: Option<Auteur>) -> Result<String, Erreur> {
    if octets.len() as u64 > OCTETS {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Cette image est trop lourde pour une couverture : 20 Mo au plus. Choisis-en une plus légère.")));
    }
    let version = empreinte(octets);
    let [sienne, d_une_ia] = [false, true].map(|d_une_ia| chemin(video, &version, d_une_ia));
    // Refaite par l'utilisateur, celle d'une IA devient la sienne.
    let refaite = auteur == Some(Auteur::Utilisateur) && place(atelier, video, &version) == d_une_ia;
    if refaite || lire(atelier, video, &version).ok().flatten().is_none() {
        let neuve = if auteur == Some(Auteur::Ia) && !est_a_l_utilisateur(atelier, video, &version) { &d_une_ia } else { &sienne };
        ecrire(&morceau(atelier, neuve, Sorte::Fichier)?, octets).map_err(disque)?;
    }
    if refaite {
        ranger_plus_tard(morceau(atelier, &d_une_ia, Sorte::Fichier).and_then(|copie| effacer(&copie).map_err(disque)));
    }
    Ok(version)
}

/// Les dernières à avoir servi restent : la fiche les tient dans cet ordre, qu'un service de synchronisation ne change pas,
/// contrairement aux dates des fichiers.
pub(crate) fn borner(atelier: &Atelier, video: &Id, neuve: Option<&str>) -> Result<(), Erreur> {
    let servies = atelier.fiches.par_id.get(video).and_then(|f| f.fabriques.get(&Role::Couverture)).map(|f| f.empreintes.as_slice()).unwrap_or_default();
    let trouvees = noms(&morceau(&atelier.racine, &format!("{DOSSIER}/{video}"), Sorte::Dossier)?)?;
    for d_une_ia in [false, true] {
        let mut gardees: Vec<&str> = trouvees.iter().filter_map(|nom| annoncee(nom).filter(|(_, ia)| *ia == d_une_ia).map(|(empreinte, _)| empreinte)).collect();
        gardees.sort_by_key(|e| (neuve == Some(e), servies.iter().rposition(|s| s == e)));
        for version in gardees.iter().take(gardees.len().saturating_sub(GARDEES)) {
            effacer(&morceau(&atelier.racine, &chemin(video, version, d_une_ia), Sorte::Fichier)?).map_err(disque)?;
        }
    }
    Ok(())
}

/// La fiche ne retient que les cent dernières images : celle qu'elle oublie pour la prochaine n'est pas une image encore gardée, qui
/// ne se rendrait plus.
pub(crate) fn faire_place(atelier: &Path, video: &Id, empreintes: &mut Vec<String>) {
    let partie = |e: &String| poids(atelier, &place(atelier, video, e)).is_none();
    if let Some(rang) = empreintes.iter().position(partie).filter(|_| empreintes.len() >= FABRIQUE_VERSIONS) {
        empreintes.remove(rang);
    }
}

/// Régie nomme ainsi ses couvertures : une fiche écrite par quelqu'un d'autre ne fait pas passer une photo pour l'une d'elles.
fn est_une_couverture(chemin: &Path) -> bool {
    chemin.extension().is_some_and(|e| e == "jpg") && chemin.file_stem().is_some_and(|nom| nom.to_string_lossy().contains("-couverture"))
}

/// Choisie par l'utilisateur, elle est à lui : Régie ne la remplace ni ne l'efface, même si elle l'a fabriquée.
pub(crate) fn choisie(fiche: &Fiche, relatif: &str) -> bool {
    fiche.pieces.get(&Role::Couverture).is_some_and(|p| p.choisi && compose(&p.chemin) == compose(relatif))
}

/// Le fichier à changer et ses octets, s'il est tel que `actuelle` le dit et que `voulue` se rend encore.
/// Changé par un autre programme, il est à l'utilisateur : il ne se remplace ni ne s'efface.
pub(crate) fn remplacable(atelier: &Atelier, sources: &Sources, video: &Id, relatif: &str, [voulue, actuelle]: [Option<&Version>; 2], reste: &mut u64) -> Option<(PathBuf, Option<Vec<u8>>)> {
    let fiche = atelier.video(video).ok()?;
    let fabrique = fiche.fabriques.get(&Role::Couverture).filter(|f| f.chemin == relatif && est_une_couverture(Path::new(relatif)))?;
    let mut lu = |octets: Vec<u8>| {
        *reste = reste.saturating_sub(octets.len() as u64);
        octets
    };
    // La dernière écrite est à la fin : inutile de relire l'image pour une action plus ancienne.
    if voulue == actuelle || choisie(fiche, relatif) || actuelle.is_some_and(|a| fabrique.empreintes.last() != Some(&a.empreinte)) {
        return None;
    }
    if let Some(voulue) = voulue {
        fabrique.empreintes.contains(&voulue.empreinte).then_some(())?;
        lu(self::lire(&atelier.racine, video, &voulue.empreinte).ok()??);
    }
    let Some(actuelle) = actuelle else { return Some((place_libre(atelier, sources, video, relatif)?, None)) };
    // Déjà comme voulu : effacée à la main, ou Régie coupée juste avant de poser le fichier. Il ne reste que la fiche à écrire.
    if let (None, Some(place)) = (voulue, place_libre(atelier, sources, video, relatif)) {
        return Some((place, None));
    }
    let cible = sources.fichier(fiche, relatif).ok().filter(|cible| est_une_couverture(cible))?;
    let octets = lu(lire_borne(&cible, OCTETS).ok()?);
    let lue = empreinte(&octets);
    if voulue.is_some_and(|v| v.empreinte == lue) {
        return Some((cible, None));
    }
    (lue == actuelle.empreinte).then_some((cible, Some(octets)))
}

/// La fiche une fois `rendue` à la place de la couverture, ou une fois son fichier retiré : `devinee`, dont elle avait pris la
/// place, revient alors.
pub(crate) fn noter(atelier: &Path, fiche: &mut Fiche, rendue: Option<&Version>, devinee: Option<Piece>) -> Result<(), Erreur> {
    let Some(fabrique) = fiche.fabriques.get_mut(&Role::Couverture) else { return Ok(()) };
    fabrique.element = rendue.and_then(|v| v.element.clone());
    let montree = fiche.pieces.get(&Role::Couverture);
    let Some(rendue) = rendue else {
        // Plus de fichier : la fiche ne le désigne plus. Ce que l'utilisateur a choisi reste.
        if montree.is_some_and(|p| p.chemin == fabrique.chemin && !p.choisi) {
            fiche.pieces.remove(&Role::Couverture);
            fiche.pieces.extend(devinee.map(|piece| (Role::Couverture, piece)));
        }
        return Ok(());
    };
    fabrique.empreintes.retain(|e| *e != rendue.empreinte);
    fabrique.empreintes.push(rendue.empreinte.clone());
    let en_trop = fabrique.empreintes.len().saturating_sub(FABRIQUE_VERSIONS);
    fabrique.empreintes.drain(..en_trop);
    // Une couverture devinée lui cède de nouveau la place.
    if montree.map_or_else(|| !fiche.ecartes.contains(&Role::Couverture), |p| !p.choisi) {
        let gardee = morceau(atelier, &place(atelier, &fiche.id, &rendue.empreinte), Sorte::Fichier)?;
        fiche.pieces.insert(Role::Couverture, Piece { chemin: fabrique.chemin.clone(), repere: repere(&gardee).map_err(disque)?, choisi: false });
    }
    Ok(())
}
