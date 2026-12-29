//! Critère 8 : la couverture que Régie fabrique s'annule et se rétablit, et ne prend jamais la place d'une image de l'utilisateur.
use super::historique::{actions, basculer, dernier, forger};
use super::*;
use crate::couvertures::{borner, garder_neuve, Version};
use crate::historique::Defaire;
use crate::reperes::{empreinte, repere};
use regie_formats::{CodeErreur, Fabrique, Piece, Role};

pub(super) const LIEU: &str = "v0/v0-couverture.jpg";

/// Ce que fera `FabriquerCouverture` : garder l'image, l'écrire à côté de la vidéo, le noter dans la fiche.
pub(super) fn fabriquer(banc: &Banc, id: &Id, image: &str, element: Option<&str>) {
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    let mut fiche = atelier.video(id).unwrap().clone();
    let element = element.map(|e| Id::try_from(e.to_owned()).unwrap());
    let neuve = Version { empreinte: garder_neuve(&atelier.racine, id, image.as_bytes()).unwrap(), element: element.clone() };
    let mut fabrique = fiche.fabriques.remove(&Role::Couverture).unwrap_or(Fabrique { chemin: LIEU.into(), empreintes: Vec::new(), sous_titres: Vec::new(), depart: None, reglages: String::new(), element: None, le: maintenant() });
    let ancienne = fabrique.empreintes.last().map(|e| Version { empreinte: e.clone(), element: fabrique.element.clone() });
    fabrique.empreintes.push(neuve.empreinte.clone());
    fabrique.element = element;
    fiche.fabriques.insert(Role::Couverture, fabrique);
    fs::write(banc.chemin("videos").join(LIEU), image).unwrap();
    fiche.pieces.insert(Role::Couverture, Piece { chemin: LIEU.into(), repere: repere(&banc.chemin("videos").join(LIEU)).unwrap(), choisi: false });
    let defaire = vec![Defaire::Couverture { video: id.clone(), chemin: LIEU.into(), avant: ancienne, apres: Some(neuve.clone()), devinee: None }];
    inscrire(atelier, Entree::nouvelle("Couverture fabriquée", Some(id.clone()), defaire), vec![Changement::Fiche(id.clone(), Some(Box::new(fiche)))]).unwrap();
    borner(atelier, id, Some(&neuve.empreinte)).unwrap();
}

fn image(banc: &Banc) -> Option<String> {
    fs::read_to_string(banc.chemin("videos").join(LIEU)).ok()
}

/// L'image à sa place, celle de la bibliothèque dont elle vient, et ce que la fiche en dit, qui doit suivre.
fn etat(banc: &Banc, id: &Id) -> (Option<String>, Option<String>) {
    let (fiche, image) = (banc.fiche(id), image(banc));
    let piece = fiche.pieces.get(&Role::Couverture);
    assert_eq!(piece.map(|p| p.repere.clone()), image.as_ref().map(|_| repere(&banc.chemin("videos").join(LIEU)).unwrap()));
    let fabrique = &fiche.fabriques[&Role::Couverture];
    if let Some(image) = &image {
        assert_eq!(fabrique.empreintes.last(), Some(&empreinte(image.as_bytes())));
    }
    (image, fabrique.element.as_ref().map(ToString::to_string))
}

fn attendu(image: &str, element: Option<&str>) -> (Option<String>, Option<String>) {
    (Some(image.into()), element.map(Into::into))
}

fn trois(banc: &Banc) -> Id {
    let id = banc.poser_fiches(1).remove(0);
    fabriquer(banc, &id, "image une", Some("photo"));
    fabriquer(banc, &id, "image deux", None);
    fabriquer(banc, &id, "image trois", Some("dessin"));
    id
}

#[test]
fn chaque_annulation_rend_l_image_d_avant_et_chaque_retablissement_celle_d_apres() {
    let mut banc = Banc::pret();
    let id = trois(&banc);
    assert_eq!(etat(&banc, &id), attendu("image trois", Some("dessin")));
    basculer(&banc, "annuler");
    assert_eq!(etat(&banc, &id), attendu("image deux", None));
    basculer(&banc, "annuler");
    assert_eq!(etat(&banc, &id), attendu("image une", Some("photo")));
    basculer(&banc, "retablir");
    assert_eq!(etat(&banc, &id), attendu("image deux", None));
    banc.relancer();
    basculer(&banc, "retablir");
    assert_eq!(etat(&banc, &id), attendu("image trois", Some("dessin")));
    // Jusqu'avant la première : il n'y avait pas de fichier.
    banc.ok(json!({ "type": "revenir_a", "video": id, "action": null }));
    assert_eq!(etat(&banc, &id), (None, None));
    basculer(&banc, "retablir");
    assert_eq!(etat(&banc, &id), attendu("image une", Some("photo")));
}

#[test]
fn une_couverture_changee_ailleurs_n_est_ni_ecrasee_ni_effacee() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let lieu = banc.chemin("videos").join(LIEU);
    let refuse = |sens: &str| {
        let avant = fs::read(&lieu).unwrap();
        assert!(!dernier(&banc).annulable);
        assert_eq!(code(banc.agir(json!({ "type": sens, "action": null }))), CodeErreur::ChangeAilleurs);
        assert_eq!(fs::read(&lieu).unwrap(), avant);
    };
    // Annuler la première l'effacerait.
    fabriquer(&banc, &id, "image une", None);
    fs::write(&lieu, "retouchée").unwrap();
    refuse("annuler");
    // Annuler la seconde remettrait la première.
    fs::write(&lieu, "image une").unwrap();
    fabriquer(&banc, &id, "image deux", None);
    fs::write(&lieu, "retouchée").unwrap();
    refuse("annuler");
    fs::write(&lieu, "image deux").unwrap();
    basculer(&banc, "annuler");
    basculer(&banc, "annuler");
    assert_eq!(image(&banc), None);
    // Rétablir la première prendrait la place de ce qui s'est mis là.
    fs::write(&lieu, "ma photo").unwrap();
    assert!(actions(&banc, None).iter().filter(|a| a.annulee).all(|a| !a.annulable));
    assert_eq!(code(banc.agir(json!({ "type": "retablir", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(image(&banc).unwrap(), "ma photo");
}

#[test]
fn les_dix_dernieres_images_sont_gardees_et_les_autres_ne_se_rendent_plus() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    (1..=12).for_each(|i| fabriquer(&banc, &id, &format!("image {i}"), None));
    let gardees = || fs::read_dir(banc.chemin(&format!("Regie/Données de Régie/couvertures/{id}"))).unwrap().count();
    assert_eq!(gardees(), 10);
    for i in (3..12).rev() {
        basculer(&banc, "annuler");
        assert_eq!(etat(&banc, &id), attendu(&format!("image {i}"), None));
    }
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    // Les plus anciennes au nom de la fiche, pas les premières écrites : la troisième vient de resservir.
    fabriquer(&banc, &id, "image 13", None);
    assert_eq!(gardees(), 10);
    basculer(&banc, "annuler");
    assert_eq!(etat(&banc, &id), attendu("image 3", None));
}

/// Critère 11, côté image : une entrée et une fiche venues d'un autre ordinateur ne désignent pas une photo de l'utilisateur.
#[test]
fn une_entree_forgee_n_efface_ni_n_ecrase_une_photo() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fabriquer(&banc, &id, "image une", None);
    fs::write(banc.chemin("videos/v0/photo.jpg"), "ma photo").unwrap();
    let version = |contenu: &str| json!({ "empreinte": empreinte(contenu.as_bytes()), "element": null });
    let refusee = |chemin: &str, avant: Value, apres: Value| {
        let photo = banc.photo("videos");
        forger(&banc, &format!("{id}/zzzz"), "zzzz", json!([{ "type": "couverture", "video": id, "chemin": chemin, "avant": avant, "apres": apres }]));
        assert!(!dernier(&banc).annulable, "{chemin} {avant}");
        assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": "zzzz" }))), CodeErreur::ChangeAilleurs);
        assert_eq!(banc.photo("videos"), photo);
    };
    refusee("v0/photo.jpg", json!(null), version("ma photo"));
    // Même quand la fiche, forgée elle aussi, dit que la photo est à Régie.
    banc.ailleurs(&id, |f| {
        let fabrique = f.fabriques.get_mut(&Role::Couverture).unwrap();
        fabrique.chemin = "v0/photo.jpg".into();
        fabrique.empreintes.push(empreinte(b"ma photo"));
    });
    banc.relire();
    refusee("v0/photo.jpg", json!(null), version("ma photo"));
    refusee("v0/photo.jpg", version("image une"), version("ma photo"));
    refusee("v0/../../dehors-couverture.jpg", version("image une"), json!(null));
    refusee(LIEU, json!({ "empreinte": "../../../fiches/x", "element": null }), version("image une"));
}
