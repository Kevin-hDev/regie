//! Ce qu'une IA fait ne prend jamais la place de ce que l'utilisateur peut encore annuler.
use super::historique::{actions, basculer};
use super::*;
use crate::auteur::{au_nom_de_l_ia, Lot};
use crate::horloge::id_date;
use regie_formats::bornes::{ACTIONS_ANNULABLES, ACTIONS_PAR_DOSSIER, IA_VERSIONS_PAR_TEXTE, VERSIONS_PAR_TEXTE};
use regie_formats::{ActionPassee, TexteEcrit, TexteLu};

const HISTORIQUE: &str = "Regie/Données de Régie/historique";

fn noter_idee(banc: &Banc, phrase: &str) {
    banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "idee", "phrase": phrase, "notes": "", "etiquettes": [], "lien": "" } }));
}

fn idees(banc: &Banc) -> Vec<(Id, String)> {
    let Reponse::Idees(idees) = banc.ok(json!({ "type": "idees" })) else { unreachable!() };
    idees.into_iter().map(|vue| (vue.idee.id, vue.idee.note.phrase)).collect()
}

fn legende(banc: &Banc, id: &Id, texte: &str) {
    banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": texte }));
}

fn trouver(banc: &Banc, quoi: &str) -> Option<ActionPassee> {
    actions(banc, None).into_iter().find(|a| a.quoi == quoi && a.annulable)
}

#[test]
fn dix_lots_d_une_ia_laissent_les_actions_de_l_utilisateur() {
    let banc = Banc::pret();
    noter_idee(&banc, "la sienne");
    let commun = banc.chemin(HISTORIQUE);
    for i in 0..ACTIONS_PAR_DOSSIER {
        let (id, lot) = (id_date(), i / 100);
        // `defaire` en dernier, comme Régie l'écrit.
        let entree = format!(r#"{{"version":1,"id":"{id}","le":"2026-01-05T10:00:00Z","quoi":"Idée ajoutée par lot","video":null,"par":"ia","lot":{{"id":"lot-{lot}","nom":"Tri"}},"defaire":[{{"type":"idee","id":"{id}","avant":null,"apres":null}}]}}"#);
        fs::write(commun.join(format!("{id}.json")), entree).unwrap();
    }
    assert!(trouver(&banc, "Idée ajoutée").is_some(), "à la lecture");
    {
        let _ia = au_nom_de_l_ia(None);
        noter_idee(&banc, "de l'IA");
    }
    let sienne = actions(&banc, None).into_iter().find(|a| a.quoi == "Idée ajoutée" && a.par == Default::default()).expect("après le rangement");
    banc.ok(json!({ "type": "annuler", "action": sienne.id }));
    assert_eq!(idees(&banc).into_iter().map(|(_, phrase)| phrase).collect::<Vec<_>>(), ["de l'IA"]);
    let restent = fs::read_dir(&commun).unwrap().flatten().filter(|e| e.path().is_file()).count();
    assert!(restent <= ACTIONS_PAR_DOSSIER + 2, "{restent}");
}

#[test]
fn ce_qu_une_ia_retire_s_annule_encore_apres_cent_autres_actions() {
    let banc = Banc::pret();
    noter_idee(&banc, "la sienne");
    let la_sienne = idees(&banc).remove(0).0;
    {
        let _ia = au_nom_de_l_ia(None);
        banc.ok(json!({ "type": "retirer_idees", "idees": [la_sienne] }));
        (0..=ACTIONS_ANNULABLES).for_each(|i| noter_idee(&banc, &format!("ia {i}")));
    }
    let retrait = trouver(&banc, "Idée retirée").expect("le retrait reste");
    banc.ok(json!({ "type": "annuler", "action": retrait.id }));
    assert!(idees(&banc).iter().any(|(id, phrase)| *id == la_sienne && phrase == "la sienne"));
}

#[test]
fn ce_qu_une_ia_recrit_s_annule_encore_apres_cent_autres_actions() {
    let banc = Banc::pret();
    noter_idee(&banc, "la sienne");
    let la_sienne = idees(&banc).remove(0).0;
    {
        let _ia = au_nom_de_l_ia(None);
        banc.ok(json!({ "type": "ecrire_idee", "idee": la_sienne, "note": { "genre": "idee", "phrase": ".", "notes": "", "etiquettes": [], "lien": "" } }));
        (0..=ACTIONS_ANNULABLES).for_each(|i| noter_idee(&banc, &format!("ia {i}")));
    }
    let recrite = actions(&banc, None).into_iter().rfind(|a| a.par == regie_formats::Auteur::Ia && a.annulable).expect("la récriture reste");
    banc.ok(json!({ "type": "annuler", "action": recrite.id }));
    assert!(idees(&banc).iter().any(|(id, phrase)| *id == la_sienne && phrase == "la sienne"));
}

#[test]
fn ce_qu_une_ia_retire_d_une_video_s_annule_encore_apres_treize_autres_videos() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(14);
    legende(&banc, &ids[0], "la sienne");
    // Trop ancienne, son action à lui n'est plus là.
    fs::remove_dir_all(banc.chemin(HISTORIQUE).join(ids[0].as_str())).unwrap();
    {
        let _ia = au_nom_de_l_ia(None);
        ids.iter().rev().for_each(|id| legende(&banc, id, if *id == ids[0] { "" } else { "de l'IA" }));
        ids[1..].iter().for_each(|id| legende(&banc, id, "de l'IA encore"));
    }
    let [retrait] = &actions(&banc, Some(&ids[0]))[..] else { panic!("le retrait reste") };
    banc.ok(json!({ "type": "annuler", "action": retrait.id }));
    assert_eq!(banc.fiche(&ids[0]).legendes.values().collect::<Vec<_>>(), ["la sienne"]);
}

#[test]
fn une_ia_qui_repasse_sur_d_anciennes_videos_ne_change_pas_lesquelles_sont_les_dernieres() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(13);
    ids[..12].iter().for_each(|id| legende(&banc, id, "de lui"));
    {
        let _ia = au_nom_de_l_ia(None);
        ids[..11].iter().for_each(|id| legende(&banc, id, "de l'IA"));
    }
    legende(&banc, &ids[12], "de lui");
    let restent: Vec<bool> = ids.iter().map(|id| banc.chemin(HISTORIQUE).join(id.as_str()).exists()).collect();
    assert_eq!(restent, [[false].as_slice(), &[true; 12]].concat());
}

/// Un lot entier ne prend qu'une place, retraits compris.
#[test]
fn un_lot_de_retraits_s_annule_d_un_geste() {
    let banc = Banc::pret();
    ["un", "deux"].iter().for_each(|phrase| noter_idee(&banc, phrase));
    {
        let _ia = au_nom_de_l_ia(Some(Lot { id: Id::try_from("lot-a".to_owned()).unwrap(), nom: "Tri".into() }));
        idees(&banc).into_iter().for_each(|(id, _)| drop(banc.ok(json!({ "type": "retirer_idees", "idees": [id] }))));
    }
    assert_eq!(idees(&banc), []);
    assert_eq!(basculer(&banc, "annuler").quoi, "Tri (2 actions)");
    assert_eq!(idees(&banc).len(), 2);
}

const SCRIPT: &str = "v0/script.txt";

/// Une vidéo et son script, « avant ».
fn script() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.poser("videos/v0/script.txt", "avant", 1);
    (banc, id)
}

fn lu(banc: &Banc, id: &Id) -> TexteLu {
    let Reponse::LireTexte(lu) = banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": SCRIPT })) else { unreachable!() };
    lu
}

fn ecrire(banc: &Banc, id: &Id, contenu: &str) {
    let ecrit = banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": SCRIPT, "contenu": contenu, "empreinte": lu(banc, id).empreinte }));
    assert!(matches!(ecrit, Reponse::EcrireTexte(TexteEcrit::Ecrit { .. })), "{ecrit:?}");
}

/// Les anciennes versions que l'éditeur propose, la plus récente d'abord.
fn versions(banc: &Banc, id: &Id) -> Vec<String> {
    let lire = |version: Id| match banc.ok(json!({ "type": "lire_version", "video": id, "chemin": SCRIPT, "version": version })) {
        Reponse::LireVersion(contenu) => contenu,
        autre => unreachable!("{autre:?}"),
    };
    lu(banc, id).versions.into_iter().map(|v| lire(v.id)).collect()
}

fn ecrire_et_annuler(banc: &Banc, id: &Id, fois: usize) {
    for i in 0..fois {
        ecrire(banc, id, &format!("ia {i}"));
        basculer(banc, "annuler");
    }
}

#[test]
fn une_ia_qui_ecrit_et_annule_en_boucle_laisse_les_versions_de_l_utilisateur() {
    let (banc, id) = script();
    (0..3).for_each(|i| {
        ecrire(&banc, &id, &format!("lui {i}"));
        // Une autre action entre deux : ses écritures ne se regroupent pas.
        noter_idee(&banc, "une idée");
    });
    let derniere = actions(&banc, Some(&id)).remove(0).id;
    {
        let _ia = au_nom_de_l_ia(None);
        banc.ok(json!({ "type": "annuler", "action": derniere }));
        ecrire_et_annuler(&banc, &id, VERSIONS_PAR_TEXTE + 1);
    }
    let gardees = versions(&banc, &id);
    assert!(["lui 2", "lui 0", "avant"].iter().all(|voulue| gardees.iter().any(|v| v == voulue)), "{gardees:?}");
    banc.ok(json!({ "type": "retablir", "action": derniere }));
    assert_eq!(lu(&banc, &id).contenu, "lui 2");
}

#[test]
fn sa_premiere_recriture_s_annule_encore_quoi_qu_elle_ecrive_et_annule_ensuite() {
    let (banc, id) = script();
    let lot = |nom: &str| au_nom_de_l_ia(Some(Lot { id: Id::try_from(nom.to_owned()).unwrap(), nom: "Récrire".into() }));
    {
        let _ia = lot("lot-a");
        ecrire(&banc, &id, "de l'IA");
    }
    {
        let _ia = lot("lot-b");
        ecrire_et_annuler(&banc, &id, VERSIONS_PAR_TEXTE + 1);
    }
    assert!(versions(&banc, &id).contains(&"avant".into()));
    banc.ok(json!({ "type": "annuler", "action": "lot-a" }));
    assert_eq!(lu(&banc, &id).contenu, "avant");
}

#[test]
fn ses_recritures_oubliees_de_l_historique_ne_chassent_pas_les_versions_de_l_utilisateur() {
    let (banc, id) = script();
    {
        let _ia = au_nom_de_l_ia(None);
        for i in 0..=VERSIONS_PAR_TEXTE {
            ecrire(&banc, &id, &format!("ia {i}"));
            // Ce que feraient cent autres actions entre deux récritures.
            fs::remove_dir_all(banc.chemin(HISTORIQUE).join(id.as_str())).unwrap();
        }
    }
    let gardees = versions(&banc, &id);
    assert_eq!((gardees.len(), gardees.last().map(String::as_str)), (IA_VERSIONS_PAR_TEXTE + 1, Some("avant")));
    // Ce que l'utilisateur écrit ensuite lui revient, et ses versions partent de la même façon qu'avant.
    ecrire(&banc, &id, "lui");
    assert_eq!(versions(&banc, &id)[..2], ["ia 20", "ia 19"]);
}

#[test]
fn une_ancienne_version_sans_auteur_est_a_l_utilisateur() {
    let (banc, id) = script();
    let dossier = banc.chemin(&format!("Regie/Données de Régie/textes/{id}/{}", &crate::reperes::empreinte(SCRIPT.as_bytes())[..32]));
    fs::create_dir_all(&dossier).unwrap();
    (0..VERSIONS_PAR_TEXTE).for_each(|i| fs::write(dossier.join(format!("{}.txt", id_date())), format!("d'avant {i}")).unwrap());
    {
        let _ia = au_nom_de_l_ia(None);
        (0..15).for_each(|i| ecrire(&banc, &id, &format!("ia {i}")));
        fs::remove_dir_all(banc.chemin(HISTORIQUE).join(id.as_str())).unwrap();
        ecrire(&banc, &id, "encore");
    }
    let gardees = versions(&banc, &id);
    // La plus ancienne laisse sa place au texte d'avant l'IA, qui est aussi à l'utilisateur.
    assert_eq!(gardees.iter().filter(|v| v.starts_with("d'avant") || *v == "avant").count(), VERSIONS_PAR_TEXTE, "{gardees:?}");
    assert!(gardees.contains(&"avant".into()) && gardees.contains(&"d'avant 1".into()));
}
