//! Un montage, à sa lecture et avant de l'écrire, et ce qu'un geste veut y changer. Les mêmes bornes des deux côtés : une valeur
//! hors d'elles ferait un film que l'aperçu et la fabrication ne montreraient pas pareil.
use regie_langues::dit;
use super::finition::{entre, partie, volume};
use super::{chemins_courts, montage_dessus, noms_courts, refus};
use crate::{bornes::*, AjoutMontage, CadragePlan, ChangementMontage, ContenuDessus, Coupe, Erreur, Genre, Id, MediaMontage, Montage, OrigineMedia, Partie, Plan, Rayon};
use std::collections::{BTreeSet, HashSet};

/// Deux bords justes, additionnés, dépassent parfois leur limite d'un milliardième.
pub(super) const CALCUL: f64 = 1e-9;

pub(super) fn changements(changements: &[ChangementMontage]) -> Result<(), Erreur> {
    if changements.len() > CHANGEMENTS_MAX {
        return Err(refus(&dit!("Il y a trop de changements d'un seul coup : {CHANGEMENTS_MAX} au plus.")));
    }
    changements.iter().try_for_each(|changement| match changement {
        ChangementMontage::PoserPlan { plan: p, .. } => plan(p),
        ChangementMontage::CouperPlan { a_s, .. } if !entre(*a_s, 0.0, MONTAGE_MAX_S) => Err(refus(dit!("Cette seconde n'existe pas dans la vidéo."))),
        ChangementMontage::PoserPiste { sorte: s, .. } => sorte(*s),
        ChangementMontage::PoserSon { son: s, .. } => son(s),
        ChangementMontage::Format { format } => cadence(format.images_par_s),
        ChangementMontage::PoserDessus { dessus, .. } => montage_dessus::dessus(dessus),
        ChangementMontage::StyleSousTitres { style, hauteur, .. } => montage_dessus::style_des_sous_titres(style, *hauteur),
        ChangementMontage::PoserPhrases { phrases, .. } => montage_dessus::phrases(phrases),
        ChangementMontage::PoserPhrase { phrase, .. } => montage_dessus::phrase(phrase),
        ChangementMontage::CouperPlan { .. } | ChangementMontage::RetirerPlan { .. } | ChangementMontage::RetirerSon { .. } | ChangementMontage::RetirerMedia { .. } => Ok(()),
        ChangementMontage::RetirerDessus { .. } | ChangementMontage::RetirerPhrase { .. } | ChangementMontage::PlansMuets { .. } => Ok(()),
    })
}

pub(super) fn ajouts(ajouts: &[AjoutMontage], a_s: Option<f64>, remplace: bool) -> Result<(), Erreur> {
    if ajouts.is_empty() || ajouts.len() > MEDIAS_MAX || remplace && ajouts.len() != 1 {
        return Err(refus(&dit!("Ajoute entre 1 et {MEDIAS_MAX} fichiers à la fois, et un seul pour en retrouver un.")));
    }
    if a_s.is_some_and(|a_s| !entre(a_s, 0.0, MONTAGE_MAX_S)) {
        return Err(refus(dit!("Cette seconde n'existe pas dans la vidéo.")));
    }
    ajouts.iter().try_for_each(|ajout| match ajout {
        AjoutMontage::Lieu { lieu } => super::chemin(lieu),
        AjoutMontage::Fichier { chemin, .. } => super::chemin(chemin),
        AjoutMontage::Element { .. } | AjoutMontage::Livre { .. } => Ok(()),
    })
}

/// Demandes d'IA : leurs refus sont en français, comme tout ce que Régie répond à une IA.
pub(super) fn fenetre(de_s: Option<f64>, a_s: Option<f64>) -> Result<(), Erreur> {
    let dedans = [de_s, a_s].into_iter().flatten().all(|s| entre(s, 0.0, MONTAGE_MAX_S));
    if dedans && !de_s.zip(a_s).is_some_and(|(de, a)| de >= a) { Ok(()) } else { Err(refus("La fenêtre va de de_s à a_s : deux secondes de la vidéo, la première avant la seconde.")) }
}

pub(super) fn instants(instants: &[f64]) -> Result<(), Erreur> {
    if (1..=IMAGES_MONTAGE_MAX).contains(&instants.len()) && instants.iter().all(|s| entre(*s, 0.0, MONTAGE_MAX_S)) {
        Ok(())
    } else {
        Err(refus(&format!("Demande de 1 à {IMAGES_MONTAGE_MAX} instants, en secondes, à partir de 0 et dans la vidéo.")))
    }
}

fn plan(plan: &Plan) -> Result<(), Erreur> {
    if !entre(plan.debut_s, 0.0, MEDIA_MAX_S) || !entre(plan.duree_s, PARTIE_MIN_S, MONTAGE_MAX_S) {
        return Err(refus(dit!("Ce plan est trop court, trop long, ou pris hors de son fichier.")));
    }
    if !entre(plan.fondu_debut_s, 0.0, FONDU_MAX_S) || !entre(plan.fondu_fin_s, 0.0, FONDU_MAX_S) {
        return Err(refus(&dit!("Fondus de {FONDU_MAX_S} secondes au plus.")));
    }
    if !volume(&plan.volume) {
        return Err(refus(&dit!("Volume de {VOLUME_MIN_DB} à {VOLUME_MAX_DB} dB, en {POINTS_VOLUME_MAX} points au plus.")));
    }
    montage_dessus::effets(plan)?;
    cadrage(&plan.cadrage)
}

fn cadrage(cadrage: &CadragePlan) -> Result<(), Erreur> {
    let Coupe { gauche, haut, droite, bas } = cadrage.coupe;
    let coupe = [gauche, haut, droite, bas].iter().all(|bord| entre(*bord, 0.0, COUPE_MAX)) && [gauche + droite, haut + bas].iter().all(|deux| *deux <= COUPES_OPPOSEES_MAX + CALCUL);
    let place = [cadrage.x, cadrage.y].iter().all(|ecart| entre(*ecart, -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX));
    if coupe && place && entre(cadrage.zoom, ZOOM_PLAN_MIN, ZOOM_PLAN_MAX) && entre(cadrage.rotation, -ROTATION_PLAN_MAX, ROTATION_PLAN_MAX) && entre(cadrage.opacite, 0.0, 1.0) {
        Ok(())
    } else {
        Err(refus(&dit!("Cadrage : zoom de {ZOOM_PLAN_MIN} à {ZOOM_PLAN_MAX}, un tour au plus, et il doit rester de l'image.")))
    }
}

fn sorte(sorte: Rayon) -> Result<(), Erreur> {
    if sorte == Rayon::Image { Err(refus(dit!("Une image ne va pas sur une piste de son."))) } else { Ok(()) }
}

fn son(son: &Partie) -> Result<(), Erreur> {
    if son.baisse_db.is_some_and(|db| !entre(db, BAISSE_MIN_DB, BAISSE_MAX_DB)) {
        return Err(refus(&dit!("Une musique baisse sous la voix de {BAISSE_MIN_DB} à {BAISSE_MAX_DB} dB.")));
    }
    partie(son)
}

pub(super) fn cadence(images_par_s: u32) -> Result<(), Erreur> {
    if CADENCES.contains(&images_par_s) { Ok(()) } else { Err(refus(dit!("Un montage a 24, 25, 30, 50 ou 60 images par seconde."))) }
}

pub(super) fn panne(panne: Option<&str>) -> Result<(), Erreur> {
    if panne.is_some_and(|p| p.chars().count() > PANNE_CARACTERES) { Err(refus(&dit!("Ce texte est trop long : {PANNE_CARACTERES} caractères au plus."))) } else { Ok(()) }
}

fn media(media: &MediaMontage) -> Result<(), Erreur> {
    let mesures = &media.mesures;
    if !matches!(media.genre, Genre::Video | Genre::Son | Genre::Image) {
        return Err(refus(dit!("Un montage prend des vidéos, des photos et des sons, rien d'autre.")));
    }
    if !entre(mesures.duree_s, 0.0, MEDIA_MAX_S) {
        return Err(refus(dit!("Un fichier d'un montage dure quatre heures au plus.")));
    }
    let origine = match &media.origine {
        OrigineMedia::Fichier { chemin, repere, .. } => chemins_courts([chemin].into_iter()) && noms_courts([&repere.bouts].into_iter()),
        OrigineMedia::Bibliotheque {} => true,
    };
    if origine && chemins_courts([&media.nom].into_iter()) && noms_courts(mesures.codec_video.iter().chain(&mesures.codec_son)) { Ok(()) } else { Err(illisible()) }
}

fn illisible() -> Erreur {
    refus(dit!("Ce montage ne se lit pas."))
}

impl Montage {
    pub fn verifier(&self) -> Result<(), Erreur> {
        if self.plans.len() > PLANS_MAX {
            return Err(refus(&dit!("Un montage tient {PLANS_MAX} plans au plus.")));
        }
        if self.pistes.len() > PISTES_MAX || self.sons().count() > SONS_MONTAGE_MAX {
            return Err(refus(&dit!("Un montage tient {SONS_MONTAGE_MAX} sons sur huit pistes au plus.")));
        }
        if self.medias.len() > MEDIAS_MAX {
            return Err(refus(&dit!("Un montage tient {MEDIAS_MAX} fichiers au plus.")));
        }
        cadence(self.format.images_par_s)?;
        self.medias.iter().try_for_each(media)?;
        self.plans.iter().try_for_each(plan)?;
        self.pistes.iter().try_for_each(|piste| sorte(piste.sorte))?;
        self.sons().try_for_each(son)?;
        montage_dessus::tout(self)?;
        if self.pistes.iter().filter(|p| p.sorte != Rayon::Musique).flat_map(|p| &p.parties).any(|s| s.vitesse != 1.0 || s.baisse_db.is_some()) {
            return Err(refus(dit!("La vitesse et « Baisser sous la voix » ne se règlent que sur une musique.")));
        }
        self.se_tient()?;
        if self.duree_s() > MONTAGE_MAX_S { Err(refus(dit!("Un montage dure deux heures au plus."))) } else { Ok(()) }
    }

    /// Chaque identifiant une fois, et rien qui désigne un fichier absent, ou d'un autre genre.
    fn se_tient(&self) -> Result<(), Erreur> {
        let mut vus = HashSet::new();
        let poses = self.plans.iter().map(|p| &p.id).chain(self.pistes.iter().map(|p| &p.id)).chain(self.sons().map(|s| &s.id)).chain(self.dessus.iter().map(|d| &d.id));
        let mut sous_titres = HashSet::new();
        let medias: BTreeSet<&Id> = self.medias.iter().map(|m| &m.id).collect();
        if !poses.into_iter().all(|id| vus.insert(id)) || medias.len() < self.medias.len() || !self.sous_titres.medias.iter().all(|m| sous_titres.insert(&m.media)) {
            return Err(refus(dit!("Deux éléments de ce montage portent le même identifiant.")));
        }
        let genre = |id: &Id| self.media(id).map(|m| m.genre).ok_or_else(illisible);
        for plan in &self.plans {
            if genre(&plan.media)? == Genre::Son {
                return Err(refus(dit!("Un son ne va pas parmi les plans. Pose-le sur une piste de son.")));
            }
        }
        for dessus in &self.dessus {
            if let ContenuDessus::Media { media, .. } = &dessus.contenu {
                if genre(media)? == Genre::Son {
                    return Err(refus(dit!("Un son ne se voit pas. Pose-le sur une piste de son.")));
                }
            }
        }
        for son in self.sons() {
            if genre(&son.morceau)? == Genre::Image {
                return Err(refus(dit!("Une image ne s'écoute pas. Choisis une musique, un bruitage ou une voix.")));
            }
        }
        Ok(())
    }
}
