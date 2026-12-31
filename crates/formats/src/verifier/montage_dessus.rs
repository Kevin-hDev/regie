//! Les textes, les images et les sous-titres d'un montage, et les effets de ses plans.
use regie_langues::dit;
use super::finition::entre;
use super::montage::CALCUL;
use super::refus;
use crate::{bornes::*, Animation, ContenuDessus, Couleurs, Dessus, Erreur, Montage, Phrase, Plan, SousTitres, StyleSousTitres, StyleTexte};
use std::collections::HashSet;

pub(super) fn effets(plan: &Plan) -> Result<(), Erreur> {
    let Couleurs { lumiere, contraste, saturation } = plan.couleurs;
    let couleurs = [lumiere, contraste, saturation].iter().all(|part| entre(*part, -1.0, 1.0));
    let mouvement = plan.mouvement.is_none_or(|m| [m.de, m.a].iter().all(|zoom| entre(*zoom, 1.0, MOUVEMENT_MAX)));
    let transition = plan.transition.is_none_or(|t| entre(t.duree_s, TRANSITION_MIN_S, TRANSITION_MAX_S));
    if couleurs && mouvement && transition && entre(plan.vitesse, VITESSE_PLAN_MIN, VITESSE_PLAN_MAX) {
        Ok(())
    } else {
        Err(refus(&dit!("Vitesse d'un plan de {VITESSE_PLAN_MIN} à {VITESSE_PLAN_MAX}, mouvement de 1 à {MOUVEMENT_MAX}, transition de {TRANSITION_MIN_S} à {TRANSITION_MAX_S} secondes, couleurs de -1 à 1.")))
    }
}

pub(super) fn dessus(dessus: &Dessus) -> Result<(), Erreur> {
    if !entre(dessus.debut_s, 0.0, MONTAGE_MAX_S) || !entre(dessus.duree_s, PARTIE_MIN_S, MONTAGE_MAX_S) {
        return Err(refus(dit!("Ce texte ou cette image est trop court, trop long, ou placé hors de la vidéo.")));
    }
    let place = [dessus.x, dessus.y].iter().all(|ecart| entre(*ecart, -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX));
    if !place || !entre(dessus.rotation, -ROTATION_PLAN_MAX, ROTATION_PLAN_MAX) || !entre(dessus.opacite, 0.0, 1.0) {
        return Err(refus(dit!("Ce texte ou cette image est posé trop loin du cadre, ou tourne de plus d'un tour.")));
    }
    match &dessus.contenu {
        ContenuDessus::Texte { texte, style: s } => {
            if !ecrit(texte, TEXTE_MONTAGE_CARACTERES, |c| c == '\n') {
                return Err(refus(&dit!("Un texte posé sur la vidéo a de 1 à {TEXTE_MONTAGE_CARACTERES} caractères.")));
            }
            style(s)
        }
        ContenuDessus::Media { .. } if [dessus.arrivee, dessus.depart].iter().any(|a| matches!(a, Animation::Lettres | Animation::Mots)) => {
            Err(refus(dit!("Une image n'a ni lettres ni mots : son arrivée et son départ sont d'une autre sorte.")))
        }
        ContenuDessus::Media { depart_s, largeur, .. } if entre(*depart_s, 0.0, MEDIA_MAX_S) && entre(*largeur, LARGEUR_DESSUS_MIN, LARGEUR_DESSUS_MAX) => Ok(()),
        ContenuDessus::Media { .. } => Err(refus(&dit!("Une image posée sur la vidéo a une largeur de {LARGEUR_DESSUS_MIN} à {LARGEUR_DESSUS_MAX} fois celle du cadre, et part d'un instant de son fichier."))),
    }
}

/// Ni vide, ni trop long, ni caractère invisible, hors ceux que `permis` laisse.
fn ecrit(texte: &str, max: usize, permis: impl Fn(char) -> bool) -> bool {
    !texte.trim().is_empty() && texte.chars().count() <= max && !texte.chars().any(|c| c.is_control() && !permis(c))
}

fn couleur(texte: &str) -> bool {
    texte.strip_prefix('#').is_some_and(|chiffres| chiffres.len() == 6 && chiffres.bytes().all(|o| o.is_ascii_hexdigit()))
}

fn style(style: &StyleTexte) -> Result<(), Erreur> {
    let contour = style.contour.as_ref().is_none_or(|c| couleur(&c.couleur) && entre(c.epaisseur, 0.0, CONTOUR_TEXTE_MAX));
    let fond = style.fond.as_ref().is_none_or(|f| couleur(&f.couleur) && entre(f.opacite, 0.0, 1.0));
    if contour && fond && couleur(&style.couleur) && entre(style.taille, TAILLE_TEXTE_MIN, TAILLE_TEXTE_MAX) && entre(style.largeur, LARGEUR_DESSUS_MIN, LARGEUR_DESSUS_MAX) {
        effets_du_style(style)
    } else {
        Err(refus(&dit!("Style d'un texte : taille de {TAILLE_TEXTE_MIN} à {TAILLE_TEXTE_MAX}, contour de {CONTOUR_TEXTE_MAX} au plus, couleurs écrites comme #ffcc00.")))
    }
}

fn effets_du_style(style: &StyleTexte) -> Result<(), Erreur> {
    let ombre = style.ombre.as_ref().is_none_or(|o| couleur(&o.couleur) && entre(o.opacite, 0.0, 1.0) && entre(o.flou, 0.0, OMBRE_TEXTE_MAX) && [o.x, o.y].iter().all(|pas| entre(*pas, -OMBRE_TEXTE_MAX, OMBRE_TEXTE_MAX)));
    let lueur = style.lueur.as_ref().is_none_or(|l| couleur(&l.couleur) && entre(l.force, 0.0, 1.0));
    let fond = style.fond.as_ref().is_none_or(|f| entre(f.arrondi, 0.0, ARRONDI_FOND_MAX) && entre(f.marge, 0.0, MARGE_FOND_MAX));
    if ombre && lueur && fond && style.degrade.as_deref().is_none_or(couleur) && entre(style.interlettrage, INTERLETTRAGE_MIN, INTERLETTRAGE_MAX) {
        Ok(())
    } else {
        Err(refus(&dit!("Effets d'un texte : écart des lettres de {INTERLETTRAGE_MIN} à {INTERLETTRAGE_MAX}, flou et décalage de l'ombre de {OMBRE_TEXTE_MAX} au plus, arrondi du fond de {ARRONDI_FOND_MAX} au plus et sa marge de {MARGE_FOND_MAX} au plus, force de la lueur de 0 à 1.")))
    }
}

pub(super) fn style_des_sous_titres(s: &StyleSousTitres, hauteur: f64) -> Result<(), Erreur> {
    if !entre(hauteur, 0.0, 1.0) {
        return Err(refus(dit!("Les sous-titres restent dans l'image : leur hauteur va de 0 à 1.")));
    }
    let accent = [&s.accent.couleur, &s.accent.cadre].into_iter().flatten().all(|c| couleur(c));
    if !accent || s.mots_affiches.is_some_and(|mots| !(1..=MOTS_AFFICHES_MAX).contains(&mots)) {
        return Err(refus(&dit!("Des sous-titres montrent toute la phrase ou de 1 à {MOTS_AFFICHES_MAX} mots à la fois, et la couleur du mot dit s'écrit comme #ffcc00.")));
    }
    style(&s.texte)
}

pub(super) fn phrase(phrase: &Phrase) -> Result<(), Erreur> {
    let (debut, fin) = (phrase.debut_s, phrase.fin_s);
    let temps = entre(debut, 0.0, MEDIA_MAX_S) && entre(fin, 0.0, MEDIA_MAX_S) && debut < fin;
    let mots = phrase.mots.iter().all(|m| m.debut_s >= debut - CALCUL && m.debut_s <= m.fin_s && m.fin_s <= fin + CALCUL);
    if temps && mots && ecrit(&phrase.texte(), SOUS_TITRE_CARACTERES, |_| false) {
        Ok(())
    } else {
        Err(refus(&dit!("Un sous-titre a de 1 à {SOUS_TITRE_CARACTERES} caractères, et ses mots se disent entre son début et sa fin.")))
    }
}

pub(super) fn phrases(phrases: &[Phrase]) -> Result<(), Erreur> {
    if phrases.len() > SOUS_TITRES_MAX {
        return Err(trop_de_sous_titres());
    }
    let mut vues = HashSet::new();
    if !phrases.windows(2).all(|deux| deux[0].debut_s <= deux[1].debut_s) || !phrases.iter().all(|p| vues.insert(&p.id)) {
        return Err(refus(dit!("Les sous-titres d'un fichier vont dans l'ordre, chacun avec son identifiant.")));
    }
    phrases.iter().try_for_each(phrase)
}

fn trop_de_sous_titres() -> Erreur {
    refus(&dit!("Un montage porte au plus {SOUS_TITRES_MAX} sous-titres."))
}

/// Tout ce qui se pose par-dessus les plans.
pub(super) fn tout(montage: &Montage) -> Result<(), Erreur> {
    let textes = montage.dessus.iter().filter(|d| matches!(d.contenu, ContenuDessus::Texte { .. })).count();
    if textes > TEXTES_MAX || montage.dessus.len() - textes > IMAGES_DESSUS_MAX {
        return Err(refus(&dit!("Un montage porte au plus {TEXTES_MAX} textes et {IMAGES_DESSUS_MAX} images par-dessus.")));
    }
    montage.dessus.iter().try_for_each(dessus)?;
    let SousTitres { style, hauteur, medias, .. } = &montage.sous_titres;
    style_des_sous_titres(style, *hauteur)?;
    if medias.len() > MEDIAS_MAX || medias.iter().map(|m| m.phrases.len()).sum::<usize>() > SOUS_TITRES_MAX {
        return Err(trop_de_sous_titres());
    }
    medias.iter().try_for_each(|m| phrases(&m.phrases))
}
