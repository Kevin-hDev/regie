//! Les erreurs à ne plus refaire : écrites, retrouvées par la mesure ou par l'utilisateur, et comptées.
use super::super::historique::{basculer, dernier};
use super::*;
use regie_formats::bornes::LECONS_MAX;
use regie_formats::{CodeErreur, Evenement, Exigence, LeconVue};

impl Banc {
    fn lecons(&self) -> Vec<LeconVue> {
        let Reponse::Lecons(vues) = self.ok(json!({ "type": "lecons" })) else { unreachable!() };
        vues
    }

    fn revenue(&self, lecon: &Id) -> Vec<Id> {
        self.lecons().into_iter().find(|l| l.lecon.id == *lecon).unwrap().revenue_dans
    }

    fn ecrire(&self, lecon: Option<&Id>, consigne: Value) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "ecrire_lecon", "lecon": lecon, "consigne": consigne }))
    }
}

fn a_regarder(phrase: &str) -> Value {
    json!({ "phrase": phrase, "verification": { "type": "a_regarder" } })
}

#[test]
fn une_erreur_s_ecrit_se_corrige_se_retire_et_s_annule() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let recu = banc.ecouter();
    banc.ecrire(None, json!({ "phrase": "Le titre arrive trop tard", "exemple": { "video": id, "instant_s": 0.6 }, "verification": { "type": "a_regarder" } })).unwrap();
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Atelier, Evenement::Videos { videos: None }]);
    let vue = banc.lecons().remove(0);
    assert_eq!((vue.lecon.consigne.phrase.as_str(), vue.exemple.as_deref(), vue.revenue_dans.len()), ("Le titre arrive trop tard", Some("Vidéo 0"), 0));
    assert_eq!(dernier(&banc).quoi, "Erreur à ne plus refaire ajoutée");

    // La vidéo d'exemple est partie : la phrase se corrige quand même, et un exemple neuf doit exister.
    banc.ok(json!({ "type": "retirer_videos", "videos": [id] }));
    assert_eq!(banc.lecons()[0].exemple, None);
    let corrigee = json!({ "phrase": "Le titre arrive après une seconde", "exemple": { "video": id, "instant_s": 1.0 }, "verification": { "type": "a_regarder" } });
    banc.ecrire(Some(&vue.lecon.id), corrigee.clone()).unwrap();
    assert_eq!((banc.lecons()[0].lecon.consigne.phrase.as_str(), &banc.lecons()[0].lecon.creee_le), ("Le titre arrive après une seconde", &vue.lecon.creee_le));
    assert!(matches!(banc.ecrire(Some(&vue.lecon.id), corrigee.clone()), Ok(Reponse::EcrireLecon(f)) if f.action.is_none()));
    assert_eq!(code(banc.ecrire(None, corrigee)), CodeErreur::Introuvable);
    assert_eq!(code(banc.ecrire(None, json!({ "phrase": "X", "verification": { "type": "volume" }, "compte": "jamais" }))), CodeErreur::Introuvable);
    assert_eq!(code(banc.ecrire(Some(&id), a_regarder("X"))), CodeErreur::Introuvable);
    assert_eq!(code(banc.ecrire(None, a_regarder("  "))), CodeErreur::DemandeInvalide);

    banc.ok(json!({ "type": "retirer_lecon", "lecon": vue.lecon.id }));
    assert!(banc.lecons().is_empty());
    assert_eq!(code(banc.agir(json!({ "type": "retirer_lecon", "lecon": vue.lecon.id }))), CodeErreur::Introuvable);
    basculer(&banc, "annuler");
    assert_eq!((banc.lecons().len(), banc.lecons()[0].lecon.consigne.phrase.as_str()), (1, "Le titre arrive après une seconde"));
}

#[test]
fn au_dela_de_la_borne_une_erreur_de_plus_est_refusee() {
    let banc = Banc::pret();
    let pleine = (0..LECONS_MAX).map(|i| regie_formats::Lecon { id: Id::try_from(format!("l{i}")).unwrap(), consigne: serde_json::from_value(a_regarder("X")).unwrap(), creee_le: maintenant() });
    let mut fiche = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap();
    fiche.lecons = pleine.collect();
    inscrire(banc.regie.etat().unwrap().atelier(&banc.regie.lieux.donnees).unwrap(), Entree::nouvelle("Pleine", None, Vec::new()), vec![Changement::Atelier(Box::new(fiche))]).unwrap();
    assert_eq!(code(banc.ecrire(None, a_regarder("Une de trop"))), CodeErreur::Plein);
    banc.ecrire(Some(&Id::try_from("l3".to_owned()).unwrap()), a_regarder("Corrigée")).unwrap();
}

#[test]
fn celle_que_l_utilisateur_retrouve_se_compte_et_suit_son_annulation() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    let lecon = banc.lecon(json!({ "type": "a_regarder" }));
    let sujet = json!(Sujet::Lecon { lecon: lecon.clone() });
    assert_eq!(banc.regardee(&id).restent, 1);
    banc.juger(&id, &sujet, Some("present"), None).unwrap();
    assert_eq!((banc.revenue(&lecon), dernier(&banc).quoi.as_str()), (vec![id.clone()], "Contrôle, erreur à ne plus refaire : défaut noté"));
    // Un clic par erreur : annulé, il ne compte pas.
    basculer(&banc, "annuler");
    assert!(banc.revenue(&lecon).is_empty());
    basculer(&banc, "retablir");
    assert_eq!(banc.revenue(&lecon), std::slice::from_ref(&id));
    // Repris, ou jugé bon sur le même fichier : un clic de trop aussi.
    for verdict in [None, Some("bon")] {
        banc.juger(&id, &sujet, verdict, None).unwrap();
        assert!(banc.revenue(&lecon).is_empty(), "{verdict:?}");
        basculer(&banc, "annuler");
        assert_eq!(banc.revenue(&lecon), std::slice::from_ref(&id));
    }
    // Laissée exprès, l'erreur y est toujours.
    banc.juger(&id, &sujet, Some("ecarte"), None).unwrap();
    assert_eq!(banc.revenue(&lecon), std::slice::from_ref(&id));
    basculer(&banc, "annuler");
    // Corrigée dans une autre version : elle est bien revenue une fois.
    banc.remplacer([film("sain.mp4"), b"\0\0\0\x08free".to_vec()].concat(), 3);
    banc.regardee(&id);
    banc.juger(&id, &sujet, Some("bon"), None).unwrap();
    assert_eq!((banc.mesuree().restent, banc.revenue(&lecon)), (0, vec![id.clone()]));
    basculer(&banc, "annuler");
    assert_eq!((banc.mesuree().restent, banc.revenue(&lecon)), (1, vec![id]));
}

#[test]
fn une_phrase_reecrite_se_regarde_a_nouveau() {
    let (banc, id) = finie(programmes(), "sain.mp4");
    let lecon = banc.lecon(json!({ "type": "a_regarder" }));
    banc.regardee(&id);
    banc.juger(&id, &json!(Sujet::Lecon { lecon: lecon.clone() }), Some("bon"), None).unwrap();
    assert_eq!(banc.mesuree().restent, 0);
    banc.ecrire(Some(&lecon), a_regarder("Les sous-titres passent sous les boutons")).unwrap();
    assert_eq!(restent(&banc.mesuree()), [(Sujet::Lecon { lecon: lecon.clone() }, vec![Constat::ARegarder])]);
    // Le reste de la consigne ne change pas ce qu'il y a à regarder.
    basculer(&banc, "annuler");
    banc.ecrire(Some(&lecon), json!({ "phrase": "Une erreur", "exemple": { "video": id, "instant_s": 1.0 }, "verification": { "type": "a_regarder" } })).unwrap();
    assert_eq!(banc.mesuree().restent, 0);
}

#[test]
fn celle_que_la_mesure_retrouve_se_compte_sans_rien_a_annuler() {
    let banc = Banc::avec(programmes());
    for (nom, fichier) in [("lac", "faible.mp4"), ("bois", "sain.mp4")] {
        banc.poser(&format!("clips/{nom}/{nom}.mp4"), film(fichier), 1);
    }
    banc.ajouter("clips", "dossier");
    let id = banc.vue("lac").id;
    banc.comptes(&[compte("a", &[Reseau::Tiktok]), compte("b", &[Reseau::Tiktok])]);
    let volume = banc.lecon(json!({ "type": "volume" }));
    let duree = banc.lecon(json!({ "type": "duree" }));
    let ailleurs = |verification: Value, champ: Value| {
        let mut consigne = json!({ "phrase": "Une autre", "verification": verification });
        consigne.as_object_mut().unwrap().extend(champ.as_object().unwrap().clone());
        banc.ecrire(None, consigne).unwrap();
        crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap().lecons.pop().unwrap().id
    };
    let muettes = [
        ailleurs(json!({ "type": "volume" }), json!({ "au_repos": true })),
        ailleurs(json!({ "type": "volume" }), json!({ "compte": "b" })),
        ailleurs(json!({ "type": "volume" }), json!({ "exemple": { "video": id, "instant_s": 1.0 } })),
    ];
    banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "a", "sans": [] }));
    banc.classer(&id, "finition");
    let geste = dernier(&banc).quoi;
    let controle = banc.mesuree();
    attendre("le compte", || (banc.revenue(&volume) == [id.clone()]).then_some(()));
    assert!(banc.revenue(&duree).is_empty() && muettes.iter().all(|l| banc.revenue(l).is_empty()));
    // L'exemple compte comme un défaut, mais pas comme un retour.
    assert_eq!(point(&controle, &Sujet::Volume).lecons, [volume.clone(), muettes[2].clone()]);
    assert_eq!(banc.lecons()[0].lecon.id, volume);
    assert_eq!(banc.lecons().last().unwrap().lecon.id, muettes[0]);
    // Ni entrée d'historique, ni gêne pour annuler ce qui précède.
    assert_eq!(dernier(&banc).quoi, geste);
    basculer(&banc, "annuler");
    assert_eq!((banc.detail("lac").controle, banc.revenue(&volume)), (None, vec![id]));
    assert!(banc.vue("bois").manque.iter().all(|m| m.quoi != Exigence::Controle));
}

/// Le fichier n'est pas remesuré : ce que l'écran montre et ce que la liste compte disent pourtant la même chose.
#[test]
fn ce_qui_change_apres_la_mesure_se_compte_a_l_ouverture() {
    let (banc, id) = finie(programmes(), "faible.mp4");
    banc.comptes(&[compte("a", &[Reseau::Tiktok]), compte("b", &[Reseau::Tiktok])]);
    banc.ecrire(None, json!({ "phrase": "Trop faible", "verification": { "type": "volume" }, "compte": "b" })).unwrap();
    let pour_b = banc.lecons()[0].lecon.id.clone();
    banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "a", "sans": [] }));
    banc.mesuree();
    banc.au_calme();
    banc.ok(json!({ "type": "destiner", "videos": [id], "compte": "b", "sans": [] }));
    let ecrite_apres = banc.lecon(json!({ "type": "volume" }));
    assert!(banc.revenue(&pour_b).is_empty() && banc.revenue(&ecrite_apres).is_empty());
    let geste = dernier(&banc).quoi;
    let recu = banc.ecouter();
    let controle = banc.detail("lac").controle.unwrap();
    assert_eq!(point(&controle, &Sujet::Volume).lecons, [pour_b.clone(), ecrite_apres.clone()]);
    assert_eq!((banc.revenue(&pour_b), banc.revenue(&ecrite_apres)), (vec![id.clone()], vec![id.clone()]));
    assert_eq!(dernier(&banc).quoi, geste);
    // Annoncé une fois : le relire ne fait pas relire sans fin.
    let annonce = Evenement::Videos { videos: Some(vec![id]) };
    assert!(recu.try_iter().any(|e| e == annonce));
    banc.detail("lac");
    assert!(recu.try_iter().all(|e| e != annonce));
}
