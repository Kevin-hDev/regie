//! Qui a écrit quoi : la marque d'une IA va dans l'historique et dans ce qu'elle écrit, et jamais sur ce que fait l'utilisateur.
use super::*;
use crate::auteur::{au_nom_de_l_ia, auteur};
use regie_formats::{Auteur, Chiffres, Reseau};

fn par(banc: &Banc) -> Auteur {
    let Reponse::Historique(entrees) = banc.agir(json!({ "type": "historique", "video": null })).unwrap() else { panic!("historique") };
    entrees[0].par
}

#[test]
fn la_marque_va_a_l_historique_a_la_reponse_et_au_releve() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.agir(json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.0, "texte": "Trop lent", "point": null })).unwrap();
    banc.agir(json!({ "type": "constater", "video": id, "le": "2026-01-05T17:00:00Z", "liens": { "tiktok": "" } })).unwrap();
    let retour = banc.fiche(&id).retours[0].id.clone();
    let repondre = |etat: &str, reponse: Option<&str>| banc.agir(json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": null, "etat": etat, "reponse": reponse })).unwrap();
    let noter = |releve: Option<&Id>, vues: u64| banc.agir(json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "releve": releve, "le": "2026-01-06T17:00:00Z", "chiffres": { "vues": vues } })).unwrap();
    assert_eq!(par(&banc), Auteur::Utilisateur);
    {
        let _ia = au_nom_de_l_ia(None);
        repondre("fait", Some("Accéléré"));
        noter(None, 10);
        assert_eq!(par(&banc), Auteur::Ia);
    }
    let fiche = banc.fiche(&id);
    let releve = &fiche.sorties[&Reseau::Tiktok].releves[0];
    assert_eq!((fiche.retours[0].reponse_par, fiche.retours[0].par, releve.par), (Auteur::Ia, Auteur::Utilisateur, Auteur::Ia));

    repondre("ouvert", None);
    assert_eq!((banc.fiche(&id).retours[0].reponse_par, par(&banc)), (Auteur::Ia, Auteur::Utilisateur), "la réponse n'a pas changé de main");
    repondre("fait", Some("Non, coupé"));
    noter(Some(&releve.id), 12);
    let fiche = banc.fiche(&id);
    let corrige = &fiche.sorties[&Reseau::Tiktok].releves[0];
    assert_eq!((fiche.retours[0].reponse_par, corrige.par, corrige.chiffres), (Auteur::Utilisateur, Auteur::Utilisateur, Chiffres { vues: Some(12), ..Default::default() }));
}

#[test]
fn un_retour_recrit_par_une_ia_porte_sa_marque() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.retour(&id, "Trop lent").unwrap();
    let retour = banc.fiche(&id).retours[0].id.clone();
    let recrire = |texte: &str| {
        banc.ok(json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": texte, "etat": null, "reponse": null }));
        banc.fiche(&id).retours[0].par
    };
    let de_l_ia = |texte: &str| {
        let _ia = au_nom_de_l_ia(None);
        recrire(texte)
    };
    assert_eq!([de_l_ia("Trop lent"), de_l_ia("Trop vite"), recrire("Trop vite"), recrire("Trop lent")], [Auteur::Utilisateur, Auteur::Ia, Auteur::Ia, Auteur::Utilisateur]);
}

#[test]
fn la_marque_ne_sort_ni_du_fil_ni_de_la_demande_meme_apres_une_panique() {
    let rate = std::panic::catch_unwind(|| {
        let _ia = au_nom_de_l_ia(None);
        assert_eq!(std::thread::spawn(auteur).join().unwrap(), Auteur::Utilisateur);
        std::panic::resume_unwind(Box::new(auteur()));
    });
    assert_eq!(rate.unwrap_err().downcast_ref(), Some(&Auteur::Ia));
    assert_eq!(auteur(), Auteur::Utilisateur);
}

fn legende(banc: &Banc, id: &Id, texte: &str) {
    banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": texte }));
}

#[test]
fn deux_auteurs_dans_la_meme_minute_font_deux_actions() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.poser("videos/v0/script.txt", "de lui", 0);
    let ecrire = |contenu: &str| {
        let Reponse::LireTexte(lu) = banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" })) else { unreachable!() };
        banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": contenu, "empreinte": lu.empreinte }));
    };
    legende(&banc, &id, "de lui");
    {
        let _ia = au_nom_de_l_ia(None);
        legende(&banc, &id, "de l'IA");
    }
    legende(&banc, &id, "de lui encore");
    ecrire("de lui, une fois");
    {
        let _ia = au_nom_de_l_ia(None);
        ecrire("de l'IA");
    }
    ecrire("de lui encore");
    let auteurs: Vec<Auteur> = historique::actions(&banc, Some(&id)).into_iter().map(|a| a.par).collect();
    let (lui, ia) = (Auteur::Utilisateur, Auteur::Ia);
    assert_eq!(auteurs, [lui, ia, lui, lui, ia, lui]);
}

#[test]
fn une_ia_qui_passe_sur_treize_videos_laisse_a_l_utilisateur_son_historique() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(27);
    let (les_siennes, celles_de_l_ia) = ids.split_at(13);
    les_siennes.iter().for_each(|id| legende(&banc, id, "de lui"));
    {
        let _ia = au_nom_de_l_ia(None);
        celles_de_l_ia.iter().for_each(|id| legende(&banc, id, "de l'IA"));
    }
    let gardees = |ids: &[Id]| ids.iter().map(|id| historique::actions(&banc, Some(id)).len()).collect::<Vec<_>>();
    assert_eq!(gardees(les_siennes), [[0].as_slice(), &[1; 12]].concat());
    assert_eq!(gardees(celles_de_l_ia), [[0, 0].as_slice(), &[1; 12]].concat(), "celles d'une IA sont bornées aussi");
    assert_eq!(historique::actions(&banc, None).iter().filter(|a| a.par == Auteur::Utilisateur && a.video.is_some()).count(), 12);
}
