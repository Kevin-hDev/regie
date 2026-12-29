//! Où vont les fichiers ajoutés : une vidéo ou une photo à la coupe la plus proche, un son sur la première piste libre de son rayon.
use super::changer::{appliquer, au_plus, plus_la};
use super::monter::premier_plan;
use super::nommer::nommer;
use super::temps::place;
use crate::erreurs::refus;
use crate::horloge::nouvel_id;
use crate::pose::mixage::fin_de;
use regie_formats::bornes::PARTIE_MIN_S;
use regie_formats::{ChangementMontage, CodeErreur, ContenuDessus, Erreur, Genre, GesteMontage, Id, MediaMontage, Montage, Partie, Rayon, Volume};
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
        let a_s = depart_du_son(&apres, rayon, a_s);
        let (piste, neuve) = piste_libre(&apres, rayon, a_s, a_s + media.mesures.duree_s);
        let de = faits.len();
        if neuve {
            faits.push(ChangementMontage::PoserPiste { id: piste.clone(), sorte: rayon, coupee: false });
        }
        faits.push(ChangementMontage::PoserSon { piste, son: son(&media.id, rayon, a_s) });
        garder(&mut apres, media);
        apres = appliquer(&apres, true, &faits[de..])?;
    }
    Ok((apres, nommer(avant, GesteMontage::Ajouter, &faits)))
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

/// Une musique posée là où tout s'arrête ne s'entendrait pas : elle part du début. Seule, elle fait durer le montage et reste où
/// on la pose. Le même calcul que `departDuSon`, dans la page.
fn depart_du_son(montage: &Montage, rayon: Rayon, a_s: f64) -> f64 {
    let seule = montage.plans.is_empty() && montage.dessus.is_empty() && montage.pistes.iter().all(|p| p.sorte == Rayon::Musique);
    if rayon == Rayon::Musique && !seule && a_s + PARTIE_MIN_S > montage.duree_s() { 0.0 } else { a_s }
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
    let ancien = avant.media(id).ok_or_else(plus_la)?;
    if ancien.genre != neuf.genre {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Choisis un fichier du même genre que celui qu'il remplace.")));
    }
    let format = avant.format;
    let duree = neuf.mesures.duree_s + format.instant_de(1) + 1e-9;
    let sons = avant.sons().filter(|s| s.morceau == *id).map(|s| s.depart_s + s.duree_s.unwrap_or(0.0) * s.vitesse);
    // Une vidéo par-dessus peut durer plus que son fichier : il n'en faut que ce que l'ancien en montrait.
    let dessus = avant.dessus.iter().filter_map(|d| match &d.contenu {
        ContenuDessus::Media { media, depart_s, .. } if media == id => Some((depart_s + d.duree_s).min(ancien.mesures.duree_s)),
        _ => None,
    });
    if avant.plans.iter().any(|p| p.media == *id && format.image_de(p.duree_s) > au_plus(format, &neuf, p)) || sons.chain(dessus).any(|fin| fin > duree) {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Ce fichier est plus court que ce que le montage en utilise. Choisis-en un plus long.")));
    }
    let mut apres = avant.clone();
    if let Some(media) = apres.medias.iter_mut().find(|m| m.id == *id) {
        *media = MediaMontage { id: id.clone(), ..neuf };
    }
    appliquer(&apres, true, &[])
}
