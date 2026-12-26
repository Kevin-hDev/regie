//! « Prête » : quand, pour quel fichier, et ce que la liste en dit.
use super::super::plateau::media;
use super::super::poser::{a, ranger, DEPART, FINALE};
use super::*;
use regie_formats::{EtatFichier, Exigence, GenreTravail, Manquant, Role};

#[test]
fn une_video_saine_est_prete_partout_une_fois_regardee() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    let avant = banc.mesuree();
    // Les zones, elles, demandent un œil.
    assert_eq!(restent(&avant), [(Sujet::Zones, vec![Constat::ARegarder])]);
    assert!(avant.reseaux.iter().all(|r| r.restent == 1));
    let prete = banc.regardee(&id);
    assert_eq!((prete.restent, prete.analyse, prete.compte.as_ref().map(Id::as_str)), (0, EtatAnalyse::Faite, Some("a")));
    assert!(prete.reseaux.iter().all(|r| r.restent == 0) && prete.figes.is_empty());
    // Ni passages figés ni crédits : rien ne les demande ici.
    let sujets = [Sujet::Compte, Sujet::Fichier, Sujet::Format, Sujet::Duree, Sujet::Volume, Sujet::Couverture, Sujet::Legende, Sujet::Musique, Sujet::Zones, Sujet::Retours];
    assert_eq!(prete.points.iter().map(|p| p.sujet.clone()).collect::<Vec<_>>(), sujets);
}

#[test]
fn un_son_seul_attend_une_couverture_carree_et_n_a_pas_de_zones() {
    let (banc, id) = finie(programmes(), "son.m4a");
    assert_eq!(restent(&banc.mesuree()), [(Sujet::Couverture, vec![Constat::FormeCouverture { largeur: 108, hauteur: 192, voulue: regie_formats::Taille { largeur: 1080, hauteur: 1080 } }])]);
    fs::write(banc.chemin("clips/lac/couverture.jpg"), film("carree.jpg")).unwrap();
    assert_eq!(banc.regardee(&id).restent, 0);
    // Rien n'y est figé : il n'y a pas d'image.
    banc.lecon(json!({ "type": "fige", "des_s": 0.5 }));
    assert_eq!(banc.mesuree().restent, 0);
}

/// À trier, publiée ou abandonnée : pas de contrôle, et rien ne se mesure.
#[test]
fn seule_une_video_en_cours_se_mesure() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    for etape in ["a_trier", "publiee", "abandonnee"] {
        banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": etape } }));
        assert_eq!(banc.detail("lac").controle, None);
        assert_eq!(code(banc.agir(json!({ "type": "analyser", "video": id }))), regie_formats::CodeErreur::DemandeInvalide);
        assert_eq!(code(banc.juger(&id, &sujet("volume"), Some("ecarte"), None)), regie_formats::CodeErreur::DemandeInvalide);
    }
    assert!(banc.travaux().iter().all(|t| t.genre != GenreTravail::Analyser));
}

/// La version finale de la musique posée ici si elle est à jour ; sinon la vidéo de départ, dont le son va changer.
#[test]
fn le_fichier_controle_est_celui_qui_partira() {
    let banc = Banc::avec(programmes());
    banc.poser(DEPART, media("film.mp4"), 0);
    banc.ajouter("videos", "dossier");
    ranger(&banc, "calme");
    let id = banc.fiches()["film"].id.clone();
    banc.classer(&id, "finition");
    let volume = |banc: &Banc| {
        let controle = attendre("la mesure", || banc.detail("film").controle.filter(|c| c.analyse != EtatAnalyse::EnCours));
        (controle.analyse, point(&controle, &Sujet::Volume).constats)
    };
    let (_, seule) = volume(&banc);
    assert!(matches!(seule[..], [Constat::Niveau { .. }]), "{seule:?}");
    banc.regler(&id, "ajouter", a(-19.0)).unwrap();
    assert_eq!(volume(&banc), (EtatAnalyse::Faite, vec![Constat::PasMesure]));
    banc.poser_la_musique(&id);
    // La version finale n'a encore jamais été mesurée : la musique y change le volume.
    let (_, finale) = volume(&banc);
    assert!(finale != [Constat::PasMesure] && finale != seule, "{finale:?}");
    fs::remove_file(banc.chemin(FINALE)).unwrap();
    let perdue = banc.detail("film").controle.unwrap();
    assert!(restent(&perdue).iter().any(|(sujet, constats)| *sujet == Sujet::Musique && constats.contains(&Constat::MusiqueAPoser)));

    // Sans musique d'ici : la pièce « finale », puis ce qui se regarde.
    banc.decider(&id, "sans", &[]).unwrap();
    banc.poser("videos/film/export.mp4", film("sain.mp4"), 3);
    banc.ok(json!({ "type": "designer", "video": id, "role": Role::Finale, "chemin": "film/export.mp4" }));
    assert_eq!(volume(&banc), (EtatAnalyse::Faite, Vec::new()));
}

fn exigee(banc: &Banc) -> Option<Manquant> {
    banc.vue("lac").manque.into_iter().find(|m| m.quoi == Exigence::Controle)
}

#[test]
fn la_liste_ne_remplit_l_exigence_qu_avec_ce_qui_est_deja_mesure() {
    let (mut banc, id) = finie(programmes(), "sain.mp4");
    assert_eq!(exigee(&banc), None, "les listes toutes faites ne la demandent pas");
    let mut listes = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap().listes;
    listes[0].etapes.iter_mut().find(|e| e.id.as_str() == "prete").unwrap().exigences.push(Exigence::Controle);
    banc.ok(json!({ "type": "changer_listes", "listes": listes }));
    let manque = exigee(&banc).unwrap();
    assert!(!manque.maintenant && manque.etape.as_str() == "prete");
    (0..5).for_each(|_| assert!(exigee(&banc).is_some()));
    assert!(banc.travaux().iter().all(|t| t.genre != GenreTravail::Analyser), "lister ne mesure rien");
    assert_eq!(banc.regardee(&id).restent, 0);
    assert_eq!(exigee(&banc), None);
    // La mesure se retrouve après un redémarrage, même sans programmes.
    banc.relancer();
    assert_eq!(exigee(&banc), None);
    assert_eq!(banc.detail("lac").controle.unwrap().restent, 0);
    // Un nouveau défaut, et elle revient ; passée l'étape qui la demande, elle ne réclame plus rien.
    banc.retour(&id, "Plus lent").unwrap();
    assert!(exigee(&banc).is_some());
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "publiee" } }));
    assert_eq!(exigee(&banc), None);
}

#[test]
fn un_dossier_debranche_ou_une_idee_sans_video_ne_sont_jamais_prets() {
    let (mut banc, id) = finie(programmes(), "sain.mp4");
    banc.regardee(&id);
    fs::rename(banc.chemin("clips"), banc.chemin("ailleurs")).unwrap();
    let controle = banc.detail("lac").controle.unwrap();
    assert_eq!((controle.analyse, point(&controle, &Sujet::Fichier).constats), (EtatAnalyse::SansObjet, vec![Constat::FichierAbsent { etat: EtatFichier::SourceAbsente }]));
    assert!(controle.points.iter().all(|p| !p.sujet.depend_de_la_video()));
    fs::rename(banc.chemin("ailleurs"), banc.chemin("clips")).unwrap();
    assert_eq!(banc.mesuree().restent, 0);
    banc.ailleurs(&id, |f| drop(f.pieces.remove(&Role::Regarder)));
    banc.relancer();
    assert_eq!(point(&banc.mesuree(), &Sujet::Fichier).constats, [Constat::FichierAbsent { etat: EtatFichier::Aucun }]);
}
