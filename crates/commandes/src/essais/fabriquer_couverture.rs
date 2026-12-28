//! Critère 6 : une couverture fabriquée pour de vrai, depuis ses trois départs, puis annulée, rétablie, choisie ou retouchée.
use super::bibliotheque::changer;
use super::fabrique::chemin_de;
use super::historique::{actions, basculer, dernier};
use super::plateau::{media, programmes};
use super::*;
use crate::auteur::{au_nom_de_l_ia, Lot};
use crate::reperes::repere;
use regie_formats::{CodeErreur, Evenement, Rayon, Role};

const LIEU: &str = "videos/film/film-couverture.jpg";

fn banc() -> (Banc, Id) {
    let banc = Banc::avec(programmes());
    banc.poser("videos/film/film.mp4", media("film.mp4"), 0);
    banc.poser("ailleurs/photo.jpg", media("couverture.jpg"), 0);
    banc.ajouter("videos", "dossier");
    let id = banc.fiches()["film"].id.clone();
    (banc, id)
}

/// Une image de la bibliothèque.
fn ranger_image(banc: &Banc, id: &str) {
    changer(banc, id, |e| (e.rayon, e.fichier) = (Rayon::Image, "image.jpg".into())).unwrap();
    fs::write(banc.chemin("Regie/Bibliothèque/Images/image.jpg"), media("couverture.jpg")).unwrap();
}

fn instant(instant_s: f64) -> Value {
    json!({ "type": "instant", "instant_s": instant_s })
}

fn photo(banc: &Banc) -> Value {
    json!({ "type": "fichier", "lieu": banc.autoriser("ailleurs/photo.jpg") })
}

impl Banc {
    fn couvrir(&self, video: &Id, depart: Value) -> Result<Option<Id>, Erreur> {
        match self.agir(json!({ "type": "fabriquer_couverture", "video": video, "depart": depart }))? {
            Reponse::FabriquerCouverture(fait) => Ok(fait.action),
            autre => unreachable!("{autre:?}"),
        }
    }

    /// Le fichier que la fiche montre, son contenu, et s'il est choisi. Le repère de la fiche est le sien.
    fn couverture(&self, video: &Id) -> Option<(String, Vec<u8>, bool)> {
        let piece = self.fiche(video).pieces.remove(&Role::Couverture)?;
        let fichier = self.chemin("videos").join(&piece.chemin);
        assert_eq!(piece.repere, repere(&fichier).unwrap(), "{}", piece.chemin);
        Some((piece.chemin, fs::read(fichier).unwrap(), piece.choisi))
    }

    fn choisir_la_couverture(&self, video: &Id, chemin: Option<&str>) {
        self.ok(json!({ "type": "designer", "video": video, "role": "couverture", "chemin": chemin }));
    }

    fn images(&self) -> Vec<String> {
        let mut noms: Vec<String> = fs::read_dir(self.chemin("videos/film")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".jpg")).collect();
        noms.sort();
        noms
    }
}

#[test]
fn les_trois_departs_s_annulent_et_se_retablissent() {
    let (banc, id) = banc();
    ranger_image(&banc, "dessin");
    let recu = banc.ecouter();
    let mut vues = vec![banc.couverture(&id)];
    for depart in [instant(1.0), photo(&banc), json!({ "type": "element", "element": "dessin" })] {
        assert!(banc.couvrir(&id, depart).unwrap().is_some());
        assert!(recu.try_iter().any(|e| matches!(e, Evenement::Videos { videos: Some(v) } if v == [id.clone()])));
        let vue = banc.couverture(&id).unwrap();
        assert_eq!((vue.0.as_str(), &vue.1[..2], vue.2), ("film/film-couverture.jpg", &[0xff, 0xd8][..], false));
        assert_eq!(dernier(&banc).quoi, "Couverture fabriquée");
        vues.push(Some(vue));
    }
    let element = |banc: &Banc| banc.fiche(&id).fabriques[&Role::Couverture].element.as_ref().map(ToString::to_string);
    assert_eq!(element(&banc).as_deref(), Some("dessin"));
    // La photo et le dessin sont la même image : ce n'est pas la même origine.
    assert_eq!((vues[2] == vues[3], vues[1] == vues[2]), (true, false));
    for rang in [2, 1, 0] {
        basculer(&banc, "annuler");
        assert_eq!((banc.couverture(&id), element(&banc)), (vues[rang].clone(), None));
    }
    assert_eq!(banc.images(), Vec::<String>::new());
    for vue in &vues[1..] {
        basculer(&banc, "retablir");
        assert_eq!(&banc.couverture(&id), vue);
    }
    assert_eq!((element(&banc).as_deref(), banc.images().len()), (Some("dessin"), 1));
}

fn lot(nom: &str) -> crate::auteur::Tenu {
    au_nom_de_l_ia(Some(Lot { id: Id::try_from(nom.to_owned()).unwrap(), nom: "Essayer".into() }))
}

/// `film.mp4` a cinquante images différentes.
fn a_l_image(rang: usize) -> Value {
    instant(rang as f64 * 0.04)
}

#[test]
fn les_couvertures_d_une_ia_laissent_celles_de_l_utilisateur_et_s_annulent_jusqu_a_la_sienne() {
    let (banc, id) = banc();
    let siennes = [0, 1].map(|rang| {
        banc.couvrir(&id, a_l_image(rang)).unwrap();
        banc.couverture(&id)
    });
    {
        let _ia = lot("lot-a");
        (2..14).for_each(|rang| drop(banc.couvrir(&id, a_l_image(rang)).unwrap()));
    }
    banc.ok(json!({ "type": "annuler", "action": "lot-a" }));
    assert_eq!(banc.couverture(&id), siennes[1]);
    basculer(&banc, "annuler");
    assert_eq!(banc.couverture(&id), siennes[0]);
}

/// Refaite par l'utilisateur, la même image est à lui.
#[test]
fn une_couverture_d_une_ia_que_l_utilisateur_refait_devient_la_sienne() {
    let (banc, id) = banc();
    let fabriquer_dix = |lots: &str, rangs: std::ops::Range<usize>| {
        let _ia = lot(lots);
        rangs.for_each(|rang| drop(banc.couvrir(&id, a_l_image(rang)).unwrap()));
    };
    fabriquer_dix("lot-a", 0..1);
    let sienne = banc.couverture(&id);
    banc.couvrir(&id, a_l_image(0)).unwrap();
    fabriquer_dix("lot-b", 1..13);
    banc.ok(json!({ "type": "annuler", "action": "lot-b" }));
    assert_eq!(banc.couverture(&id), sienne);
}

/// Une image encore gardée reste dans les cent que la fiche retient.
#[test]
fn celle_de_l_utilisateur_se_rend_encore_apres_cent_images() {
    let (banc, id) = banc();
    banc.couvrir(&id, a_l_image(0)).unwrap();
    let sienne = banc.couverture(&id);
    let _ia = lot("lot-a");
    banc.couvrir(&id, a_l_image(1)).unwrap();
    banc.ailleurs(&id, |f| drop(f.fabriques.get_mut(&Role::Couverture).unwrap().empreintes.splice(1..1, (0..98).map(|i| format!("{i:064}")))));
    banc.relire();
    banc.couvrir(&id, a_l_image(2)).unwrap();
    banc.ok(json!({ "type": "annuler", "action": "lot-a" }));
    assert_eq!(banc.couverture(&id), sienne);
}

/// Critère 8, côté couverture.
#[test]
fn relire_apres_une_couverture_ne_change_rien() {
    let (banc, id) = banc();
    banc.couvrir(&id, instant(0.5)).unwrap();
    banc.poser("videos/film/couverture.jpg", media("couverture.jpg"), 0);
    let avant = banc.fiche(&id);
    assert_eq!((banc.relire().ajoutees, banc.videos().len(), banc.fiche(&id)), (0, 1, avant));
}

/// Premier trou de la tâche 10.
#[test]
fn la_couverture_devinee_revient_tout_de_suite() {
    let (banc, id) = banc();
    banc.poser("videos/film/couverture.jpg", media("couverture.jpg"), 0);
    banc.relire();
    let devinee = banc.couverture(&id);
    assert_eq!(devinee.as_ref().unwrap().0, "film/couverture.jpg");
    banc.couvrir(&id, instant(0.5)).unwrap();
    let fabriquee = banc.couverture(&id);
    assert_eq!(fabriquee.as_ref().unwrap().0, "film/film-couverture.jpg");
    for _ in 0..2 {
        basculer(&banc, "annuler");
        assert_eq!((banc.couverture(&id), banc.images()), (devinee.clone(), vec!["couverture.jpg".to_owned()]));
        basculer(&banc, "retablir");
        assert_eq!(banc.couverture(&id), fabriquee);
    }
    // Effacée entre-temps, elle ne revient pas : la fiche ne montrerait rien.
    fs::remove_file(banc.chemin("videos/film/couverture.jpg")).unwrap();
    basculer(&banc, "annuler");
    assert_eq!(banc.couverture(&id), None);
}

/// Second trou de la tâche 10.
#[test]
fn choisie_depuis_elle_ne_s_efface_pas_sous_l_utilisateur() {
    let (banc, id) = banc();
    let premiere = banc.couvrir(&id, instant(0.5)).unwrap().unwrap();
    let seconde = banc.couvrir(&id, instant(1.5)).unwrap().unwrap();
    banc.choisir_la_couverture(&id, Some("film/film-couverture.jpg"));
    let choisie = banc.couverture(&id);
    let refus = banc.agir(json!({ "type": "annuler", "action": seconde })).unwrap_err();
    assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::DemandeInvalide, "Tu as choisi cette couverture depuis. Annule d'abord ce choix, puis recommence."));
    assert!(actions(&banc, None).iter().filter(|a| a.id == seconde || a.id == premiere).all(|a| !a.annulable));
    assert_eq!(banc.couverture(&id), choisie);
    // Une nouvelle ne prend pas sa place sur le disque : elle se met à côté.
    banc.couvrir(&id, photo(&banc)).unwrap();
    assert_eq!(banc.couverture(&id).unwrap().0, "film/film-couverture-2.jpg");
    assert_eq!(fs::read(banc.chemin(LIEU)).unwrap(), choisie.as_ref().unwrap().1);
    basculer(&banc, "annuler");
    assert_eq!((banc.couverture(&id), banc.images()), (choisie, vec!["film-couverture.jpg".to_owned()]));
}

/// Annulée, son fichier est parti : le nom n'est plus à Régie, et l'image que l'utilisateur y pose est la sienne.
#[test]
fn annulee_elle_rend_son_nom_a_l_utilisateur() {
    let (banc, id) = banc();
    banc.couvrir(&id, instant(0.5)).unwrap();
    basculer(&banc, "annuler");
    assert_eq!((banc.couverture(&id), banc.images()), (None, Vec::<String>::new()));
    banc.poser("videos/film/film-couverture.jpg", media("couverture.jpg"), 1);
    banc.relire();
    let sienne = Some(("film/film-couverture.jpg".to_owned(), media("couverture.jpg"), false));
    assert_eq!(banc.couverture(&id), sienne);
    // Rétablir ne l'écrase pas, et la suivante se range à côté.
    assert!(banc.agir(json!({ "type": "retablir", "action": null })).is_err());
    assert_eq!(banc.couverture(&id), sienne);
    banc.couvrir(&id, instant(0.5)).unwrap();
    assert_eq!(banc.images(), ["film-couverture-2.jpg", "film-couverture.jpg"]);
    basculer(&banc, "annuler");
    assert_eq!((banc.couverture(&id), banc.images()), (sienne, vec!["film-couverture.jpg".to_owned()]));
}

#[test]
fn celle_de_l_utilisateur_cede_le_role_et_revient() {
    let (banc, id) = banc();
    banc.poser("videos/film/la mienne.jpg", media("couverture.jpg"), 0);
    banc.choisir_la_couverture(&id, Some("film/la mienne.jpg"));
    let mienne = banc.couverture(&id);
    banc.couvrir(&id, instant(0.5)).unwrap();
    let fabriquee = banc.couverture(&id);
    assert_eq!(fabriquee.as_ref().unwrap().0, "film/film-couverture.jpg");
    basculer(&banc, "annuler");
    assert_eq!((banc.couverture(&id), banc.images()), (mienne, vec!["la mienne.jpg".to_owned()]));
    basculer(&banc, "retablir");
    assert_eq!(banc.couverture(&id), fabriquee);
    // Vidé exprès, puis fabriqué : annuler revide.
    banc.choisir_la_couverture(&id, None);
    banc.couvrir(&id, photo(&banc)).unwrap();
    assert!(banc.couverture(&id).is_some());
    basculer(&banc, "annuler");
    assert_eq!((banc.couverture(&id), banc.fiche(&id).ecartes.contains(&Role::Couverture)), (None, true));
}

#[test]
fn retouchee_ou_effacee_entre_temps() {
    let (banc, id) = banc();
    banc.couvrir(&id, instant(0.5)).unwrap();
    fs::write(banc.chemin(LIEU), "retouchée").unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    // Elle est à l'utilisateur : la suivante se met à côté, et son annulation ne touche qu'elle.
    banc.couvrir(&id, instant(1.0)).unwrap();
    assert_eq!(banc.images(), ["film-couverture-2.jpg", "film-couverture.jpg"]);
    basculer(&banc, "annuler");
    assert_eq!((banc.images(), fs::read(banc.chemin(LIEU)).unwrap()), (vec!["film-couverture.jpg".to_owned()], b"retouch\xc3\xa9e".to_vec()));
    // Effacée à la main : annuler la suivante ne ressuscite pas la précédente.
    fs::remove_file(banc.chemin(LIEU)).unwrap();
    banc.couvrir(&id, instant(0.5)).unwrap();
    basculer(&banc, "annuler");
    assert_eq!(banc.images(), Vec::<String>::new());
}

/// Coupée à chaque écriture, sur une première couverture puis sur la suivante : la fiche se relit, et l'annulation passe toujours.
#[test]
fn coupee_a_chaque_ecriture() {
    use crate::ecriture::coupure;
    for deja in [false, true] {
        for pas in 0.. {
            let (mut banc, id) = banc();
            banc.poser("videos/film/couverture.jpg", media("couverture.jpg"), 0);
            banc.relire();
            if deja {
                banc.couvrir(&id, photo(&banc)).unwrap();
            }
            let (avant, images, actions_avant) = (banc.couverture(&id), banc.images(), banc.historique().len());
            coupure::apres(Some(pas));
            let faite = banc.couvrir(&id, instant(0.5));
            coupure::apres(None);
            banc.relancer();
            banc.relire();
            let (vue, inscrites) = (chemin_de(&banc.fiche(&id), Role::Couverture).map(str::to_owned), banc.historique().len() - actions_avant);
            assert!(banc.chemin("videos").join(vue.as_ref().unwrap()).is_file(), "pas {pas} : la fiche montre un fichier absent");
            assert!(inscrites == 1 || banc.couverture(&id) == avant, "pas {pas}");
            if inscrites == 1 {
                basculer(&banc, "annuler");
                assert_eq!((banc.couverture(&id), banc.images()), (avant, images), "pas {pas}");
            }
            if faite.is_ok() {
                assert!(vue.as_deref() == Some("film/film-couverture.jpg") && pas > 5);
                break;
            }
        }
    }
}

#[test]
fn les_refus_n_ecrivent_rien() {
    let (banc, id) = banc();
    super::poser::ranger(&banc, "calme");
    changer(&banc, "parti", |e| e.rayon = Rayon::Image).unwrap();
    fs::write(banc.chemin("ailleurs/notes.txt"), "rien").unwrap();
    let refus = |depart: Value, voulu: CodeErreur| {
        let avant = (banc.photo("videos"), banc.fiche(&id), banc.historique());
        assert_eq!(banc.couvrir(&id, depart.clone()).unwrap_err().code, voulu, "{depart}");
        assert_eq!((banc.photo("videos"), banc.fiche(&id), banc.historique()), avant);
    };
    refus(instant(9.0), CodeErreur::DemandeInvalide);
    refus(json!({ "type": "fichier", "lieu": banc.autoriser("ailleurs/notes.txt") }), CodeErreur::FichierIllisible);
    refus(json!({ "type": "fichier", "lieu": "inconnu" }), code(banc.agir(json!({ "type": "copier_dans_atelier", "lieux": ["inconnu"] }))));
    refus(json!({ "type": "element", "element": "calme" }), CodeErreur::DemandeInvalide);
    refus(json!({ "type": "element", "element": "parti" }), CodeErreur::Introuvable);
    refus(json!({ "type": "element", "element": "jamais" }), CodeErreur::Introuvable);
    // Deux fois la même image : rien de neuf à annuler.
    banc.couvrir(&id, instant(0.5)).unwrap();
    let historique = banc.historique();
    assert_eq!((banc.couvrir(&id, instant(0.5)).unwrap(), banc.historique()), (None, historique));
}
