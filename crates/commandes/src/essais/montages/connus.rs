//! Les relectures connaissent les montages : leurs fichiers ne deviennent pas des vidéos, et se retrouvent rangés ailleurs.
use super::*;
use crate::montages::vide;
use crate::reperes::repere;
use regie_formats::{Role, UsageSource};

/// Un montage qui désigne ces fichiers de la source de la vidéo, rangée dans `racine`.
pub(super) fn monter(banc: &Banc, video: &Id, racine: &str, chemins: &[&str]) {
    let source = banc.sources().remove(0).id;
    let medias = chemins.iter().enumerate().map(|(rang, chemin)| {
        let origine = OrigineMedia::Fichier { source: source.clone(), chemin: (*chemin).into(), repere: repere(&banc.chemin(&format!("{racine}/{chemin}"))).unwrap() };
        MediaMontage { id: Id::try_from(format!("m{rang}")).unwrap(), origine, nom: "prise".into(), genre: Genre::Video, mesures: mesures(5.0) }
    });
    let montage = Montage { medias: medias.collect(), ..vide(video.clone()) };
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    inscrire(atelier, Entree::nouvelle("Montage d'essai", Some(video.clone()), Vec::new()), vec![Changement::Montage(video.clone(), Some(Box::new(montage)))]).unwrap();
}

fn chemins(banc: &Banc, video: &Id) -> Vec<(String, String)> {
    let montage = modifiables(&banc.chemin("Regie/Données de Régie"), video).unwrap().unwrap();
    montage.medias.into_iter().map(|m| {
        let OrigineMedia::Fichier { chemin, .. } = m.origine else { unreachable!() };
        (m.id.to_string(), chemin)
    }).collect()
}

fn a_regarder(banc: &Banc, titre: &str) -> String {
    banc.fiches()[titre].pieces[&Role::Regarder].chemin.clone()
}

/// Deux vidéos : « rosiers » et « semis », chacune avec sa prise.
pub(super) fn jardin() -> (Banc, Id, Id) {
    let banc = Banc::sans_source();
    banc.poser("jardin/rosiers/prise-1.mp4", "rosiers un", 1);
    banc.poser("jardin/semis/graines.mp4", "des graines", 1);
    banc.ajouter("jardin", "dossier");
    let fiches = banc.fiches();
    let (rosiers, semis) = (fiches["rosiers"].id.clone(), fiches["semis"].id.clone());
    (banc, rosiers, semis)
}

#[test]
fn la_video_montee_garde_sa_piece() {
    let (banc, rosiers, _) = jardin();
    monter(&banc, &rosiers, "jardin", &["rosiers/prise-1.mp4"]);
    banc.poser("jardin/rosiers/prise-2.mp4", "rosiers deux", 2);
    banc.relire();
    assert_eq!(a_regarder(&banc, "rosiers"), "rosiers/prise-1.mp4");
}

#[test]
fn le_fichier_d_un_montage_ne_devient_ni_une_piece_ni_une_video() {
    let (banc, rosiers, semis) = jardin();
    banc.poser("jardin/rosiers/prise-2.mp4", "rosiers deux", 2);
    banc.poser("jardin/haies/taille.mp4", "des haies", 3);
    banc.poser("jardin/haies/libre.mp4", "en plus", 2);
    banc.poser("jardin/bulbes/bulbe.mp4", "des bulbes", 2);
    monter(&banc, &semis, "jardin", &["rosiers/prise-2.mp4", "haies/taille.mp4", "bulbes/bulbe.mp4"]);
    banc.relire();
    assert_eq!(a_regarder(&banc, "rosiers"), "rosiers/prise-1.mp4");
    assert_eq!(a_regarder(&banc, "haies"), "haies/libre.mp4");
    assert_eq!(banc.fiches().keys().collect::<Vec<_>>(), ["haies", "rosiers", "semis"]);
    // Rendre le choix à Régie ne le lui fait pas prendre non plus.
    banc.ok(json!({ "type": "designer", "video": rosiers, "role": "regarder", "chemin": null }));
    assert_eq!(a_regarder(&banc, "rosiers"), "rosiers/prise-1.mp4");
}

#[test]
fn un_media_renomme_se_retrouve_sans_ligne_d_historique() {
    let (banc, rosiers, semis) = jardin();
    banc.poser("jardin/rosiers/prise-2.mp4", "rosiers deux", 2);
    // Deux montages qui désignent le même fichier.
    for video in [&rosiers, &semis] {
        monter(&banc, video, "jardin", &["rosiers/prise-2.mp4"]);
    }
    let avant = banc.historique();
    fs::rename(banc.chemin("jardin/rosiers/prise-2.mp4"), banc.chemin("jardin/rosiers/prise-9.mp4")).unwrap();
    banc.relire();
    for video in [&rosiers, &semis] {
        assert_eq!(chemins(&banc, video), [("m0".into(), "rosiers/prise-9.mp4".into())]);
    }
    assert_eq!((banc.historique(), banc.fiches().len()), (avant, 2));
}

#[test]
fn deux_copies_du_meme_contenu_et_rien_n_est_devine() {
    let (banc, rosiers, _) = jardin();
    banc.poser("jardin/rosiers/prise-2.mp4", "rosiers deux", 2);
    monter(&banc, &rosiers, "jardin", &["rosiers/prise-2.mp4"]);
    fs::rename(banc.chemin("jardin/rosiers/prise-2.mp4"), banc.chemin("jardin/rosiers/a.mp4")).unwrap();
    banc.poser("jardin/rosiers/b.mp4", "rosiers deux", 2);
    banc.relire();
    assert_eq!(chemins(&banc, &rosiers)[0].1, "rosiers/prise-2.mp4");
}

/// Le dossier `médias` n'est jamais relevé : seul le nom du dossier de la vidéo le retrouve.
#[test]
fn un_dossier_renomme_emmene_les_copies_de_son_montage() {
    let (banc, rosiers, _) = jardin();
    banc.poser("jardin/rosiers/médias/.regie-medias", "", 1);
    banc.poser("jardin/rosiers/médias/plan.mp4", "un plan", 1);
    monter(&banc, &rosiers, "jardin", &["rosiers/médias/plan.mp4"]);
    fs::rename(banc.chemin("jardin/rosiers"), banc.chemin("jardin/roses")).unwrap();
    banc.relire();
    assert_eq!(banc.fiches()["rosiers"].dossier, "roses");
    assert_eq!(chemins(&banc, &rosiers)[0].1, "roses/médias/plan.mp4");
}

#[test]
fn une_source_de_sons_retrouve_aussi_les_fichiers_d_un_montage() {
    let (banc, rosiers, _) = jardin();
    banc.poser("jardin/pluie.mp3", "la pluie", 1);
    monter(&banc, &rosiers, "jardin", &["pluie.mp3"]);
    {
        let mut etat = banc.regie.etat().unwrap();
        let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
        let mut fiche = atelier.fiche.clone();
        fiche.sources[0].usage = UsageSource::Sons;
        inscrire(atelier, Entree::nouvelle("Source d'essai", None, Vec::new()), vec![Changement::Atelier(Box::new(fiche))]).unwrap();
    }
    fs::rename(banc.chemin("jardin/pluie.mp3"), banc.chemin("jardin/averse.mp3")).unwrap();
    banc.relire();
    assert_eq!(chemins(&banc, &rosiers)[0].1, "averse.mp3");
}
