//! Un montage abîmé se dit et ne s'écrase jamais ; celui d'une Régie plus récente se montre sans se changer.
use super::*;
use crate::essais::coupures::couper;
use crate::essais::historique::{actions, basculer};
use regie_formats::bornes::MONTAGE_OCTETS;
use regie_formats::{CodeErreur, Fait, VERSION_MONTAGE};

const ILLISIBLE: &str = "Ce montage ne se lit pas.";

fn reprendre(scene: &Scene) -> Result<Fait, Erreur> {
    match scene.banc.agir(json!({ "type": "reprendre_montage", "video": scene.id }))? {
        Reponse::ReprendreMontage(fait) => Ok(fait),
        autre => unreachable!("{autre:?}"),
    }
}

fn a_cote(scene: &Scene) -> Vec<Vec<u8>> {
    let mut chemins: Vec<_> = fs::read_dir(scene.banc.chemin("Regie/Données de Régie/montages")).unwrap().map(|e| e.unwrap().path()).filter(|c| c.extension().is_some_and(|e| e == "illisible")).collect();
    chemins.sort();
    chemins.iter().map(|c| fs::read(c).unwrap()).collect()
}

/// Rien ne le touche : ni un geste, ni « Monter », ni l'annulation de ce qui a été fait avant.
fn intouche(scene: &Scene, phrase: Option<&str>) {
    let avant = scene.banc.photo("Regie");
    // La sienne, quand elle se lit : une autre se refuserait pour elle-même.
    let revision = serde_json::from_slice::<Value>(&scene.octets()).ok().and_then(|m| m["revision"].as_u64()).unwrap_or(1);
    assert_eq!(scene.a_la_revision(revision, "piste", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap_err().code, CodeErreur::FichierIllisible);
    let refus = scene.banc.agir(json!({ "type": "annuler", "action": null })).unwrap_err();
    assert!(matches!(refus.code, CodeErreur::FichierIllisible | CodeErreur::ChangeAilleurs), "{refus:?}");
    if let Some(phrase) = phrase {
        scene.refuse(json!({ "type": "monter", "video": scene.id }), CodeErreur::FichierIllisible, phrase);
    }
    assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
    assert_eq!(scene.banc.photo("Regie"), avant);
}

#[test]
fn abime_il_se_dit_et_celui_de_la_sauvegarde_reprend_sa_place() {
    let mut scene = Scene::montee();
    let (sauve, bon) = (nu(scene.montage()), scene.octets());
    let nom = scene.banc.sauvegarder();
    scene.changer("retirer", json!([{ "quoi": "retirer_plan", "id": "b" }])).unwrap();
    let derniere = scene.montage().revision;
    let coupe = bon[..bon.len() / 2].to_vec();
    fs::write(scene.fichier(), &coupe).unwrap();
    assert_eq!(scene.lire(), MontageLu::Illisible { sauvegarde: Some(nom) });
    intouche(&scene, Some(ILLISIBLE));
    // Ni la liste ni l'ouverture de Régie n'en souffrent, et la vidéo a toujours un montage.
    scene.banc.relancer();
    assert!(scene.banc.vue("Les semis").montage);

    let recu = scene.banc.ecouter();
    assert_eq!(reprendre(&scene).unwrap(), Fait { action: None });
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [regie_formats::Evenement::Videos { videos: Some(vec![scene.id.clone()]) }]);
    assert_eq!((nu(scene.montage()), a_cote(&scene)), (sauve.clone(), vec![coupe.clone()]));
    // Une page qui avait lu celui d'avant doit relire celui-ci, même après d'autres gestes.
    assert!(scene.montage().revision > derniere);
    assert_eq!(scene.a_la_revision(derniere, "piste", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap_err().code, CodeErreur::ChangeAilleurs);
    // Il se change et s'annule comme les autres.
    scene.changer("silence", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap();
    basculer(&scene.banc, "annuler");
    assert_eq!(nu(scene.montage()), sauve);
    // Il se lit : rien à reprendre.
    let octets = scene.octets();
    assert_eq!((reprendre(&scene).unwrap(), scene.octets()), (Fait { action: None }, octets));

    // Abîmé une seconde fois : le premier fichier mis de côté reste aussi.
    fs::write(scene.fichier(), "autre chose").unwrap();
    reprendre(&scene).unwrap();
    assert_eq!((nu(scene.montage()), a_cote(&scene)), (sauve, vec![b"autre chose".to_vec(), coupe]));
}

/// Les dernières sauvegardes ont pu copier le fichier déjà abîmé, ou celui d'une Régie plus récente : on remonte jusqu'à une bonne.
#[test]
fn une_sauvegarde_inutilisable_laisse_sa_place_a_la_precedente() {
    let scene = Scene::montee();
    let bon = nu(scene.montage());
    let premiere = scene.banc.sauvegarder();
    let futur = String::from_utf8(scene.octets()).unwrap().replacen(&format!("\"version\":{VERSION_MONTAGE}"), &format!("\"version\":{}", VERSION_MONTAGE + 1), 1);
    for contenu in [futur.as_str(), "{"] {
        fs::write(scene.fichier(), contenu).unwrap();
        let faite = scene.banc.dossier_des_sauvegardes().join(scene.banc.sauvegarder());
        assert_eq!(fs::read_to_string(faite.join(format!("montages/{}.json", scene.id))).unwrap(), contenu);
    }
    assert_eq!(scene.lire(), MontageLu::Illisible { sauvegarde: Some(premiere) });
    reprendre(&scene).unwrap();
    assert_eq!(nu(scene.montage()), bon);
}

/// Écrit par une Régie plus récente, le dossier entier ne se change plus d'ici.
#[test]
fn dans_un_dossier_plus_recent_rien_ne_se_reprend() {
    let mut scene = Scene::montee();
    scene.banc.sauvegarder();
    fs::write(scene.fichier(), "{").unwrap();
    let principal = scene.banc.chemin("Regie/Données de Régie/atelier.json");
    let mut atelier: Value = serde_json::from_slice(&fs::read(&principal).unwrap()).unwrap();
    atelier["version"] = json!(9);
    fs::write(&principal, serde_json::to_vec(&atelier).unwrap()).unwrap();
    scene.banc.relancer();
    let refus = scene.banc.agir(json!({ "type": "reprendre_montage", "video": scene.id })).unwrap_err();
    assert_eq!((refus.code, scene.octets(), a_cote(&scene).len()), (CodeErreur::FichierIllisible, b"{".to_vec(), 0));
}

/// Sans sauvegarde, rester bloqué ne sauverait rien : il repart de la vidéo, comme « Monter ».
#[test]
fn sans_sauvegarde_il_repart_de_la_video() {
    let (banc, id) = super::monter::film("film.mp4");
    let scene = Scene { banc, id };
    scene.banc.ok(json!({ "type": "monter", "video": scene.id }));
    scene.changer("silence", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap();
    fs::write(scene.fichier(), "{").unwrap();
    assert_eq!(scene.lire(), MontageLu::Illisible { sauvegarde: None });
    reprendre(&scene).unwrap();
    assert_eq!((scene.montage().plans.len(), scene.montage().plans_muets), (1, false));
    assert_eq!(a_cote(&scene), [b"{".to_vec()]);
    scene.changer("silence", json!([{ "quoi": "plans_muets", "muets": true }])).unwrap();
    // La vidéo partie, « Monter » refuse ; le montage abîmé ne barre plus la route pour autant.
    fs::write(scene.fichier(), "[").unwrap();
    fs::remove_file(scene.banc.chemin("videos/film/film.mp4")).unwrap();
    assert!(reprendre(&scene).is_err());
    assert_eq!((scene.lire(), a_cote(&scene).len()), (MontageLu::Aucun {}, 2));
}

/// Trop gros pour se lire, il ne se recopie pas en mémoire non plus.
#[test]
fn trop_gros_il_se_met_de_cote_aussi() {
    for sauve in [true, false] {
        let scene = Scene::montee();
        if sauve {
            scene.banc.sauvegarder();
        }
        fs::File::options().write(true).open(scene.fichier()).unwrap().set_len(MONTAGE_OCTETS + 1).unwrap();
        reprendre(&scene).unwrap();
        assert_eq!((scene.montage().plans.len(), a_cote(&scene)[0].len() as u64), (if sauve { 2 } else { 0 }, MONTAGE_OCTETS + 1));
    }
}

#[test]
fn hors_bornes_d_une_autre_video_ou_enorme_il_est_illisible_aussi() {
    let modele = Scene::montee();
    let retouche = |changer: fn(&mut Value)| {
        let mut montage: Value = serde_json::from_slice(&modele.octets()).unwrap();
        changer(&mut montage);
        serde_json::to_vec(&montage).unwrap()
    };
    let mauvais = [Vec::new(), b"[]".to_vec(), retouche(|m| m["video"] = json!("autre")), retouche(|m| m["plans"][0]["duree_s"] = json!(-1.0)), retouche(|m| m["plans"][0]["media"] = json!("absent"))];
    for contenu in mauvais {
        fs::write(modele.fichier(), &contenu).unwrap();
        assert_eq!(modele.lire(), MontageLu::Illisible { sauvegarde: None });
        intouche(&modele, Some(ILLISIBLE));
    }
    fs::File::options().write(true).open(modele.fichier()).unwrap().set_len(MONTAGE_OCTETS + 1).unwrap();
    assert_eq!(modele.lire(), MontageLu::Illisible { sauvegarde: None });
    intouche(&modele, Some(ILLISIBLE));
}

#[test]
fn d_une_version_plus_recente_il_se_montre_sans_se_changer() {
    let scene = Scene::montee();
    let mut futur: Value = serde_json::from_slice(&scene.octets()).unwrap();
    (futur["version"], futur["textes"]) = (json!(VERSION_MONTAGE + 1), json!(["Semer"]));
    fs::write(scene.fichier(), serde_json::to_vec(&futur).unwrap()).unwrap();
    let vu = scene.vu();
    assert_eq!((vu.lecture_seule, vu.montage.plans.len()), (true, 2));
    intouche(&scene, None);
    // Il se lit : le remplacer par une sauvegarde le perdrait.
    let octets = scene.octets();
    assert_eq!((reprendre(&scene).unwrap(), scene.octets()), (Fait { action: None }, octets));

    fs::write(scene.fichier(), br#"{"version":9,"plans":"ailleurs"}"#).unwrap();
    assert_eq!(scene.lire(), MontageLu::TropRecent {});
    intouche(&scene, None);
    assert_eq!(code(scene.banc.agir(json!({ "type": "reprendre_montage", "video": scene.id }))), CodeErreur::FichierIllisible);
    assert!(a_cote(&scene).is_empty());
}

#[cfg(unix)]
#[test]
fn un_lien_a_sa_place_ne_mene_nulle_part() {
    let scene = Scene::montee();
    let dehors = scene.banc.chemin("dehors.json");
    fs::rename(scene.fichier(), &dehors).unwrap();
    std::os::unix::fs::symlink(&dehors, scene.fichier()).unwrap();
    let avant = fs::read(&dehors).unwrap();
    for demande in [json!({ "type": "lire_montage", "video": scene.id }), json!({ "type": "reprendre_montage", "video": scene.id }), json!({ "type": "monter", "video": scene.id })] {
        assert_eq!(code(scene.banc.agir(demande)), CodeErreur::HorsLimites);
    }
    assert_eq!(fs::read(&dehors).unwrap(), avant);
}

/// Coupée n'importe où, la reprise laisse le fichier abîmé quelque part, et peut se refaire.
#[test]
fn une_reprise_coupee_ne_perd_rien() {
    let preparer = || {
        let scene = Scene::montee();
        scene.banc.sauvegarder();
        fs::write(scene.fichier(), "[]").unwrap();
        (scene.banc, json!({ "type": "reprendre_montage", "video": scene.id }))
    };
    let lu = |banc: &Banc| matches!(lire(banc, &banc.videos()[0].id), MontageLu::Ouvert { .. });
    let pas = couper(preparer, lu, |banc, repris| {
        let scene_id = banc.videos()[0].id.clone();
        let garde = fs::read(fichier(banc, &scene_id).with_extension("illisible"));
        assert!(!repris || garde.unwrap() == b"[]");
    });
    assert!(pas >= 3, "trop peu de pas coupés : {pas}");
}
