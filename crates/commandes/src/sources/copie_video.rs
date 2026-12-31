//! Une vidéo dupliquée : ses textes, son montage, et les fichiers de son dossier dont le montage se sert. Ce qui a été fait de la
//! première (version finale, sorties, retours) reste à elle. Les fichiers d'abord, la fiche en dernier : coupée, il n'en reste
//! qu'un dossier dont Régie ne sait rien.
use super::ajouter::trop_de_videos;
use super::creer::{ou, par_dossier};
use super::dossier_video::DossierVideo;
use super::dupliquer::{cloner, nommer, Depart, Ecart, Posees};
use super::lieux::suivre;
use super::proposition::Unite;
use super::rapprocher::nouvelle;
use super::releve::{lignee, relatif, MARQUE_MEDIAS, MEDIAS};
use super::reperes::Reperes;
use crate::atelier::{self, Atelier, D_UNE_VIDEO};
use crate::chemins::resoudre;
use crate::ecriture::{effacer_les_restes, nom_a_cote, pas};
use crate::erreurs::{change_ailleurs, disque, refus};
use crate::etat::Etat;
use crate::historique::{en_suspens, inscrire, Changement, Entree};
use crate::noms::nettoyer;
use crate::reperes::repere;
use crate::{montages, Regie};
use regie_formats::bornes::{NOM_CARACTERES, VIDEOS_MAX};
use regie_formats::{CodeErreur, ControleNote, Erreur, Etape, Evenement, Fiche, GenreTravail, Id, Montage, OrigineMedia, Piece, Role, Source, VideoCreee};
use regie_langues::dit;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Ce qu'il y a à copier, relevé avant de rien écrire.
struct Modele {
    atelier: PathBuf,
    fiche: Fiche,
    montage: Option<Montage>,
    source: Source,
    racine: PathBuf,
    /// Le dossier qui recevra le sien, relatif à la source ; vide pour elle-même.
    dans: String,
    copies: Vec<Copie>,
    /// Les dossiers à créer dans le sien, du plus haut au plus profond.
    dedans: BTreeSet<String>,
}

struct Copie {
    depart: Depart,
    /// Relatif à la source de la première.
    avant: String,
    /// Relatif au dossier de la nouvelle ; vide pour ce dossier.
    place: String,
}

pub(crate) fn dupliquer_la_video(regie: &Regie, video: &Id) -> Result<VideoCreee, Erreur> {
    let modele = relever(&mut *regie.etat()?, &regie.lieux.donnees, video)?;
    regie.travaux.sur_place(GenreTravail::Copie, |suivi| {
        let dossier = if modele.dans.is_empty() { modele.racine.clone() } else { resoudre(&modele.racine, &modele.dans)? };
        effacer_les_restes(&dossier).map_err(disque)?;
        let mut posees = Posees::default();
        for (rang, copie) in modele.copies.iter().enumerate() {
            suivi.continuer()?;
            suivi.avancer(rang as f64 / modele.copies.len() as f64);
            posees.0.push(nom_a_cote(&dossier));
            cloner(&copie.depart, &posees.0[rang], |_| suivi.continuer())?;
        }
        suivi.continuer()?;
        ranger(&mut *regie.etat()?, &regie.lieux.donnees, modele, posees)
    })
}

fn relever(etat: &mut Etat, donnees: &Path, video: &Id) -> Result<Modele, Erreur> {
    let atelier = etat.atelier(donnees)?;
    if atelier.fiches.par_id.len() >= VIDEOS_MAX {
        return Err(trop_de_videos());
    }
    let fiche = atelier.video(video)?.clone();
    let montage = montages::modifiables(&atelier.racine, video)?;
    let lieu = atelier.racine.clone();
    let origine = atelier.fiche.sources.iter().find(|s| s.id == fiche.source).cloned();
    let depuis = etat.sources().racine(&fiche.source)?;
    // Un fichier parmi d'autres n'a pas de dossier à lui : sa copie va dans « Mes vidéos », et son montage garde ses fichiers où ils sont.
    let a_elle = origine.filter(|s| par_dossier(s).is_ok() && !fiche.dossier.is_empty());
    let sien = a_elle.as_ref().map(|_| format!("{}/", fiche.dossier));
    let (source, racine) = a_elle.map_or_else(|| ou(etat, donnees, None), |source| Ok((source, depuis.clone())))?;
    let dans = sien.as_ref().and_then(|_| fiche.dossier.rsplit_once('/')).map_or("", |(dans, _)| dans).to_owned();

    let mut dedans: BTreeSet<String> = D_UNE_VIDEO.iter().filter(|place| sien.as_ref().is_none_or(|sien| depuis.join(sien).join(place).is_dir())).map(|place| (*place).to_owned()).collect();
    let textes = [Role::Script, Role::Legende].iter().filter_map(|role| fiche.pieces.get(role)).map(|piece| &piece.chemin);
    let medias = montage.iter().flat_map(|m| &m.medias).filter_map(|media| match &media.origine {
        OrigineMedia::Fichier { source, chemin, .. } if *source == fiche.source => sien.as_ref().is_some_and(|sien| chemin.starts_with(sien)).then_some(chemin),
        _ => None,
    });
    let mut copies = Vec::new();
    for avant in textes.chain(medias).collect::<BTreeSet<_>>() {
        // Parti du disque : il manque aussi à la première, et sa copie n'a rien de plus à en dire.
        let Some(depart) = depart(&depuis, avant)? else { continue };
        let place = match sien.as_ref().and_then(|sien| avant.strip_prefix(sien.as_str())) {
            Some(reste) => reste.rsplit_once('/').map_or("", |(place, _)| place),
            None if sien.is_some() => "",
            None => atelier::SCRIPT,
        };
        dedans.extend(lignee(place).map(str::to_owned));
        copies.push(Copie { depart, avant: avant.clone(), place: place.to_owned() });
    }
    Ok(Modele { atelier: lieu, fiche, montage, source, racine, dans, copies, dedans })
}

fn depart(racine: &Path, relatif: &str) -> Result<Option<Depart>, Erreur> {
    let chemin = match resoudre(racine, relatif) {
        Err(absent) if absent.code == CodeErreur::Introuvable => return Ok(None),
        autre => autre?,
    };
    match Depart::lire(chemin) {
        Ok(depart) => Ok(Some(depart)),
        Err(Ecart::Absent | Ecart::PasUnFichier) => Ok(None),
        Err(Ecart::EnLigne) => Err(refus(CodeErreur::FichierIllisible, dit!("Un de ces fichiers est resté en ligne. Télécharge-le sur cet ordinateur, puis recommence."))),
    }
}

fn ranger(etat: &mut Etat, donnees: &Path, modele: Modele, posees: Posees) -> Result<VideoCreee, Erreur> {
    let Modele { atelier: lieu, fiche: premiere, montage, source, racine, dans, copies, dedans } = modele;
    let atelier = etat.atelier(donnees)?;
    if atelier.racine != lieu {
        return Err(change_ailleurs());
    }
    if atelier.fiches.par_id.len() >= VIDEOS_MAX {
        return Err(trop_de_videos());
    }
    let titre = titre_libre(atelier, &premiere.titre);
    let etape = premiere_etape(atelier, &premiere.etape);
    let dedans: Vec<&str> = dedans.iter().map(String::as_str).collect();
    // Les fichiers repris avant leur dossier, qui ne s'efface que vide : dans l'ordre inverse de ces deux lignes.
    let mut dossier = DossierVideo::creer(atelier, &source, &racine, &dans, &nettoyer(&titre), &dedans).map_err(disque)?;
    let mut posees = posees;
    let sien = racine.join(&dossier.nom);

    let mut neufs = BTreeMap::new();
    for (copie, posee) in copies.iter().zip(&mut posees.0) {
        *posee = pas().and_then(|()| nommer(&copie.depart, posee, &sien.join(&copie.place), |_| false)).map_err(disque)?;
        neufs.insert(copie.avant.as_str(), relatif(&racine, posee).ok_or_else(|| disque(ErrorKind::InvalidFilename.into()))?);
    }
    for medias in dedans.iter().filter(|d| d.rsplit('/').next() == Some(MEDIAS)) {
        // Sans sa marque, ce dossier passerait pour un dossier de l'utilisateur.
        let marque = sien.join(medias).join(MARQUE_MEDIAS);
        File::create_new(&marque).map_err(disque)?;
        posees.0.push(marque);
    }

    if !atelier.fiche.sources.iter().any(|s| s.id == source.id) {
        suivre(etat, donnees, &racine, &source)?;
    }
    let atelier = etat.atelier(donnees)?;
    let mut pieces = BTreeMap::new();
    for role in [Role::Script, Role::Legende] {
        if let Some(chemin) = premiere.pieces.get(&role).and_then(|piece| neufs.get(piece.chemin.as_str())) {
            let repere = repere(&racine.join(chemin)).map_err(disque)?;
            pieces.insert(role, Piece { chemin: chemin.clone(), repere, choisi: true });
        }
    }
    let unite = Unite { dossier: &dossier.nom, titre, pieces: BTreeMap::new(), fichiers: Vec::new() };
    let controle = ControleNote { compte: premiere.controle.compte, sans: premiere.controle.sans, ..ControleNote::default() };
    let fiche = Fiche { etape, idee: premiere.idee, accroche: premiere.accroche, legendes: premiere.legendes, controle, pieces, ..nouvelle(&source.id, &unite, &mut Reperes::new(racine)) };
    let video = fiche.id.clone();
    let mut changements = vec![Changement::Fiche(video.clone(), Some(Box::new(fiche)))];
    if let Some(mut montage) = montage {
        for media in &mut montage.medias {
            if let OrigineMedia::Fichier { source: de, chemin, .. } = &mut media.origine {
                if let Some(neuf) = neufs.get(chemin.as_str()).filter(|_| *de == premiere.source) {
                    chemin.clone_from(neuf);
                }
            }
        }
        changements.push(Changement::Montage(video.clone(), Some(Box::new(Montage { video: video.clone(), revision: 0, ..montage }))));
    }
    let inscrite = inscrire(atelier, Entree::nouvelle(dit!("Vidéo dupliquée"), None, Vec::new()), changements);
    // Notée, la fiche se finira, et ses fichiers doivent être là.
    if inscrite.is_ok() || en_suspens(atelier) {
        posees.0.clear();
        dossier.garder();
    }
    // Une fiche de plus est toujours une action.
    let action = inscrite?.ok_or_else(|| disque(ErrorKind::Other.into()))?;
    etat.annonces.extend([Evenement::Atelier, Evenement::Idees, Evenement::Videos { videos: None }]);
    Ok(VideoCreee { video, action })
}

/// « Titre (copie) », puis « Titre (copie 2) »… La copie d'une copie repart du premier titre.
fn titre_libre(atelier: &Atelier, titre: &str) -> String {
    let mot = dit!("copie");
    let numero = |fin: &str| fin.strip_suffix(')').and_then(|fin| fin.strip_prefix(mot)).is_some_and(|n| n.is_empty() || n.strip_prefix(' ').is_some_and(|n| n.parse::<u32>().is_ok()));
    let base = titre.rsplit_once(" (").filter(|(_, fin)| numero(fin)).map_or(titre, |(base, _)| base);
    let pris: HashSet<&str> = atelier.fiches.par_id.values().map(|f| f.titre.as_str()).collect();
    let mut rang = 1;
    loop {
        let fin = if rang == 1 { format!(" ({mot})") } else { format!(" ({mot} {rang})") };
        let essai: String = base.chars().take(NOM_CARACTERES - fin.chars().count()).chain(fin.chars()).collect();
        if !pris.contains(essai.as_str()) {
            return essai;
        }
        rang += 1;
    }
}

/// Celle d'une vidéo neuve : la première de sa liste, ou de la première liste si elle n'est plus dans aucune.
fn premiere_etape(atelier: &Atelier, etape: &Etape) -> Etape {
    let listes = &atelier.fiche.listes;
    let sienne = listes.iter().find(|l| matches!(etape, Etape::EnCours { liste, .. } if *liste == l.id)).or(listes.first());
    sienne.and_then(|l| l.etapes.first().map(|e| Etape::EnCours { liste: l.id.clone(), etape: e.id.clone() })).unwrap_or(Etape::ATrier)
}
