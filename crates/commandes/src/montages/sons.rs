//! Le son des plans, en parties comme celles d'une piste : la lecture, la voix et l'export n'ont qu'une chose à savoir faire.
//! La même règle que la page : les deux lisent `vecteurs-sons.json`.
use regie_formats::{Genre, Montage, Partie, Plan, Volume};

/// Une partie monte et descend en 10 ms à ses bouts : deux moitiés d'un même son n'en font qu'une, sinon la coupe s'entend.
fn se_suivent(avant: &Plan, apres: &Plan, demi_image_s: f64) -> bool {
    avant.media == apres.media
        && avant.vitesse == apres.vitesse
        // À la vitesse 1, garder la hauteur ne change rien.
        && (avant.vitesse == 1.0 || avant.garder_hauteur == apres.garder_hauteur)
        && (avant.fin_s() - apres.debut_s).abs() <= demi_image_s
        && matches!((&avant.volume, &apres.volume), (Volume::Constant(a), Volume::Constant(b)) if a == b)
        && avant.fondu_fin_s == 0.0
        && apres.fondu_debut_s == 0.0
}

/// `morceau` est le média du montage, `debut_s` la place dans la vidéo.
pub(crate) fn sons_des_plans(montage: &Montage) -> Vec<Partie> {
    let mut sons: Vec<Partie> = Vec::new();
    let (mut image, mut precedent) = (0, None::<&Plan>);
    for plan in &montage.plans {
        let debut_s = montage.format.instant_de(image);
        image += montage.format.image_de(plan.duree_s);
        let sonne = !montage.plans_muets && !plan.muet && montage.media(&plan.media).is_some_and(|m| m.genre == Genre::Video && m.mesures.codec_son.is_some());
        let joint = sonne && precedent.is_some_and(|p| se_suivent(p, plan, 0.5 / f64::from(montage.format.images_par_s)));
        precedent = sonne.then_some(plan);
        match sons.last_mut() {
            Some(son) if joint => (son.duree_s, son.fondu_fin_s) = (son.duree_s.map(|d| d + plan.duree_s), plan.fondu_fin_s),
            _ if sonne => sons.push(Partie {
                id: plan.id.clone(),
                morceau: plan.media.clone(),
                debut_s,
                depart_s: plan.debut_s,
                duree_s: Some(plan.duree_s),
                vitesse: plan.vitesse,
                garder_hauteur: plan.garder_hauteur,
                volume: plan.volume.clone(),
                fondu_debut_s: plan.fondu_debut_s,
                fondu_fin_s: plan.fondu_fin_s,
                baisse_db: None,
            }),
            _ => {}
        }
    }
    sons
}
