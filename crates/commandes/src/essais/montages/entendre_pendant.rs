//! Ce qui change, s'arrête ou disparaît pendant que Régie écoute un montage : jamais rien d'à moitié posé.
use super::entendre::{phrase, Dictee, FINI};
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::paroles::NOM;
use crate::essais::plateau::vivant;
use regie_formats::{CodeErreur, EtatTravail, GenreTravail};

/// Whisper est parti, et le montage est comme avant.
fn rien_n_est_pose(dictee: &Dictee, avant: &[u8]) {
    assert!(!vivant(&dictee.faux("numero")));
    assert_eq!((dictee.scene().octets(), dictee.rangement()), (avant.to_vec(), vec![NOM.to_owned()]));
}

#[test]
fn redemande_c_est_le_meme_et_arrete_il_ne_laisse_rien() {
    let dictee = Dictee::parlante();
    let avant = dictee.scene().octets();
    let travail = dictee.en_route();
    assert_eq!(dictee.ecrire(false).unwrap().id, travail.id);
    assert_eq!(code(dictee.scene().banc.agir(json!({ "type": "effacer_modele" }))), CodeErreur::Occupe);
    dictee.scene().banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    assert_eq!(dictee.fin(&travail), EtatTravail::Arrete);
    rien_n_est_pose(&dictee, &avant);
}

#[test]
fn regie_fermee_en_route_ne_laisse_rien() {
    let dictee = Dictee::parlante();
    let avant = dictee.scene().octets();
    dictee.en_route();
    dictee.scene().banc.regie.fermer();
    rien_n_est_pose(&dictee, &avant);
}

/// Tout est entendu, il ne reste qu'à poser : l'arrêt demandé à ce moment-là compte encore.
#[test]
fn arrete_juste_avant_de_poser_il_ne_pose_rien() {
    let dictee = Dictee::parlante();
    let avant = dictee.scene().octets();
    let travail = dictee.en_route();
    {
        let _verrou = dictee.scene().banc.regie.etat().unwrap();
        dictee.laisser_finir();
        attendre("la dernière écoute", || (dictee.faux("3.wav").exists() && dictee.rangement() == [NOM]).then_some(()));
        std::thread::sleep(std::time::Duration::from_millis(200));
        dictee.scene().banc.regie.travaux.arreter(&travail.id).unwrap();
    }
    assert_eq!(dictee.fin(&travail), EtatTravail::Arrete);
    assert_eq!(dictee.scene().octets(), avant);
}

#[test]
fn le_montage_change_pendant_l_ecoute_et_garde_ses_changements() {
    let dictee = Dictee::parlante();
    let travail = dictee.en_route();
    // Un plan coupé, une phrase écrite à la main, et « voix » qui s'en va avec tout ce qui s'en servait.
    let a_la_main = json!({ "quoi": "poser_phrase", "media": "prise", "phrase": phrase("main", 7.0, 7.5, "à la main", true) });
    let sans_voix = json!([{ "quoi": "couper_plan", "id": "a", "a_s": 3.0, "neuf": "a2" }, a_la_main, { "quoi": "retirer_son", "id": "un" }, { "quoi": "retirer_son", "id": "deux" },
        { "quoi": "retirer_son", "id": "trois" }, { "quoi": "retirer_son", "id": "quatre" }, { "quoi": "retirer_media", "id": "voix" }]);
    dictee.scene().changer("couper", sans_voix).unwrap();
    let pendant = dictee.scene().montage();
    dictee.laisser_finir();
    assert_eq!(dictee.fin(&travail), FINI);
    let apres = dictee.scene().montage();
    assert_eq!(dictee.phrases("prise"), [(1.5, 2.5, "Les semis".to_owned()), (7.0, 7.5, "à la main".to_owned())]);
    assert_eq!((&apres.plans, &apres.medias, &apres.pistes, apres.revision), (&pendant.plans, &pendant.medias, &pendant.pistes, pendant.revision + 1));
    assert!(dictee.phrases("voix").is_empty());
}

#[test]
fn un_fichier_change_pendant_l_ecoute_fait_tout_refuser() {
    let dictee = Dictee::parlante();
    let avant = dictee.scene().octets();
    let travail = dictee.en_route();
    let chemin = dictee.scene().banc.chemin("videos/film/prise.mp4");
    let autre = [fs::read(&chemin).unwrap(), vec![0; 64]].concat();
    fs::write(chemin, autre).unwrap();
    dictee.laisser_finir();
    assert_eq!(dictee.fin(&travail), EtatTravail::Echec { message: "« prise.mp4 » a changé pendant l'écoute. Recommence quand il est fini.".into() });
    rien_n_est_pose(&dictee, &avant);
}

/// Les deux écrivent leur son et lisent leur résultat sous les mêmes noms, dans le dossier du modèle.
#[test]
fn une_autre_ecoute_attend_la_fin_de_la_sienne() {
    let dictee = Dictee::parlante();
    let travail = dictee.en_route();
    let banc = &dictee.scene().banc;
    let Reponse::Ecouter(autre) = banc.ok(json!({ "type": "ecouter", "video": dictee.scene().id, "langue": null })) else { unreachable!() };
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(banc.travaux().into_iter().find(|t| t.genre == GenreTravail::Ecoute).unwrap().etat, EtatTravail::EnAttente);
    assert_eq!(fs::read_to_string(dictee.faux("ecoutes")).unwrap().lines().count(), 1);
    dictee.entendra(4, &[(0, 1000, " Le film")]);
    dictee.laisser_finir();
    assert_eq!((dictee.fin(&travail), dictee.fin(&autre)), (FINI, FINI));
    assert_eq!(dictee.phrases("prise").len(), 2);
}
