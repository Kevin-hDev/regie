//! Les polices de l'utilisateur, pour les textes d'un montage. Leur dossier dit lesquelles sont là. Retirée, une police est
//! seulement cachée : son fichier reste, et annuler la ramène.
use crate::atelier::Atelier;
use crate::bibliotheque::lisible;
use crate::chemins::{lire_borne, morceau, resoudre, Sorte};
use crate::ecriture::ecrire;
use crate::erreurs::{disque, refus};
use crate::historique::Changement;
use crate::noms::{nettoyer, raccourcir};
use crate::pose::place;
use crate::reconnaitre::compose;
use crate::reperes::empreinte;
use crate::sources::{dans_le_nuage, Trace};
use crate::videos::fait;
use crate::Regie;
use regie_formats::bornes::{POLICES_MAX, POLICE_OCTETS};
use regie_formats::{CodeErreur, Erreur, Evenement, Fait, FicheAtelier, Id, PoliceVue};
use regie_langues::dit;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

const DOSSIER: &str = "polices";
const EXTENSIONS: [&str; 3] = ["ttf", "otf", "woff2"];
/// Une extension se choisit : ce sont les quatre premiers octets qui décident.
const SIGNATURES: [&[u8]; 4] = [b"\0\x01\0\0", b"true", b"OTTO", b"wOF2"];
/// Au-delà, quelqu'un a posé là autre chose que des polices.
const ENTREES_MAX: usize = 1_000;
/// Ce qui tient dans un identifiant après « perso- ».
const CLE_CARACTERES: usize = 34;

struct Police {
    cle: Id,
    nom: String,
    chemin: PathBuf,
    trace: Trace,
}

/// Rendue pareille d'un fichier au même nom, sur tous les ordinateurs : les montages la retiennent.
fn cle(nom: &str) -> Option<Id> {
    let lettres: String = nom.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let mots = lettres.split('-').filter(|mot| !mot.is_empty()).collect::<Vec<_>>().join("-");
    // Coupé, ou sans une lettre d'ici, deux noms donneraient la même : leur empreinte les sépare.
    let courte = if mots.is_empty() || mots.len() > CLE_CARACTERES { format!("{}-{}", raccourcir(&mots, CLE_CARACTERES - 9), raccourcir(&empreinte(nom.as_bytes()), 8)) } else { mots };
    Id::try_from(format!("perso-{}", courte.trim_start_matches('-'))).ok()
}

/// Le nom d'une police, si ce fichier porte bien celui d'une police.
fn nom_de(fichier: &str) -> Option<String> {
    let (nom, extension) = fichier.rsplit_once('.')?;
    (!nom.is_empty() && EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())).then(|| compose(nom).into())
}

/// Celles du dossier, retirées comprises, par ordre de nom. Un lien, un fichier resté en ligne ou autre chose qu'une police : passé.
fn trouver(racine: &Path) -> Result<Vec<Police>, Erreur> {
    let dossier = morceau(racine, DOSSIER, Sorte::Dossier)?;
    let entrees = match fs::read_dir(&dossier) {
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        ouvert => ouvert.map_err(disque)?,
    };
    let mut fichiers = entrees.take(ENTREES_MAX).map(|e| e.map(|e| e.path())).collect::<Result<Vec<_>, _>>().map_err(disque)?;
    fichiers.sort();
    let mut vues = BTreeSet::new();
    Ok(fichiers.into_iter().filter_map(police).filter(|p| vues.insert(p.cle.clone())).collect())
}

fn police(chemin: PathBuf) -> Option<Police> {
    let nom = nom_de(chemin.file_name()?.to_str()?)?;
    let infos = chemin.symlink_metadata().ok().filter(|m| m.is_file() && !dans_le_nuage(m) && m.len() <= POLICE_OCTETS)?;
    let mut debut = [0; 4];
    File::open(&chemin).and_then(|mut fichier| fichier.read_exact(&mut debut)).ok()?;
    signee(&debut).then_some(Police { cle: cle(&nom)?, nom, trace: Trace::new(&infos), chemin })
}

fn signee(octets: &[u8]) -> bool {
    SIGNATURES.iter().any(|signature| octets.starts_with(signature))
}

fn vue(regie: &Regie, racine: &Path, police: &Police) -> Result<PoliceVue, Erreur> {
    let fichier = police.chemin.file_name().and_then(|nom| nom.to_str()).unwrap_or_default();
    let reel = resoudre(racine, &format!("{DOSSIER}/{fichier}"))?;
    Ok(PoliceVue { cle: police.cle.clone(), nom: police.nom.clone(), adresse: regie.medias.adresse_de(reel, police.trace, Some(Evenement::Atelier)) })
}

pub(crate) fn lister(regie: &Regie) -> Result<Vec<PoliceVue>, Erreur> {
    let (racine, retirees) = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (atelier.racine.clone(), atelier.fiche.polices_retirees.clone())
    };
    trouver(&racine)?.iter().filter(|p| !retirees.contains(&p.cle)).take(POLICES_MAX).map(|p| vue(regie, &racine, p)).collect()
}

pub(crate) fn ajouter(regie: &Regie, lieu: &str) -> Result<PoliceVue, Erreur> {
    let chemin = regie.etat()?.autorisations.exiger(lieu)?;
    let depart = lisible(chemin, POLICE_OCTETS)?;
    let octets = lire_borne(&depart.chemin, POLICE_OCTETS).map_err(disque)?;
    if nom_de(&depart.nom).is_none() || !signee(&octets) {
        return Err(refus(CodeErreur::FichierIllisible, dit!("Ce n'est pas une police que Régie sait lire. Choisis un fichier .ttf, .otf ou .woff2.")));
    }
    let (racine, police) = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let ajoutee = (atelier.racine.clone(), poser(atelier, &depart.nom, &octets)?);
        etat.annonces.push(Evenement::Atelier);
        ajoutee
    };
    vue(regie, &racine, &police)
}

/// Entière ou absente : coupé en route, rien ne se voit. L'ajout s'annule en retirant la police ; revenue, elle le note.
fn poser(atelier: &mut Atelier, nom: &str, octets: &[u8]) -> Result<Police, Erreur> {
    let mut toutes = trouver(&atelier.racine)?;
    let retirees = atelier.fiche.polices_retirees.clone();
    let pareille = toutes.iter().position(|p| p.trace.octets == octets.len() as u64 && lire_borne(&p.chemin, POLICE_OCTETS).is_ok_and(|lus| lus == octets));
    if let Some(la) = pareille.filter(|&rang| !retirees.contains(&toutes[rang].cle)) {
        return Ok(toutes.swap_remove(la));
    }
    if toutes.iter().filter(|p| !retirees.contains(&p.cle)).count() >= POLICES_MAX {
        return Err(refus(CodeErreur::Plein, &dit!("Régie garde {POLICES_MAX} polices au plus. Retires-en une, puis recommence.")));
    }
    if let Some(retiree) = pareille.map(|rang| toutes.swap_remove(rang)) {
        let restent = retirees.into_iter().filter(|cle| *cle != retiree.cle).collect();
        fait(atelier, dit!("Police ajoutée").into(), None, vec![marquees(atelier, restent)])?;
        return Ok(retiree);
    }
    place::verifier(&[(&atelier.racine, octets.len() as u64)])?;
    let chemin = libre(atelier, nom, &toutes).ok_or_else(plus_la)?;
    fs::create_dir_all(chemin.parent().unwrap_or(&atelier.racine)).and_then(|()| ecrire(&chemin, octets)).map_err(disque)?;
    police(chemin).ok_or_else(plus_la)
}

/// Un nom que rien ne porte, et dont la clé n'est à personne : une police retirée garde la sienne, des montages peuvent encore la nommer.
fn libre(atelier: &Atelier, fichier: &str, toutes: &[Police]) -> Option<PathBuf> {
    let fichier = nettoyer(fichier);
    let (souche, extension) = fichier.rsplit_once('.')?;
    let prise = |cle: &Id| atelier.fiche.polices_retirees.contains(cle) || toutes.iter().any(|p| p.cle == *cle);
    let noms = std::iter::once(souche.to_owned()).chain((2..=ENTREES_MAX).map(|n| format!("{souche} {n}")));
    // Resté en ligne ou illisible, un fichier n'est pas dans la liste : il ne se remplace pas pour autant.
    noms.filter(|nom| cle(nom).is_some_and(|cle| !prise(&cle))).find_map(|nom| morceau(&atelier.racine, &format!("{DOSSIER}/{nom}.{extension}"), Sorte::Fichier).ok().filter(|place| !place.exists()))
}

fn marquees(atelier: &Atelier, polices_retirees: Vec<Id>) -> Changement {
    Changement::Atelier(Box::new(FicheAtelier { polices_retirees, ..atelier.fiche.clone() }))
}

fn plus_la() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette police n'est plus là. Ajoute-la de nouveau si tu en as besoin."))
}

/// Un texte qui s'en servait s'écrit dans la police de départ, jusqu'à ce qu'elle revienne.
pub(crate) fn retirer(atelier: &mut Atelier, cle: &Id) -> Result<Fait, Erreur> {
    let mut retirees = atelier.fiche.polices_retirees.clone();
    if retirees.contains(cle) || trouver(&atelier.racine)?.iter().all(|p| p.cle != *cle) {
        return Err(plus_la());
    }
    retirees.push(cle.clone());
    fait(atelier, dit!("Police retirée").into(), None, vec![marquees(atelier, retirees)])
}
