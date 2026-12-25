//! Ce que l'utilisateur décide d'un point tient tant que ce qui a été trouvé ne change pas, et s'annule.
use super::super::historique::{basculer, dernier};
use super::*;
use regie_formats::{CodeErreur, Decision, Evenement, PassageVu, Verdict};

fn decision(banc: &Banc, sujet: &Sujet) -> Option<Decision> {
    point(&banc.mesuree(), sujet).decision
}

fn sans_effet(reponse: Reponse) -> bool {
    matches!(reponse, Reponse::Juger(f) | Reponse::Vouloir(f) if f.action.is_none())
}

#[test]
fn ecarter_un_defaut_garde_la_raison_et_s_annule() {
    let (mut banc, id) = finie(programmes(), "faible.mp4");
    banc.regardee(&id);
    let recu = banc.ecouter();
    banc.juger(&id, &sujet("volume"), Some("ecarte"), Some("Une vidéo murmurée, exprès")).unwrap();
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Videos { videos: Some(vec![id.clone()]) }]);
    let ecarte = banc.mesuree();
    let volume = point(&ecarte, &Sujet::Volume);
    assert_eq!((ecarte.restent, volume.etat), (0, EtatPoint::Ecarte));
    // Ce qui a été trouvé reste à lire.
    assert!(matches!(volume.constats[..], [Constat::Niveau { .. }]));
    let notee = volume.decision.unwrap();
    assert_eq!((notee.verdict, notee.raison.as_deref()), (Verdict::Ecarte, Some("Une vidéo murmurée, exprès")));
    let passee = dernier(&banc);
    assert_eq!((passee.quoi.as_str(), passee.video.as_ref()), ("Contrôle, volume : écarté", Some(&id)));

    // La même décision ne s'écrit pas deux fois ; une autre raison, si.
    assert!(sans_effet(banc.juger(&id, &sujet("volume"), Some("ecarte"), Some("Une vidéo murmurée, exprès")).unwrap()));
    basculer(&banc, "annuler");
    assert_eq!(point(&banc.mesuree(), &Sujet::Volume).etat, EtatPoint::ARegler);
    basculer(&banc, "retablir");
    assert_eq!(restent(&banc.mesuree()), []);
    banc.juger(&id, &sujet("volume"), Some("ecarte"), None).unwrap();
    assert_eq!(decision(&banc, &Sujet::Volume).unwrap().raison, None);
    // Redite des mois plus tard, elle garde sa date.
    let ancienne = "2026-01-01T00:00:00Z";
    banc.ailleurs(&id, |f| f.controle.decisions.iter_mut().for_each(|d| d.le = ancienne.into()));
    banc.relancer();
    assert!(sans_effet(banc.juger(&id, &sujet("volume"), Some("ecarte"), None).unwrap()));
    assert_eq!(decision(&banc, &Sujet::Volume).unwrap().le, ancienne);
    assert_eq!(banc.fiche(&id).controle.decisions.iter().filter(|d| d.sujet == Sujet::Volume).count(), 1);
    banc.juger(&id, &sujet("volume"), None, None).unwrap();
    assert_eq!((decision(&banc, &Sujet::Volume), dernier(&banc).quoi.as_str()), (None, "Contrôle, volume : à revoir"));
    assert!(sans_effet(banc.juger(&id, &sujet("volume"), None, None).unwrap()));
}

#[test]
fn autre_chose_de_trouve_une_autre_video_ou_d_autres_reseaux_rouvrent_le_point() {
    let (banc, id) = finie(programmes(), "faible.mp4");
    banc.regardee(&id);
    fs::remove_file(banc.chemin("clips/lac/couverture.jpg")).unwrap();
    for nom in ["volume", "couverture"] {
        banc.juger(&id, &sujet(nom), Some("ecarte"), None).unwrap();
    }
    assert_eq!(restent(&banc.mesuree()), []);
    // Le volume d'un autre fichier, même identique, se rejuge ; la couverture absente, non.
    banc.remplacer([film("faible.mp4"), b"\0\0\0\x08free".to_vec()].concat(), 3);
    let nouvelle = banc.mesuree();
    let sujets: Vec<Sujet> = restent(&nouvelle).into_iter().map(|(sujet, _)| sujet).collect();
    assert_eq!(sujets, [Sujet::Volume, Sujet::Zones]);
    assert_eq!((point(&nouvelle, &Sujet::Volume).decision, point(&nouvelle, &Sujet::Couverture).etat), (None, EtatPoint::Ecarte));
    assert_eq!(banc.fiche(&id).controle.decisions.len(), 3, "elles restent dans la fiche");
    // Une couverture est arrivée, mais à une autre forme : ce n'est plus le même défaut.
    fs::write(banc.chemin("clips/lac/couverture.jpg"), film("carree.jpg")).unwrap();
    assert_eq!(point(&banc.mesuree(), &Sujet::Couverture).etat, EtatPoint::ARegler);

    banc.remplacer(film("sain.mp4"), 4);
    fs::write(banc.chemin("clips/lac/couverture.jpg"), film("couverture.jpg")).unwrap();
    assert_eq!(restent(&banc.regardee(&id)), []);
    // Les boutons d'Instagram ne sont pas ceux de TikTok.
    let destiner = |sans: &[&str]| banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "a", "sans": sans }));
    destiner(&["instagram"]);
    assert_eq!(point(&banc.mesuree(), &Sujet::Zones).etat, EtatPoint::PasVerifie);
    destiner(&[]);
    assert_eq!(banc.mesuree().restent, 0, "la première décision vaut de nouveau");
}

/// L'écran peut montrer la version d'avant : ce qui y a été regardé ne dit rien de la nouvelle.
#[test]
fn une_reponse_donnee_sur_la_version_d_avant_est_refusee() {
    let (banc, id) = finie(programmes(), "faible.mp4");
    let vus = [("zones", "bon", Sujet::Zones), ("volume", "ecarte", Sujet::Volume)].map(|(nom, verdict, sujet)| (nom, verdict, point(&banc.mesuree(), &sujet).pour));
    assert!(vus.iter().all(|(_, _, pour)| pour.is_some()));
    banc.remplacer([film("faible.mp4"), b"\0\0\0\x08free".to_vec()].concat(), 3);
    // Pas encore mesurée, la nouvelle n'a même pas ce point.
    assert_eq!(code(banc.juger_pour(&id, &sujet("zones"), Some("bon"), vus[0].2.clone(), None)), CodeErreur::ChangeAilleurs);
    banc.mesuree();
    for (nom, verdict, avant) in vus {
        for pour in [avant, None] {
            assert_eq!(code(banc.juger_pour(&id, &sujet(nom), Some(verdict), pour, None)), CodeErreur::ChangeAilleurs, "{nom}");
        }
    }
    assert_eq!(banc.mesuree().restent, 2);
    banc.juger(&id, &sujet("volume"), Some("ecarte"), None).unwrap();
    assert_eq!(banc.regardee(&id).restent, 0);
}

#[test]
fn un_autre_retour_ouvert_rouvre_le_point() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    banc.regardee(&id);
    banc.retour(&id, "Le logo est flou").unwrap();
    banc.juger(&id, &sujet("retours"), Some("ecarte"), None).unwrap();
    assert_eq!(banc.mesuree().restent, 0);
    let premier = banc.fiche(&id).retours[0].id.clone();
    let changer = |texte: Option<&str>, etat: &str| banc.ok(json!({ "type": "modifier_retour", "video": id, "retour": premier, "texte": texte, "etat": etat, "reponse": null }));
    let rouvert = [(Sujet::Retours, vec![Constat::RetoursOuverts { nombre: 1 }])];
    changer(Some("Le logo est flou, et de travers"), "ouvert");
    assert_eq!(restent(&banc.mesuree()), rouvert);
    basculer(&banc, "annuler");
    assert_eq!(banc.mesuree().restent, 0);
    changer(None, "fait");
    banc.retour(&id, "Une faute dans le titre").unwrap();
    assert_eq!(restent(&banc.mesuree()), rouvert);
}

#[test]
fn une_video_publiee_garde_ses_decisions() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    banc.regardee(&id);
    let avant = banc.fiche(&id).controle.decisions;
    assert!(!avant.is_empty());
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "publiee" } }));
    for verdict in [None, Some("bon")] {
        assert_eq!(banc.juger_pour(&id, &sujet("zones"), verdict, None, None).unwrap_err().code, CodeErreur::DemandeInvalide, "{verdict:?}");
    }
    assert_eq!(banc.fiche(&id).controle.decisions, avant);
}

#[test]
fn ce_qui_n_a_pas_de_sens_ne_se_decide_pas() {
    let (mut banc, id) = finie(programmes(), "sain.mp4");
    banc.comptes(&[]);
    banc.mesuree();
    for (nom, verdict) in [("compte", "ecarte"), ("fichier", "ecarte"), ("volume", "bon"), ("retours", "present")] {
        assert_eq!(code(banc.juger(&id, &sujet(nom), Some(verdict), None)), CodeErreur::DemandeInvalide, "{nom}");
    }
    // Un point qui n'est pas listé ; un point déjà bon.
    assert_eq!(code(banc.juger(&id, &sujet("format"), Some("ecarte"), None)), CodeErreur::ChangeAilleurs);
    assert!(sans_effet(banc.juger(&id, &sujet("couverture"), Some("ecarte"), None).unwrap()));
    // Écrite à la main dans la fiche, elle ne dit pas non plus la vidéo prête : un retour ouvert s'écarte, il ne se dit pas « bon ».
    banc.comptes(&[compte("a", &[Reseau::Tiktok])]);
    banc.regardee(&id);
    banc.retour(&id, "Plus lent").unwrap();
    banc.juger(&id, &sujet("retours"), Some("ecarte"), None).unwrap();
    assert_eq!(banc.mesuree().restent, 0);
    banc.ailleurs(&id, |f| f.controle.decisions.iter_mut().filter(|d| d.sujet == Sujet::Retours).for_each(|d| d.verdict = Verdict::Bon));
    banc.relancer();
    assert_eq!(restent(&banc.mesuree()), [(Sujet::Retours, vec![Constat::RetoursOuverts { nombre: 1 }])]);
}

fn vouloir(banc: &Banc, id: &Id, (debut_s, fin_s): (f64, f64), voulu: bool) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "vouloir", "video": id, "passage": { "debut_s": debut_s, "fin_s": fin_s }, "voulu": voulu }))
}

#[test]
fn un_passage_fige_expres_ne_compte_plus() {
    let (banc, id) = finie(programmes(), "fige.mp4");
    // Signalé d'après le seuil du compte, sans compter : aucune erreur ne le demande.
    let vu = |voulu| vec![PassageVu { debut_s: 2.0, fin_s: 4.0, voulu }];
    banc.comptes(&[Compte { fige_s: Some(0.5), ..compte("a", &[Reseau::Tiktok, Reseau::Instagram]) }]);
    let controle = banc.regardee(&id);
    assert_eq!((controle.restent, controle.figes), (0, vu(false)));
    let lecon = banc.lecon(json!({ "type": "fige", "des_s": 1.5 }));
    let releve = banc.mesuree();
    assert_eq!((releve.restent, point(&releve, &Sujet::Figes).lecons), (1, vec![lecon]));

    assert_eq!(code(vouloir(&banc, &id, (0.5, 1.5), true)), CodeErreur::Introuvable);
    assert_eq!(code(vouloir(&banc, &id, (2.25, 4.0), true)), CodeErreur::Introuvable);
    vouloir(&banc, &id, (2.2, 3.8), true).unwrap();
    assert_eq!(dernier(&banc).quoi, "Passage figé gardé exprès");
    let voulue = banc.mesuree();
    assert_eq!((voulue.restent, voulue.figes), (0, vu(true)));
    assert!(sans_effet(vouloir(&banc, &id, (2.0, 4.0), true).unwrap()));
    basculer(&banc, "annuler");
    assert_eq!(banc.mesuree().restent, 1);
    basculer(&banc, "retablir");
    vouloir(&banc, &id, (2.1, 4.1), false).unwrap();
    assert_eq!((banc.mesuree().restent, banc.fiche(&id).controle.voulus.len()), (1, 0));
    assert_eq!(code(vouloir(&banc, &id, (7.0, 9.0), false)), CodeErreur::Introuvable);
    // Un compte peut ne rien marquer : l'erreur à ne plus refaire, elle, compte toujours.
    banc.comptes(&[Compte { fige_s: None, ..compte("a", &[Reseau::Tiktok]) }]);
    let muette = banc.mesuree();
    assert!(muette.figes.is_empty() && !point(&muette, &Sujet::Figes).constats.is_empty());
}
