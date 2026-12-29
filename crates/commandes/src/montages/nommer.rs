//! Le nom d'un geste du montage dans l'historique.
use regie_formats::{ChangementMontage, GesteMontage};
use regie_langues::dit;

pub(super) fn nommer(geste: GesteMontage, changements: &[ChangementMontage]) -> String {
    use ChangementMontage::{CouperPlan, PlansMuets, PoserPiste, PoserPlan, PoserSon, RetirerPlan, RetirerSon};
    let combien = |voulus: fn(&ChangementMontage) -> bool| changements.iter().filter(|c| voulus(c)).count();
    let plans = combien(|c| matches!(c, PoserPlan { .. } | RetirerPlan { .. } | CouperPlan { .. }));
    let sons = combien(|c| matches!(c, PoserSon { .. } | RetirerSon { .. }));
    // Un plan emmène ses sons : c'est de lui qu'on parle.
    let dire = |plan: &'static str, son: &'static str| if plans > 0 { plan } else { son };
    let quoi = match geste {
        GesteMontage::Ajouter => dire(dit!("Plan ajouté"), dit!("Son ajouté")),
        GesteMontage::Retirer if plans + sons == 0 => dit!("Fichier retiré du montage"),
        GesteMontage::Retirer => dire(dit!("Plan retiré"), dit!("Son retiré")),
        GesteMontage::Deplacer => dire(dit!("Plan déplacé"), dit!("Son déplacé")),
        GesteMontage::Dupliquer => dire(dit!("Plan dupliqué"), dit!("Son dupliqué")),
        GesteMontage::Raccourcir => dire(dit!("Durée d'un plan changée"), dit!("Durée d'un son changée")),
        GesteMontage::Couper => dire(dit!("Plan coupé en deux"), dit!("Son coupé en deux")),
        GesteMontage::Remplacer => dire(dit!("Plan remplacé"), dit!("Son remplacé")),
        GesteMontage::Cadrer => dit!("Plan recadré"),
        GesteMontage::Volume => dire(dit!("Volume d'un plan changé"), dit!("Volume d'un son changé")),
        GesteMontage::Fondu => dit!("Fondus changés"),
        GesteMontage::Vitesse => dit!("Vitesse d'une musique changée"),
        GesteMontage::Hauteur => dit!("Hauteur d'une musique changée"),
        GesteMontage::BaisserSousLaVoix => dit!("« Baisser sous la voix » changé"),
        GesteMontage::Silence if changements.iter().any(|c| matches!(c, PoserPiste { coupee: true, .. } | PlansMuets { muets: true }) || matches!(c, PoserPlan { plan, .. } if plan.muet)) => dit!("Son coupé"),
        GesteMontage::Silence => dit!("Son rallumé"),
        GesteMontage::Detacher => dit!("Son détaché de son plan"),
        GesteMontage::Format => dit!("Format du montage changé"),
        GesteMontage::Piste => dit!("Piste changée"),
        // Jetable : disparaît avec les noms de ces gestes.
        GesteMontage::Texte | GesteMontage::SousTitres | GesteMontage::Transition | GesteMontage::Mouvement | GesteMontage::Couleurs => "Montage changé",
    };
    let nombre = if plans > 0 { plans } else { sons };
    let se_compte = matches!(geste, GesteMontage::Ajouter | GesteMontage::Retirer | GesteMontage::Deplacer | GesteMontage::Dupliquer);
    if se_compte && nombre > 1 { format!("{quoi} × {nombre}") } else { quoi.into() }
}
