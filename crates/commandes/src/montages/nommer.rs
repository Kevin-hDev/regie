//! Le nom d'un geste du montage dans l'historique.
use super::dessus::media;
use regie_formats::{ChangementMontage, GesteMontage, Id, Montage};
use regie_langues::dit;

/// Ce dont le geste parle. Un plan emmène ses sons et ses textes : c'est de lui qu'on parle.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sujet {
    Plan,
    Son,
    Image,
    Texte,
    Autre,
}

fn sujet(avant: &Montage, changement: &ChangementMontage) -> Sujet {
    use ChangementMontage::{CouperPlan, PoserDessus, PoserPlan, PoserSon, RetirerDessus, RetirerPlan, RetirerSon};
    let par_dessus = |image: bool| if image { Sujet::Image } else { Sujet::Texte };
    let retiree = |id: &Id| avant.dessus.iter().any(|d| d.id == *id && media(d).is_some());
    match changement {
        PoserPlan { .. } | RetirerPlan { .. } | CouperPlan { .. } => Sujet::Plan,
        PoserSon { .. } | RetirerSon { .. } => Sujet::Son,
        PoserDessus { dessus, .. } => par_dessus(media(dessus).is_some()),
        RetirerDessus { id } => par_dessus(retiree(id)),
        _ => Sujet::Autre,
    }
}

/// `avant` dit si ce qu'on retire est un texte ou une image.
pub(super) fn nommer(avant: &Montage, geste: GesteMontage, changements: &[ChangementMontage]) -> String {
    use ChangementMontage::{PlansMuets, PoserPhrase, PoserPiste, PoserPlan};
    let sujets: Vec<Sujet> = changements.iter().map(|c| sujet(avant, c)).collect();
    let sujet = sujets.iter().copied().min().unwrap_or(Sujet::Autre);
    let quoi = match (geste, sujet) {
        (GesteMontage::Ajouter, Sujet::Plan) => dit!("Plan ajouté"),
        (GesteMontage::Ajouter, Sujet::Image) => dit!("Image par-dessus ajoutée"),
        (GesteMontage::Ajouter, Sujet::Texte) => dit!("Texte ajouté"),
        (GesteMontage::Ajouter, _) => dit!("Son ajouté"),
        (GesteMontage::Retirer, Sujet::Plan) => dit!("Plan retiré"),
        (GesteMontage::Retirer, Sujet::Son) => dit!("Son retiré"),
        (GesteMontage::Retirer, Sujet::Image) => dit!("Image par-dessus retirée"),
        (GesteMontage::Retirer, Sujet::Texte) => dit!("Texte retiré"),
        (GesteMontage::Retirer, Sujet::Autre) => dit!("Fichier retiré du montage"),
        (GesteMontage::Deplacer, Sujet::Plan) => dit!("Plan déplacé"),
        (GesteMontage::Deplacer, Sujet::Image) => dit!("Image par-dessus déplacée"),
        (GesteMontage::Deplacer, Sujet::Texte) => dit!("Texte déplacé"),
        (GesteMontage::Deplacer, _) => dit!("Son déplacé"),
        (GesteMontage::Dupliquer, Sujet::Plan) => dit!("Plan dupliqué"),
        (GesteMontage::Dupliquer, Sujet::Image) => dit!("Image par-dessus dupliquée"),
        (GesteMontage::Dupliquer, Sujet::Texte) => dit!("Texte dupliqué"),
        (GesteMontage::Dupliquer, _) => dit!("Son dupliqué"),
        (GesteMontage::SousTitres, _) if matches!(changements, [PoserPhrase { .. }]) => dit!("Sous-titre corrigé"),
        (GesteMontage::SousTitres, _) => dit!("Sous-titres changés"),
        // Le reste d'un texte ou d'une image se règle au même endroit : un seul nom.
        (_, Sujet::Image) => dit!("Image par-dessus changée"),
        (_, Sujet::Texte) | (GesteMontage::Texte, _) => dit!("Texte changé"),
        (GesteMontage::Raccourcir, Sujet::Plan) => dit!("Durée d'un plan changée"),
        (GesteMontage::Raccourcir, _) => dit!("Durée d'un son changée"),
        (GesteMontage::Couper, Sujet::Plan) => dit!("Plan coupé en deux"),
        (GesteMontage::Couper, _) => dit!("Son coupé en deux"),
        (GesteMontage::Remplacer, Sujet::Plan) => dit!("Plan remplacé"),
        (GesteMontage::Remplacer, _) => dit!("Son remplacé"),
        (GesteMontage::Volume, Sujet::Plan) => dit!("Volume d'un plan changé"),
        (GesteMontage::Volume, _) => dit!("Volume d'un son changé"),
        (GesteMontage::Vitesse, Sujet::Plan) => dit!("Vitesse du plan changée"),
        (GesteMontage::Vitesse, _) => dit!("Vitesse d'une musique changée"),
        (GesteMontage::Hauteur, Sujet::Plan) => dit!("Hauteur du son d'un plan changée"),
        (GesteMontage::Hauteur, _) => dit!("Hauteur d'une musique changée"),
        (GesteMontage::Cadrer, _) => dit!("Plan recadré"),
        (GesteMontage::Fondu, _) => dit!("Fondus changés"),
        (GesteMontage::BaisserSousLaVoix, _) => dit!("« Baisser sous la voix » changé"),
        (GesteMontage::Silence, _) if changements.iter().any(|c| matches!(c, PoserPiste { coupee: true, .. } | PlansMuets { muets: true }) || matches!(c, PoserPlan { plan, .. } if plan.muet)) => dit!("Son coupé"),
        (GesteMontage::Silence, _) => dit!("Son rallumé"),
        (GesteMontage::Detacher, _) => dit!("Son détaché de son plan"),
        (GesteMontage::Format, _) => dit!("Format du montage changé"),
        (GesteMontage::Piste, _) => dit!("Piste changée"),
        (GesteMontage::Transition, _) => dit!("Transition changée"),
        (GesteMontage::Mouvement, _) => dit!("Mouvement changé"),
        (GesteMontage::Couleurs, _) => dit!("Couleurs changées"),
    };
    let nombre = sujets.iter().filter(|s| **s == sujet).count();
    let se_compte = sujet != Sujet::Autre && matches!(geste, GesteMontage::Ajouter | GesteMontage::Retirer | GesteMontage::Deplacer | GesteMontage::Dupliquer);
    if se_compte && nombre > 1 { format!("{quoi} × {nombre}") } else { quoi.into() }
}
