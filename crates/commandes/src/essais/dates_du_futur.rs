//! Une action datée du futur, venue d'une horloge déréglée ou d'un autre programme : rien ne la prolonge, et elle ne prend la place de personne.
use super::historique::{actions, basculer};
use super::*;
use crate::reperes::empreinte;

const FUTUR: &str = "ffffffffffffffff-00000000";
const TEXTE: &str = "videos/v0/s.txt";

fn historique(banc: &Banc, id: &Id) -> PathBuf {
    banc.chemin(&format!("Regie/Données de Régie/historique/{id}"))
}

fn versions(banc: &Banc) -> usize {
    let toutes = walkdir::WalkDir::new(banc.chemin("Regie/Données de Régie/textes")).into_iter().flatten();
    toutes.filter(|e| e.path().extension().is_some_and(|e| e == "txt")).count()
}

/// La seule action de cette vidéo change de nom : elle est désormais datée de très loin dans le futur.
fn dater_du_futur(banc: &Banc, id: &Id) {
    let seule = fs::read_dir(historique(banc, id)).unwrap().next().unwrap().unwrap().path();
    let mut entree: Value = serde_json::from_slice(&fs::read(&seule).unwrap()).unwrap();
    entree["id"] = json!(FUTUR);
    fs::write(seule.with_file_name(format!("{FUTUR}.json")), entree.to_string()).unwrap();
    fs::remove_file(seule).unwrap();
}

fn ecrire(banc: &Banc, id: &Id, contenu: &str) {
    let lue = empreinte(&fs::read(banc.chemin(TEXTE)).unwrap());
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": contenu, "empreinte": lue }));
}

#[test]
fn une_legende_ne_prolonge_pas_une_action_du_futur() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let legende = |texte: &str| banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": texte }));
    legende("a");
    dater_du_futur(&banc, &id);
    legende("ab");
    assert_eq!(actions(&banc, Some(&id)).len(), 2);
    // La suivante prolonge la vraie, pas celle du futur.
    legende("abc");
    assert_eq!(actions(&banc, Some(&id)).len(), 2);
}

#[test]
fn un_texte_ne_prolonge_pas_une_action_du_futur_et_garde_sa_version() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin(TEXTE), "avant").unwrap();
    ecrire(&banc, &id, "un");
    dater_du_futur(&banc, &id);
    ecrire(&banc, &id, "deux");
    assert_eq!((actions(&banc, Some(&id)).len(), versions(&banc)), (2, 2));
    ecrire(&banc, &id, "trois");
    assert_eq!((actions(&banc, Some(&id)).len(), versions(&banc)), (2, 2));
}

/// Sans la version qu'elle rendrait, une action ne s'annule plus : la prolonger perdrait aussi le texte d'à présent.
#[test]
fn un_texte_ne_prolonge_pas_une_action_dont_la_version_manque() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin(TEXTE), "avant").unwrap();
    ecrire(&banc, &id, "un");
    fs::remove_dir_all(banc.chemin("Regie/Données de Régie/textes")).unwrap();
    ecrire(&banc, &id, "deux");
    basculer(&banc, "annuler");
    assert_eq!(fs::read_to_string(banc.chemin(TEXTE)).unwrap(), "un");
}

#[test]
fn les_actions_du_futur_partent_avant_les_vraies() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let commun = banc.chemin("Regie/Données de Régie/historique");
    fs::create_dir_all(historique(&banc, &id)).unwrap();
    for lieu in [commun.clone(), historique(&banc, &id)] {
        (0..120).for_each(|i| fs::write(lieu.join(format!("ffffffffffffffff-{i:08x}.json")), "d'ailleurs").unwrap());
        (0..120).for_each(|i| fs::write(lieu.join(format!("zzz-{i}.json")), "d'ailleurs").unwrap());
    }
    // Douze vidéos sans fiche, datées du futur elles aussi, prendraient toutes les places.
    for i in 0..12 {
        let lieu = commun.join(format!("zz{i:02}"));
        fs::create_dir_all(&lieu).unwrap();
        fs::write(lieu.join(format!("{FUTUR}.json")), "d'ailleurs").unwrap();
    }
    banc.retour(&id, "un").unwrap();
    banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "idee", "phrase": "Le lac", "notes": "", "etiquettes": [], "lien": "" } }));
    let montrees = actions(&banc, None);
    for quoi in ["Retour ajouté", "Idée ajoutée"] {
        assert!(montrees.iter().any(|a| a.quoi == quoi && a.annulable), "{quoi} : {:?}", montrees.iter().map(|a| &a.quoi).collect::<Vec<_>>());
    }
    assert!(fs::read_dir(&commun).unwrap().flatten().filter(|e| e.path().is_file()).count() <= 101);
}
