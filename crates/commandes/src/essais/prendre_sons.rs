//! Prendre un son d'un dossier relié : copié par le chemin des ajouts ordinaires, et jamais autre chose que ce qui a été montré.
use super::collection::son;
use super::historique::basculer;
use super::*;
use regie_formats::{AjoutElements, Alerte, CodeErreur, Rayon};

impl Banc {
    fn prendre(&self, rayon: &str, chemins: &[&str]) -> Result<AjoutElements, Erreur> {
        let source = &self.sources()[0].id;
        let sons: Vec<Value> = chemins.iter().map(|c| json!({ "source": source, "chemin": c })).collect();
        match self.agir(json!({ "type": "prendre_sons", "rayon": rayon, "sons": sons }))? {
            Reponse::PrendreSons(ajout) => Ok(ajout),
            autre => unreachable!("{autre:?}"),
        }
    }
}

/// `pluie.wav` et `loin/orage.wav`, dans un dossier de sons.
fn garni() -> Banc {
    let banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.poser("sons/loin/orage.wav", son(2), 1);
    banc.ajouter_sons("sons");
    banc
}

#[test]
fn un_son_pris_est_copie_quitte_la_liste_et_y_revient_quand_on_annule() {
    let banc = garni();
    let avant = banc.photo("sons");
    let ajout = banc.prendre("musique", &["loin/orage.wav"]).unwrap();
    assert_eq!((ajout.ajoutes.len(), ajout.deja_la.len(), ajout.refuses.len()), (1, 0, 0));
    let element = &banc.elements()[&ajout.ajoutes[0]];
    assert_eq!((element.titre.as_str(), element.rayon, element.version), ("orage", Rayon::Musique, 1));
    assert_eq!((banc.ranges(), banc.chemins_trouves()), (vec!["Musiques/orage.wav".to_owned()], vec!["pluie.wav".to_owned()]));
    assert_eq!((banc.photo("sons"), banc.historique()[0].as_str()), (avant.clone(), "Musique ajoutée"));
    basculer(&banc, "annuler");
    assert!(banc.elements().is_empty() && banc.chemins_trouves().len() == 2 && banc.photo("sons") == avant);
}

#[test]
fn seul_un_son_montre_se_prend() {
    let banc = garni();
    banc.poser("dehors.wav", son(3), 1);
    // Là, mais jamais lu : il n'est pas dans la liste.
    banc.poser("sons/neuf.wav", son(4), 1);
    let absolu = banc.chemin("sons/pluie.wav").to_str().unwrap().to_owned();
    for faux in ["../dehors.wav", "loin/../pluie.wav", "./pluie.wav", "loin\\orage.wav", &absolu, "neuf.wav", "loin", ""] {
        let refus = banc.prendre("bruitage", &["pluie.wav", faux]).unwrap_err();
        assert!(matches!(refus.code, CodeErreur::Introuvable | CodeErreur::DemandeInvalide), "{faux} : {refus:?}");
        assert!(!refus.message.contains("dehors") && banc.elements().is_empty(), "{faux}");
    }
    let ailleurs = json!({ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": "autre", "chemin": "pluie.wav" }] });
    assert_eq!(code(banc.agir(ailleurs)), CodeErreur::Introuvable);
    assert_eq!(banc.prendre("image", &["pluie.wav"]).unwrap_err().code, CodeErreur::DemandeInvalide);
    let source = banc.sources()[0].id.clone();
    banc.ok(json!({ "type": "retirer_source", "source": source }));
    let retire = json!({ "type": "prendre_sons", "rayon": "bruitage", "sons": [{ "source": source, "chemin": "pluie.wav" }] });
    assert_eq!(code(banc.agir(retire)), CodeErreur::Introuvable);
}

#[test]
fn un_son_disparu_est_dit_et_les_autres_se_prennent() {
    let banc = garni();
    fs::remove_file(banc.chemin("sons/loin/orage.wav")).unwrap();
    let ajout = banc.prendre("bruitage", &["loin/orage.wav", "pluie.wav"]).unwrap();
    assert_eq!((ajout.ajoutes.len(), ajout.refuses.len(), ajout.refuses[0].nom.as_str()), (1, 1, "orage.wav"));
    assert!(ajout.refuses[0].message.contains("n'est plus là"), "{}", ajout.refuses[0].message);
}

/// Depuis la lecture, le dossier est devenu un lien : son chemin est toujours dans la liste, mais il mène dehors.
#[cfg(unix)]
#[test]
fn un_lien_qui_sort_du_dossier_ne_se_prend_pas() {
    let banc = garni();
    banc.poser("dehors/orage.wav", son(9), 1);
    fs::rename(banc.chemin("sons/loin"), banc.chemin("range")).unwrap();
    std::os::unix::fs::symlink(banc.chemin("dehors"), banc.chemin("sons/loin")).unwrap();
    // Ni montré pour l'écoute, ni pris.
    let vu = banc.sons_trouves(json!({ "recherche": "orage" })).sons.remove(0);
    assert_eq!((vu.adresse, vu.mesures), (None, None));
    assert_eq!(banc.prendre("bruitage", &["pluie.wav", "loin/orage.wav"]).unwrap_err().code, CodeErreur::HorsLimites);
    assert!(banc.elements().is_empty() && banc.ranges().is_empty());
}

#[test]
fn le_meme_son_deux_fois_ne_fait_qu_un_element() {
    let banc = garni();
    banc.poser("sons/copie.wav", son(1), 1);
    banc.relire();
    let ajout = banc.prendre("bruitage", &["pluie.wav", "pluie.wav", "copie.wav"]).unwrap();
    assert_eq!((ajout.ajoutes.len(), ajout.deja_la.len()), (1, 1));
    let encore = banc.prendre("bruitage", &["pluie.wav"]).unwrap();
    assert_eq!((encore.action, encore.ajoutes.len(), &encore.deja_la), (None, 0, &ajout.ajoutes));
    assert_eq!((banc.elements().len(), banc.ranges().len()), (1, 1));
}

/// La version 1.0.0 ne connaît pas ce rayon : elle doit laisser la fiche de côté, pas la réécrire.
#[test]
fn une_voix_s_ecrit_en_version_2_et_ne_reclame_pas_de_licence() {
    let mut banc = garni();
    let voix = banc.prendre("voix", &["pluie.wav"]).unwrap().ajoutes.remove(0);
    let bruit = banc.prendre("bruitage", &["loin/orage.wav"]).unwrap().ajoutes.remove(0);
    let versions = |banc: &Banc| [&voix, &bruit].map(|id| banc.elements()[id].version);
    assert_eq!((versions(&banc), banc.ranges()), ([2, 1], vec!["Bruitages/orage.wav".into(), "Voix/pluie.wav".into()]));
    assert_eq!((banc.alertes(&voix), banc.alertes(&bruit)), (vec![], vec![Alerte::LicenceACompleter]));
    assert_eq!(banc.historique()[1], "Voix ajoutée");
    banc.relancer();
    assert_eq!(banc.bibliotheque().len(), 2);
    // Un rayon mal deviné se corrige, et la version suit.
    banc.champ(&voix, json!({ "type": "rayon", "rayon": "musique" })).unwrap();
    banc.champ(&bruit, json!({ "type": "rayon", "rayon": "voix" })).unwrap();
    assert_eq!(versions(&banc), [1, 2]);
    basculer(&banc, "annuler");
    assert_eq!(versions(&banc), [1, 1]);
}
