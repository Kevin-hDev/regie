//! `ChangerMontage` : ce qui s'écrit, ce qui se refuse, ce qui s'annule.
use super::nommer::image;
use super::*;
use crate::essais::historique::{actions, basculer};
use crate::montages::{trace, MontageResume};
use regie_formats::{CodeErreur, EtatFichier, Evenement};

const SERT_ENCORE: &str = "Ce fichier sert encore dans le montage. Retire d'abord le plan, l'image ou le son.";
const PLUS_LA: &str = "Ce plan, ce texte, ce son ou ce fichier n'est plus dans le montage. Relis-le, puis recommence.";

/// Ce que la mémoire en garde dit la même chose que le fichier.
pub(super) fn resume_juste(scene: &Scene) {
    let montage = scene.montage();
    let mut etat = scene.banc.regie.etat().unwrap();
    let atelier = etat.atelier(&scene.banc.regie.lieux.donnees).unwrap();
    let Some(MontageResume::Lu { medias, trace: la_sienne, duree_s }) = atelier.montages.get(&scene.id) else { unreachable!("pas de résumé") };
    assert_eq!((medias, la_sienne, *duree_s), (&montage.medias, &trace(&montage).unwrap(), montage.duree_s()));
}

/// « Fini quand » du lot : créer, poser, annuler, rétablir, relire après un redémarrage.
#[test]
fn un_montage_se_cree_se_change_s_annule_et_se_relit_apres_un_redemarrage() {
    let mut scene = Scene::garnie();
    let vide = nu(scene.montage());
    assert!(scene.banc.vue("Les semis").montage && scene.banc.detail("Les semis").vue.montage);
    let recu = scene.banc.ecouter();
    scene.changer("ajouter", json!([poser_plan("a", 0.0, 4.0), poser_plan("b", 10.0, 6.0)])).unwrap();
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Videos { videos: Some(vec![scene.id.clone()]) }]);
    scene.changer("ajouter", json!([poser_piste("p", "musique"), poser_son("p", "m", "air", 0.0)])).unwrap();
    scene.changer("ajouter", json!([poser_piste("q", "bruitage"), poser_son("q", "n", "pas", 7.0)])).unwrap();
    let coupe = scene.changer("couper", json!([{ "quoi": "couper_plan", "id": "b", "a_s": 6.0, "neuf": "c" }])).unwrap();
    let fini = scene.montage();
    assert_eq!((plans(&fini), fini.duree_s(), coupe.revision, &coupe.modifie_le), (vec![("a", 4.0), ("b", 2.0), ("c", 4.0)], 10.0, fini.revision, &fini.modifie_le));
    let noms: Vec<_> = actions(&scene.banc, Some(&scene.id)).into_iter().map(|a| a.quoi).collect();
    assert_eq!(noms, ["Plan coupé en deux", "Son ajouté", "Son ajouté", "Plan ajouté × 2", "Fichier ajouté"]);
    resume_juste(&scene);
    for (geste, rang) in ["annuler"; 4].into_iter().chain(["retablir"; 4]).zip(1..) {
        basculer(&scene.banc, geste);
        resume_juste(&scene);
        // Revenu là où il était, c'est quand même un montage de plus : une page restée ouverte le relit.
        assert_eq!((scene.montage().revision, nu(scene.montage()) == vide), (fini.revision + rang, rang == 4));
    }
    let revenu = scene.montage();
    assert_eq!(nu(revenu.clone()), nu(fini));
    scene.banc.relancer();
    assert_eq!(scene.montage(), revenu);
    resume_juste(&scene);
}

#[test]
fn une_revision_depassee_se_refuse_sans_toucher_au_fichier() {
    let scene = Scene::montee();
    let lue = scene.montage().revision;
    scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "a" }])).unwrap();
    let demande = avec(scene.demande("retirer", json!([{ "quoi": "retirer_plan", "id": "b" }])), json!({ "revision": lue }));
    scene.refuse(demande, CodeErreur::ChangeAilleurs, "Ce montage a changé entre-temps. Relis-le, puis recommence.");
}

/// Tous, ou aucun : ce qui passait avant et après le changement refusé ne s'écrit pas non plus.
#[test]
fn un_changement_refuse_au_milieu_laisse_tout_intact() {
    let scene = Scene::montee();
    let muets = json!({ "quoi": "plans_muets", "muets": true });
    for (mauvais, code, phrase) in [
        (json!({ "quoi": "retirer_plan", "id": "absent" }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "retirer_son", "id": "absent" }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "retirer_media", "id": "absent" }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "retirer_dessus", "id": "absent" }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "poser_phrases", "media": "absent", "phrases": [] }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "retirer_phrase", "media": "film", "id": "absente" }), CodeErreur::Introuvable, PLUS_LA),
        (json!({ "quoi": "retirer_media", "id": "film" }), CodeErreur::DemandeInvalide, SERT_ENCORE),
        (poser_son("absente", "n", "air", 0.0), CodeErreur::Introuvable, PLUS_LA),
        (poser_son("p", "n", "inconnu", 0.0), CodeErreur::Introuvable, PLUS_LA),
        (poser_son("p", "a", "air", 0.0), CodeErreur::DemandeInvalide, "Deux éléments de ce montage portent le même identifiant."),
        (json!({ "quoi": "poser_plan", "plan": avec(plan("n", 0.0, 1.0), json!({ "media": "inconnu" })), "rang": null }), CodeErreur::Introuvable, PLUS_LA),
        (poser_plan("n", 59.0, 4.0), CodeErreur::DemandeInvalide, "Ce plan va plus loin que la fin de son fichier."),
        (json!({ "quoi": "couper_plan", "id": "a", "a_s": 0.01, "neuf": "n" }), CodeErreur::DemandeInvalide, "Un plan ne se coupe pas si près de son bord."),
    ] {
        scene.refuse(scene.demande("retirer", json!([muets, mauvais, { "quoi": "retirer_plan", "id": "b" }])), code, phrase);
    }
    let retirer = |id: &str| json!({ "quoi": "retirer_plan", "id": id });
    let par_dessus = json!([image("i", 0.5), retirer("a"), retirer("b"), { "quoi": "retirer_media", "id": "film" }]);
    scene.refuse(scene.demande("retirer", par_dessus), CodeErreur::DemandeInvalide, SERT_ENCORE);
    resume_juste(&scene);
}

#[test]
fn ce_qui_ne_change_rien_n_ecrit_rien() {
    let scene = Scene::montee();
    let (avant, octets, faites) = (scene.montage(), scene.octets(), actions(&scene.banc, None).len());
    let rendu = scene.changer("deplacer", json!([{ "quoi": "poser_plan", "plan": plan("a", 0.0, 4.0), "rang": 0 }])).unwrap();
    assert_eq!((rendu.action, rendu.revision, rendu.modifie_le), (None, avant.revision, avant.modifie_le));
    assert_eq!((scene.octets(), actions(&scene.banc, None).len()), (octets, faites));
}

/// L'action ne fait que désigner un son : sa durée et son titre viennent de la bibliothèque.
#[test]
fn un_son_de_la_bibliotheque_entre_avec_ses_mesures_et_repart_avec_son_dernier_morceau() {
    let scene = Scene::garnie();
    scene.changer("ajouter", json!([poser_piste("p", "bruitage"), poser_son("p", "m", "pas", 0.5)])).unwrap();
    let montage = scene.montage();
    let pas = montage.media(&Id::try_from("pas".to_owned()).unwrap()).unwrap();
    assert_eq!((&pas.origine, pas.nom.as_str(), pas.genre, pas.mesures.duree_s, montage.duree_s()), (&OrigineMedia::Bibliotheque {}, "Titre pas", Genre::Son, 1.0, 1.5));
    scene.changer("retirer", json!([{ "quoi": "retirer_son", "id": "m" }])).unwrap();
    let montage = scene.montage();
    assert_eq!((montage.pistes.len(), montage.medias.iter().map(|m| m.id.as_str()).collect::<Vec<_>>()), (0, vec!["film"]));

    changer_l_element(&scene.banc, "muet", |_| {}).unwrap();
    changer_l_element(&scene.banc, "photo", |e| e.rayon = Rayon::Image).unwrap();
    let poser = |son: &str| scene.demande("ajouter", json!([poser_piste("p", "voix"), poser_son("p", "m", son, 0.0)]));
    scene.refuse(poser("muet"), CodeErreur::DemandeInvalide, "Régie ne connaît pas la durée de ce son. Retire-le de la bibliothèque, ajoute-le de nouveau, puis recommence.");
    scene.refuse(poser("photo"), CodeErreur::DemandeInvalide, "Une image ne s'écoute pas. Choisis une musique, un bruitage ou une voix.");
}

#[test]
fn la_vue_dit_ce_que_devient_chaque_fichier() {
    let scene = Scene::montee();
    let etats = |scene: &Scene| scene.vu().medias.into_iter().map(|(id, m)| (id.to_string(), m.fichier)).collect::<Vec<_>>();
    assert_eq!(etats(&scene), [("air".into(), EtatFichier::Introuvable), ("film".into(), EtatFichier::Introuvable)]);
    scene.banc.poser("Regie/Mes vidéos/Les semis/3 Clips/semis.mp4", "film", 1);
    scene.banc.poser("Regie/Bibliothèque/Musiques/morceau.mp3", "son", 1);
    assert_eq!(etats(&scene), [("air".into(), EtatFichier::Present), ("film".into(), EtatFichier::Present)]);
    // Tant que rien n'est préparé, la page n'a rien à en montrer, et les deux médias attendent.
    let vu = scene.vu();
    assert!(!vu.lecture_seule && vu.a_preparer == 2 && vu.sons.is_empty() && vu.voix.is_empty());
    assert!(vu.medias.values().all(|m| m.legere.is_none() && m.original.is_none() && m.bande.is_none() && m.panne.is_none()));
}

/// Le montage naît et disparaît avec sa vidéo : aucun ne reste seul.
#[test]
fn annuler_une_creation_retire_la_fiche_et_son_montage() {
    let mut scene = Scene::nue();
    let neuf = nu(scene.montage());
    assert_eq!((neuf.plans.len(), neuf.format.images_par_s, neuf.format.proportions, neuf.format.fond), (0, 30, regie_formats::Proportions::Vertical, regie_formats::Fond::Noir));
    basculer(&scene.banc, "annuler");
    assert!(!scene.fichier().exists() && !scene.banc.fichier_fiche(&scene.id).exists() && scene.banc.videos().is_empty());
    basculer(&scene.banc, "retablir");
    assert_eq!((nu(scene.montage()), scene.banc.vue("Les semis").montage), (neuf, true));
    scene.banc.relancer();
    assert!(scene.banc.vue("Les semis").montage);
}

#[test]
fn sans_montage_on_le_dit_et_rien_ne_se_cree() {
    let banc = Banc::sans_source();
    let id = crate::essais::creer_video::creer(&banc, "Les semis");
    let scene = Scene { banc, id };
    assert_eq!((scene.lire(), scene.banc.vue("Les semis").montage, scene.fichier().exists()), (MontageLu::Aucun {}, false, false));
    let phrase = "Cette vidéo n'a pas de montage. Commence par « Monter ».";
    scene.refuse(json!({ "type": "changer_montage", "video": scene.id, "revision": 0, "geste": "piste", "aimant": true, "changements": [] }), CodeErreur::Introuvable, phrase);
    scene.refuse(json!({ "type": "reprendre_montage", "video": scene.id }), CodeErreur::Introuvable, phrase);
}

/// Comme ses paroles : reprise, elle retrouve son montage.
#[test]
fn retirer_une_video_ne_perd_pas_son_montage() {
    let scene = Scene::montee();
    let avant = scene.montage();
    scene.banc.ok(json!({ "type": "retirer_videos", "videos": [scene.id] }));
    for demande in [json!({ "type": "lire_montage", "video": scene.id }), json!({ "type": "monter", "video": scene.id }), json!({ "type": "reprendre_montage", "video": scene.id })] {
        assert_eq!(code(scene.banc.agir(demande)), CodeErreur::Introuvable);
    }
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.montage(), avant);
}
