//! Critère 1 : choisir et régler la musique, geste par geste. Chacun s'annule, se rétablit, et dit ce qui a changé.
use super::bibliotheque::changer;
use super::historique::{actions, basculer, nu};
use super::*;
use regie_formats::{ChoixMusique, CodeErreur, Evenement, Licence, LicenceNotee, Musique, MusiqueVue, Rayon, VersionCc};

pub(super) fn partie(id: &str, morceau: &str) -> Value {
    json!({ "id": id, "morceau": morceau, "debut_s": 0.0, "depart_s": 0.0, "duree_s": null, "vitesse": 1.0, "garder_hauteur": true, "volume": -19.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0 })
}

pub(super) fn piste(id: &str, parties: Vec<Value>) -> Value {
    json!({ "id": id, "coupee": false, "parties": parties })
}

/// La même valeur, avec ces champs-là changés.
pub(super) fn avec(mut valeur: Value, champs: Value) -> Value {
    champs.as_object().unwrap().iter().for_each(|(cle, neuf)| valeur[cle] = neuf.clone());
    valeur
}

impl Banc {
    pub(super) fn regler(&self, video: &Id, geste: &str, pistes: Value) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "changer_musique", "video": video, "pistes": pistes, "geste": geste }))
    }

    pub(super) fn decider(&self, video: &Id, choix: &str, deja: &[&str]) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "choisir_musique", "video": video, "choix": choix, "deja": deja }))
    }
}

fn pret() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    ["calme", "vif"].iter().for_each(|son| drop(changer(&banc, son, |_| {}).unwrap()));
    changer(&banc, "photo", |e| e.rayon = Rayon::Image).unwrap();
    (banc, id)
}

/// Comme depuis un autre ordinateur : la bibliothèque refuserait de retirer un morceau qui sert.
pub(super) fn retirer(banc: &Banc, son: &str) {
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    inscrire(atelier, Entree::nouvelle("Retiré", None, Vec::new()), vec![Changement::Element(Id::try_from(son.to_owned()).unwrap(), None)]).unwrap();
}

#[test]
fn chaque_geste_dit_ce_qui_a_change_s_annule_et_se_retablit() {
    let (banc, id) = pret();
    let recu = banc.ecouter();
    let un = partie("a", "calme");
    let deux = avec(partie("b", "vif"), json!({ "debut_s": 4.0, "duree_s": 2.0 }));
    let seule = |partie: &Value| json!([piste("p", vec![partie.clone()])]);
    let fort = avec(un.clone(), json!({ "volume": -16.0 }));
    let courbe = avec(un.clone(), json!({ "volume": [{ "t": 0.0, "db": -19.0 }, { "t": 1.5, "db": -30.0 }] }));
    let vite = avec(fort.clone(), json!({ "vitesse": 1.15 }));
    let grave = avec(vite.clone(), json!({ "garder_hauteur": false }));
    let court = avec(grave.clone(), json!({ "duree_s": 8.0 }));
    let long = avec(court.clone(), json!({ "duree_s": 9.0 }));
    let fondu = avec(long.clone(), json!({ "fondu_fin_s": 1.5 }));
    let plus_tard = avec(fondu.clone(), json!({ "debut_s": 2.0 }));
    let moities = |a: Value, b: Value| json!([piste("p", vec![a, b])]);
    let gauche = avec(plus_tard.clone(), json!({ "duree_s": 3.0 }));
    let droite = avec(plus_tard.clone(), json!({ "id": "c", "debut_s": 5.0, "depart_s": 3.45, "duree_s": 6.0 }));
    let etapes = [
        ("ajouter", seule(&un), "Morceau ajouté"),
        ("volume", seule(&fort), "Volume −19 → −16 dB"),
        ("volume", seule(&courbe), "Courbe de volume changée"),
        ("volume", seule(&fort), "Courbe de volume changée"),
        // Raccourci par la vitesse : c'est elle que l'utilisateur a changée.
        ("vitesse", seule(&vite), "Vitesse ×1 → ×1,15"),
        ("hauteur", seule(&grave), "Hauteur qui suit la vitesse"),
        ("raccourcir", seule(&court), "Morceau raccourci"),
        ("raccourcir", seule(&long), "Morceau allongé"),
        ("fondu", seule(&fondu), "Fondu de fin 0 → 1,5 s"),
        ("deplacer", seule(&plus_tard), "Morceau déplacé"),
        ("couper", moities(gauche.clone(), droite.clone()), "Morceau coupé en deux"),
        ("ajouter", json!([piste("p", vec![gauche.clone(), droite.clone()]), piste("q", vec![deux.clone()])]), "Morceau ajouté"),
        ("silence", json!([piste("p", vec![gauche.clone(), droite.clone()]), avec(piste("q", vec![deux.clone()]), json!({ "coupee": true }))]), "Piste coupée"),
        ("silence", json!([piste("p", vec![gauche.clone(), droite.clone()]), piste("q", vec![deux.clone()])]), "Piste rallumée"),
        // Le geste annoncé n'est pas celui qu'on voit : c'est ce qui a changé qui se dit.
        ("volume", json!([piste("p", vec![gauche.clone(), droite]), piste("q", vec![avec(deux.clone(), json!({ "debut_s": 5.0 }))])]), "Morceau déplacé"),
        ("retirer", json!([piste("p", vec![gauche.clone()])]), "2 morceaux retirés"),
        ("remplacer", json!([piste("p", vec![avec(gauche.clone(), json!({ "morceau": "vif" }))])]), "Morceau remplacé"),
        ("reprendre", json!([piste("p", vec![avec(gauche, json!({ "morceau": "vif", "volume": -12.0, "fondu_debut_s": 1.0, "vitesse": 1.0 }))])]), "Réglages repris d'une autre vidéo"),
        ("retirer", json!([]), "Toute la musique effacée"),
    ];
    let mut etats = vec![nu(&banc, &id)];
    for (geste, pistes, nom) in &etapes {
        banc.regler(&id, geste, pistes.clone()).unwrap();
        assert_eq!(actions(&banc, Some(&id))[0].quoi, *nom);
        assert!(matches!(recu.try_iter().last(), Some(Evenement::Videos { .. })));
        let ecrite = banc.fiche(&id);
        assert_eq!(ecrite.musique.choix, if pistes == &json!([]) { ChoixMusique::AChoisir } else { ChoixMusique::Ici });
        // Le même état, une seconde fois : rien ne s'écrit ni ne s'inscrit.
        let nombre = actions(&banc, Some(&id)).len();
        assert!(matches!(banc.regler(&id, geste, pistes.clone()), Ok(Reponse::ChangerMusique(fait)) if fait.action.is_none()));
        assert_eq!((banc.fiche(&id), actions(&banc, Some(&id)).len()), (ecrite, nombre));
        etats.push(nu(&banc, &id));
    }
    assert_eq!(actions(&banc, Some(&id)).len(), etapes.len());
    for etat in etats.iter().rev().skip(1) {
        basculer(&banc, "annuler");
        assert_eq!(nu(&banc, &id), *etat);
    }
    for etat in &etats[1..] {
        basculer(&banc, "retablir");
        assert_eq!(nu(&banc, &id), *etat);
    }
}

#[test]
fn changer_d_avis_garde_les_pistes_et_une_video_qui_a_sa_musique_n_en_recoit_pas_d_autre() {
    let (banc, id) = pret();
    let pistes = json!([piste("p", vec![partie("a", "calme")])]);
    // Rien à poser : « ici » ne voudrait rien dire.
    assert_eq!(code(banc.decider(&id, "ici", &[])), CodeErreur::DemandeInvalide);
    banc.regler(&id, "ajouter", pistes.clone()).unwrap();
    let pistes_notees = banc.fiche(&id).musique.pistes;
    let mut noms = Vec::new();
    for (choix, deja) in [("sans", &[][..]), ("deja_dedans", &["vif"]), ("deja_dedans", &[]), ("ici", &[]), ("a_choisir", &[]), ("deja_dedans", &[])] {
        banc.decider(&id, choix, deja).unwrap();
        assert!(matches!(banc.decider(&id, choix, deja), Ok(Reponse::ChoisirMusique(fait)) if fait.action.is_none()));
        assert_eq!(banc.fiche(&id).musique.pistes, pistes_notees);
        noms.push(actions(&banc, Some(&id))[0].quoi.clone());
    }
    assert_eq!(noms, ["Vidéo sans musique", "Musique déjà dans la vidéo", "Morceaux déjà dans la vidéo changés", "Musique posée par Régie", "Musique à choisir", "Musique déjà dans la vidéo"]);
    let avant = nu(&banc, &id);
    assert_eq!(code(banc.regler(&id, "ajouter", pistes.clone())), CodeErreur::DemandeInvalide);
    assert_eq!(nu(&banc, &id), avant);
    // Revenue à « sans », la même musique renvoyée la choisit de nouveau.
    banc.decider(&id, "sans", &[]).unwrap();
    banc.regler(&id, "ajouter", pistes).unwrap();
    assert_eq!((banc.fiche(&id).musique.choix, actions(&banc, Some(&id))[0].quoi.as_str()), (ChoixMusique::Ici, "Musique posée par Régie"));
}

#[test]
fn seul_un_morceau_qu_on_vient_d_ajouter_doit_etre_dans_la_bibliotheque() {
    let (banc, id) = pret();
    let pistes = |volume: f64, autre: &str| json!([piste("p", vec![avec(partie("a", "calme"), json!({ "volume": volume }))]), piste("q", vec![partie("b", autre)])]);
    assert_eq!(code(banc.regler(&id, "ajouter", pistes(-19.0, "inconnu"))), CodeErreur::Introuvable);
    // Une image est bien dans la bibliothèque, mais ne s'écoute pas.
    assert_eq!(code(banc.regler(&id, "ajouter", pistes(-19.0, "photo"))), CodeErreur::DemandeInvalide);
    assert_eq!(code(banc.decider(&id, "deja_dedans", &["inconnu"])), CodeErreur::Introuvable);
    assert_eq!(banc.fiche(&id).musique, Musique::default());
    banc.regler(&id, "ajouter", pistes(-19.0, "vif")).unwrap();
    retirer(&banc, "vif");
    // Retiré de la bibliothèque depuis : il n'empêche pas de régler l'autre, mais ne se rajoute pas.
    banc.regler(&id, "volume", pistes(-12.0, "vif")).unwrap();
    banc.regler(&id, "retirer", json!([piste("p", vec![partie("a", "calme")])])).unwrap();
    assert_eq!(code(banc.regler(&id, "ajouter", pistes(-19.0, "vif"))), CodeErreur::Introuvable);
}

/// Critère 7 : ce qu'il faut citer se lit sur la vidéo ouverte, et suit la bibliothèque sans qu'on touche à la vidéo.
#[test]
fn la_video_ouverte_dit_ses_morceaux_leurs_credits_et_ceux_qui_sont_partis() {
    let (banc, id) = pret();
    let vue = || -> MusiqueVue {
        let Reponse::Video(d) = banc.ok(json!({ "type": "video", "video": id })) else { unreachable!() };
        d.musique
    };
    let ids = |vue: &MusiqueVue| vue.morceaux.iter().map(|m| m.id.to_string()).collect::<Vec<_>>();
    assert_eq!((ids(&vue()).len(), vue().retires.len(), vue().credits.len()), (0, 0, 0));
    // Deux fois le même morceau, et un autre dont rien n'est à citer.
    banc.regler(&id, "ajouter", json!([piste("p", vec![partie("a", "calme")]), piste("q", vec![partie("b", "calme"), avec(partie("c", "vif"), json!({ "debut_s": 9.0 }))])])).unwrap();
    changer(&banc, "calme", |e| {
        (e.titre, e.auteur, e.lien) = ("Le lac".into(), "Une autrice".into(), "https://exemple.test/lac".into());
        e.licence = Some(LicenceNotee { licence: Licence::CcBy, version_cc: VersionCc::Quatre, precision: String::new(), fin: None });
    }).unwrap();
    let ouverte = vue();
    assert_eq!((ids(&ouverte), ouverte.morceaux[0].titre.as_str(), ouverte.morceaux[0].videos), (vec!["calme".to_owned(), "vif".into()], "Le lac", 1));
    assert_eq!(ouverte.credits, ["« Le lac » de Une autrice (https://exemple.test/lac), licence CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/deed.fr), modifié"]);
    // Deux morceaux au même crédit ne le disent qu'une fois.
    ["calme", "vif"].iter().for_each(|son| drop(changer(&banc, son, |e| e.credit = "Merci à elle".into()).unwrap()));
    assert_eq!(vue().credits, ["Merci à elle"]);
    retirer(&banc, "vif");
    let ouverte = vue();
    assert_eq!((ids(&ouverte), ouverte.retires.iter().map(Id::to_string).collect::<Vec<_>>()), (vec!["calme".to_owned()], vec!["vif".to_owned()]));
    // Ajoutée dans l'application du réseau : Régie n'a rien à citer.
    banc.decider(&id, "dans_le_reseau", &[]).unwrap();
    assert_eq!((ids(&vue()).len(), vue().retires.len(), vue().credits.len()), (0, 0, 0));
}
