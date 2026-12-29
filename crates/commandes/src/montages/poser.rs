//! Où vont les fichiers ajoutés : une vidéo ou une photo à la coupe la plus proche, un son sur la première piste libre de son rayon.
use super::changer::appliquer;
use super::monter::premier_plan;
use super::nommer::nommer;
use super::temps::place;
use crate::erreurs::refus;
use crate::horloge::nouvel_id;
use crate::pose::mixage::fin_de;
use regie_formats::{ChangementMontage, CodeErreur, Erreur, Genre, GesteMontage, Id, MediaMontage, Montage, Partie, Rayon, Volume};
use regie_langues::dit;

/// Un son de la bibliothèque garde son rayon ; un fichier de l'utilisateur est pris pour de la musique.
pub(super) type Ajoute = (MediaMontage, Rayon);

/// Le montage après l'ajout, et le nom du geste.
pub(super) fn composer(avant: &Montage, ajoutes: Vec<Ajoute>, a_s: Option<f64>, remplace: Option<&Id>) -> Result<(Montage, String), Erreur> {
    if let Some(id) = remplace {
        let (neuf, _) = ajoutes.into_iter().next().ok_or_else(super::sans_montage)?;
        return Ok((retrouver(avant, id, neuf)?, dit!("Fichier retrouvé").into()));
    }
    let mut apres = avant.clone();
    let Some(a_s) = a_s else {
        let nombre = ajoutes.len();
        ajoutes.into_iter().for_each(|(media, _)| garder(&mut apres, media));
        let quoi = dit!("Fichier ajouté au montage");
        let nom = if nombre > 1 { format!("{quoi} × {nombre}") } else { quoi.into() };
        return Ok((appliquer(&apres, true, &[])?, nom));
    };
    let mut faits = Vec::new();
    let format = apres.format;
    let cible = format.image_de(a_s);
    let rang = (0..=apres.plans.len()).min_by_key(|r| (place(&apres, *r) - cible).abs()).unwrap_or(0);
    // Les images d'abord : un plan inséré décale les sons déjà là, pas ceux qu'on pose avec lui.
    let (sons, images): (Vec<_>, Vec<_>) = ajoutes.into_iter().partition(|(media, _)| media.genre == Genre::Son);
    for (k, (media, _)) in images.into_iter().enumerate() {
        let plan = premier_plan(&media, format);
        garder(&mut apres, media);
        faits.push(ChangementMontage::PoserPlan { plan, rang: Some((rang + k) as u32) });
        apres = appliquer(&apres, true, &faits[faits.len() - 1..])?;
    }
    for (media, rayon) in sons {
        let (piste, neuve) = piste_libre(&apres, rayon, a_s, a_s + media.mesures.duree_s);
        let de = faits.len();
        if neuve {
            faits.push(ChangementMontage::PoserPiste { id: piste.clone(), sorte: rayon, coupee: false });
        }
        faits.push(ChangementMontage::PoserSon { piste, son: son(&media.id, rayon, a_s) });
        garder(&mut apres, media);
        apres = appliquer(&apres, true, &faits[de..])?;
    }
    Ok((apres, nommer(GesteMontage::Ajouter, &faits)))
}

/// Le même fichier désigné deux fois n'est qu'un média.
fn garder(montage: &mut Montage, media: MediaMontage) {
    if montage.media(&media.id).is_none() {
        montage.medias.push(media);
    }
}

fn piste_libre(montage: &Montage, rayon: Rayon, debut_s: f64, fin_s: f64) -> (Id, bool) {
    let libre = |s: &Partie| fin_s <= s.debut_s + 1e-9 || debut_s >= fin_de(s.debut_s, s.duree_s, montage.reste_s(s), montage.duree_s()) - 1e-9;
    let piste = montage.pistes.iter().find(|p| p.sorte == rayon && !p.coupee && p.parties.iter().all(libre));
    piste.map_or_else(|| (nouvel_id(), true), |p| (p.id.clone(), false))
}

fn son(morceau: &Id, rayon: Rayon, debut_s: f64) -> Partie {
    let (db, fondu_fin_s) = match rayon {
        Rayon::Musique => (-19.0, 1.5),
        Rayon::Voix => (0.0, 0.0),
        Rayon::Bruitage | Rayon::Image => (-12.0, 0.0),
    };
    Partie { id: nouvel_id(), morceau: morceau.clone(), debut_s, depart_s: 0.0, duree_s: None, vitesse: 1.0, garder_hauteur: true, volume: Volume::Constant(db), fondu_debut_s: 0.0, fondu_fin_s, baisse_db: None }
}

/// « Retrouver le fichier » : l'identifiant reste, ce qui s'en sert aussi.
fn retrouver(avant: &Montage, id: &Id, neuf: MediaMontage) -> Result<Montage, Erreur> {
    let mut apres = avant.clone();
    let format = apres.format;
    let duree = neuf.mesures.duree_s + format.instant_de(1) + 1e-9;
    let plans = apres.plans.iter().filter(|p| p.media == *id && neuf.genre != Genre::Image).map(|p| p.debut_s + p.duree_s);
    let sons = apres.sons().filter(|s| s.morceau == *id).map(|s| s.depart_s + s.duree_s.unwrap_or(0.0) * s.vitesse);
    let trop_court = plans.chain(sons).any(|fin| fin > duree);
    let ancien = apres.medias.iter_mut().find(|m| m.id == *id).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce plan, ce son ou ce fichier n'est plus dans le montage. Relis-le, puis recommence.")))?;
    if ancien.genre != neuf.genre {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Choisis un fichier du même genre que celui qu'il remplace.")));
    }
    if trop_court {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier est plus court que ce que le montage en utilise. Choisis-en un plus long.")));
    }
    *ancien = MediaMontage { id: id.clone(), ..neuf };
    appliquer(&apres, true, &[])
}
