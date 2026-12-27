//! `paroles/<vidéo>.json` abîmé, énorme, piégé, retouché ou d'une version plus récente : dit, jamais écrasé.
use super::*;
use crate::essais::historique::actions;
use regie_formats::bornes::PAROLES_OCTETS;
use regie_formats::CodeErreur;

const ILLISIBLES: &str = "Les paroles de cette vidéo sont illisibles. Récupère une copie de sauvegarde du dossier de Régie, puis recommence.";

/// Ni l'écoute ni la correction n'y touchent.
fn intouchees(scene: &Scene, code: CodeErreur) {
    let (avant, phrase) = (fs::read(scene.fichier()).unwrap(), Id::try_from("p".to_owned()).unwrap());
    assert_eq!(scene.ecouter().unwrap_err().code, code);
    assert_eq!(scene.recrire(&phrase, "a", "b").unwrap_err().code, code);
    assert!(!scene.faux("numero").exists());
    assert_eq!(fs::read(scene.fichier()).unwrap(), avant);
}

/// Déjà écoutée une fois, avec ce fichier à la place du sien.
fn avec_a_la_place(contenu: impl AsRef<[u8]>) -> Scene {
    let scene = Scene::prete().ecoutee();
    fs::write(scene.fichier(), contenu).unwrap();
    fs::remove_file(scene.faux("numero")).unwrap();
    scene
}

#[test]
fn illisible_elle_se_dit_et_ne_s_ecrase_pas() {
    let modele = Scene::prete().ecoutee();
    let mut d_une_autre = modele.gardees();
    d_une_autre.video = Id::try_from("autre".to_owned()).unwrap();
    let mut hors_bornes = modele.gardees();
    hors_bornes.phrases[0].fin_s = -3.0;
    for contenu in [b"{ coup\xc3".to_vec(), Vec::new(), b"[]".to_vec(), serde_json::to_vec(&d_une_autre).unwrap(), serde_json::to_vec(&hors_bornes).unwrap()] {
        let scene = avec_a_la_place(&contenu);
        assert_eq!(refuse(scene.banc.agir(json!({ "type": "paroles", "video": scene.id })), ILLISIBLES), CodeErreur::FichierIllisible);
        intouchees(&scene, CodeErreur::FichierIllisible);
        // L'écoute d'avant ne s'annule plus par-dessus.
        assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
    }
}

#[test]
fn enorme_elle_ne_se_lit_pas() {
    let scene = avec_a_la_place("");
    fs::File::options().write(true).open(scene.fichier()).unwrap().set_len(PAROLES_OCTETS + 1).unwrap();
    assert!(scene.banc.agir(json!({ "type": "paroles", "video": scene.id })).is_err());
    assert!(scene.ecouter().is_err() && fs::metadata(scene.fichier()).unwrap().len() == PAROLES_OCTETS + 1);
}

/// Une Régie plus récente y a mis ce que celle-ci ne connaît pas : ce qui se lit se montre, rien ne se change.
#[test]
fn d_une_version_plus_recente_elle_se_lit_sans_se_changer() {
    let scene = Scene::prete().ecoutee();
    let mut futures = serde_json::to_value(scene.gardees()).unwrap();
    futures["version"] = json!(2);
    futures["voix"] = json!(["une", "deux"]);
    let scene = avec_a_la_place("");
    futures["video"] = json!(scene.id);
    fs::write(scene.fichier(), serde_json::to_vec(&futures).unwrap()).unwrap();
    assert_eq!(scene.textes().len(), 2);
    intouchees(&scene, CodeErreur::FichierIllisible);
    assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
    // Même devenue illisible pour celle-ci.
    fs::write(scene.fichier(), br#"{"version":9,"phrases":"ailleurs"}"#).unwrap();
    assert_eq!(code(scene.banc.agir(json!({ "type": "paroles", "video": scene.id }))), CodeErreur::FichierIllisible);
    intouchees(&scene, CodeErreur::FichierIllisible);
}

#[test]
fn un_champ_absent_ou_inconnu_ne_gene_pas() {
    let scene = Scene::prete().ecoutee();
    let mut libres = serde_json::to_value(scene.gardees()).unwrap();
    libres.as_object_mut().unwrap().remove("langue");
    libres["phrases"][0].as_object_mut().unwrap().remove("corrigee");
    libres["inconnu"] = json!(1);
    // Retouché à la main : les phrases en désordre, des mots de travers.
    libres["phrases"].as_array_mut().unwrap().reverse();
    libres["phrases"][0]["mots"][1]["debut_s"] = json!(900.0);
    fs::write(scene.fichier(), serde_json::to_vec_pretty(&libres).unwrap()).unwrap();
    let ecoute = scene.ecoute();
    assert_eq!((scene.textes(), ecoute.langue), (vec!["Bonjour à tous.".into(), "On plante des radis.".into()], None));
    assert!(ecoute.phrases[1].mots.iter().flat_map(|m| [m.debut_s, m.fin_s]).is_sorted());
}

/// Une ligne vide ferme un sous-titre : la suite du mot se lirait comme un autre, avec son numéro et ses instants.
#[test]
fn un_retour_a_la_ligne_dans_un_mot_ne_fait_pas_un_sous_titre() {
    let scene = Scene::prete().ecoutee();
    let mut paroles = scene.gardees();
    paroles.phrases[0].mots[0].texte = "Bonjour\n\n9\r\n00:00:00,000\u{2028}-->".into();
    paroles.phrases[0].mots[1].texte = " \u{85}\n".into();
    fs::write(scene.fichier(), serde_json::to_vec(&paroles).unwrap()).unwrap();
    assert_eq!(scene.textes()[0], "Bonjour 9 00:00:00,000 --> tous.");
    let srt = crate::paroles::en_sous_titres(&scene.ecoute().phrases, regie_formats::FormatSousTitres::Srt, regie_formats::bornes::SOUS_TITRE_LIGNE_CARACTERES);
    assert_eq!(srt.matches("\n\n").count(), 2, "{srt}");
}

#[test]
fn un_lien_a_sa_place_ne_mene_nulle_part() {
    let scene = Scene::prete().ecoutee();
    let dehors = scene.banc.chemin("dehors.json");
    fs::rename(scene.fichier(), &dehors).unwrap();
    std::os::unix::fs::symlink(&dehors, scene.fichier()).unwrap();
    let avant = fs::read(&dehors).unwrap();
    assert_eq!(code(scene.banc.agir(json!({ "type": "paroles", "video": scene.id }))), CodeErreur::HorsLimites);
    assert!(scene.ecouter().is_err());
    assert_eq!(fs::read(&dehors).unwrap(), avant);
}

/// Une vidéo retirée puis reprise retrouve ses paroles.
#[test]
fn retirer_une_video_ne_perd_pas_ses_paroles() {
    let scene = Scene::prete().ecoutee();
    let avant = scene.ecoute();
    scene.banc.ok(json!({ "type": "retirer_videos", "videos": [scene.id] }));
    assert_eq!(code(scene.banc.agir(json!({ "type": "paroles", "video": scene.id }))), CodeErreur::Introuvable);
    crate::essais::historique::basculer(&scene.banc, "annuler");
    assert_eq!(scene.ecoute(), avant);
}

/// Une entrée d'historique écrite par quelqu'un d'autre ne pose pas les paroles d'une autre vidéo, ni des paroles hors bornes.
#[test]
fn une_entree_forgee_ne_pose_rien_de_faux() {
    for forger in [(|p| p["video"] = json!("autre")) as fn(&mut Value), |p| p["version"] = json!(9), |p| p["phrases"][0]["debut_s"] = json!(-1.0)] {
        let scene = Scene::prete().ecoutee();
        scene.reecouter();
        let dossier = scene.banc.chemin(&format!("Regie/Données de Régie/historique/{}", scene.id));
        let chemin = fs::read_dir(&dossier).unwrap().map(|e| e.unwrap().path()).find(|c| fs::read_to_string(c).unwrap().contains("Paroles réécoutées")).unwrap();
        let mut entree: Value = serde_json::from_slice(&fs::read(&chemin).unwrap()).unwrap();
        let avant = entree["defaire"].as_array_mut().unwrap().iter_mut().find_map(|d| d.get_mut("avant").filter(|a| a.is_object())).unwrap();
        forger(avant);
        fs::write(&chemin, serde_json::to_vec(&entree).unwrap()).unwrap();
        let gardees = scene.gardees();
        assert!(!actions(&scene.banc, Some(&scene.id))[0].annulable);
        assert_eq!(code(scene.banc.agir(json!({ "type": "annuler", "action": entree["id"] }))), CodeErreur::ChangeAilleurs);
        assert_eq!(scene.gardees(), gardees);
    }
}
