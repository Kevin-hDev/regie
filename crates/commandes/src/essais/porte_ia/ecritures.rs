//! Les huit écritures : à qui elles sont, comment elles s'annulent, et où elles s'arrêtent.
use super::*;
use regie_formats::bornes::IA_ECRITURES_HEURE;
use regie_formats::{ActionPassee, Auteur, CodeErreur, EtatRetour, Reseau, Role};

/// Un retour ouvert, un script désigné, et la vidéo en ligne sur TikTok.
pub(super) fn pret() -> (Porte, Id, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(2).remove(0);
    banc.poser("videos/v0/script.txt", "avant", 1);
    banc.poser("videos/v0/film-2.mp4", "film", 1);
    banc.poser("videos/v0/notes.txt", "à moi", 1);
    banc.ok(json!({ "type": "designer", "video": id, "role": "script", "chemin": "v0/script.txt" }));
    banc.ok(json!({ "type": "constater", "video": id, "le": "2026-01-05T17:00:00Z", "liens": { "tiktok": "" } }));
    banc.retour(&id, "Trop lent").unwrap();
    let retour = banc.fiche(&id).retours[0].id.clone();
    (Porte::ouverte(banc), id, retour)
}

fn sans_script() -> (Porte, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    (Porte::ouverte(banc), id)
}

pub(super) fn ecrire(porte: &Porte, id: &Id, chemin: &str, contenu: &str) -> Value {
    let empreinte = porte.lire(json!({ "type": "lire_texte", "video": id, "chemin": chemin }))["empreinte"].clone();
    json!({ "type": "ecrire_script", "video": id, "chemin": chemin, "contenu": contenu, "empreinte": empreinte })
}

pub(super) fn legende(id: &Id, texte: &str) -> Value {
    json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": texte })
}

fn note(phrase: &str) -> Value {
    json!({ "genre": "idee", "phrase": phrase, "notes": "", "etiquettes": [], "lien": "" })
}

pub(super) fn idee(phrase: &str) -> Value {
    json!({ "type": "noter_idee", "note": note(phrase) })
}

pub(super) fn script(porte: &Porte) -> String {
    fs::read_to_string(porte.chemin("videos/v0/script.txt")).unwrap()
}

/// Ce que l'utilisateur voit de l'atelier. Une fiche annulée garde son numéro de révision : seul le contenu compte.
fn contenu(porte: &Porte, id: &Id) -> Value {
    let mut fiche = serde_json::to_value(porte.fiche(id)).unwrap();
    for cle in ["revision", "modifiee_le"] {
        fiche.as_object_mut().unwrap().remove(cle);
    }
    let Reponse::Idees(idees) = porte.ok(json!({ "type": "idees" })) else { unreachable!() };
    let Reponse::Videos(videos) = porte.ok(json!({ "type": "videos" })) else { unreachable!() };
    json!([fiche, idees, script(porte), videos.iter().map(|v| &v.id).collect::<Vec<_>>()])
}

#[test]
fn les_huit_ecritures_sont_marquees_annoncees_et_s_annulent() {
    let (porte, id, retour) = pret();
    let demandes = [
        json!({ "type": "creer_video", "titre": "Le pain" }),
        json!({ "type": "changer_etape", "video": id, "etape": "Finition" }),
        json!({ "type": "repondre_retour", "video": id, "retour": retour, "reponse": "Accéléré", "fait": true }),
        idee("Le lac"),
        ecrire(&porte, &id, "v0/script.txt", "après"),
        legende(&id, "Enfin"),
        json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "le": "2026-01-06T17:00:00Z", "chiffres": { "vues": 10 } }),
        json!({ "type": "montrer_version", "video": id, "chemin": "v0/film-2.mp4" }),
    ];
    for demande in demandes {
        let avant = contenu(&porte, &id);
        porte.annonces.lock().unwrap().clear();
        let rendu = porte.lire(demande.clone());
        let passee = porte.historique().remove(0);
        assert_eq!((passee.par, passee.annulable), (Auteur::Ia, true), "{demande}");
        assert_eq!((&rendu["fait"], &rendu["quoi"]), (&json!(true), &json!(passee.quoi)), "{demande}");
        let annonce = Evenement::ParIa { quoi: passee.quoi.clone(), video: passee.video.clone(), action: passee.id.clone() };
        assert!(porte.annonces.lock().unwrap().contains(&annonce), "{demande}");
        assert_ne!(contenu(&porte, &id), avant, "{demande}");
        porte.ok(json!({ "type": "annuler", "action": passee.id }));
        assert_eq!(contenu(&porte, &id), avant, "{demande}");
    }
    let nouvelle = porte.lire(idee("Encore"))["idee"].clone();
    assert_eq!(porte.lire(json!({ "type": "lire_idees" }))["idees"][0]["idee"], nouvelle);
}

/// Quatre-vingts gestes mêlés : aucun ne change de main.
#[test]
fn ce_que_l_utilisateur_fait_au_meme_moment_reste_a_lui() {
    let (porte, _, _) = pret();
    let sienne = |phrase: String| json!({ "type": "ecrire_idee", "idee": null, "note": note(&phrase) });
    std::thread::scope(|fils| {
        fils.spawn(|| for i in 0..40 { porte.lire(idee(&format!("ia {i}"))); });
        fils.spawn(|| for i in 0..40 { porte.ok(sienne(format!("lui {i}"))); });
    });
    let passees = porte.historique();
    let de = |par: Auteur| passees.iter().filter(|a: &&ActionPassee| a.par == par && a.video.is_none() && a.quoi != "Source d'essai").count();
    assert_eq!(de(Auteur::Ia), 40);
    assert!(de(Auteur::Utilisateur) >= 40, "{passees:?}");
}

#[test]
fn la_soixante_et_unieme_ecriture_attend_et_l_historique_de_l_utilisateur_reste() {
    let (porte, id, _) = pret();
    let siennes = || porte.historique().into_iter().filter(|a| a.par == Auteur::Utilisateur).map(|a| a.id).collect::<Vec<_>>();
    let avant = siennes();
    assert!(!avant.is_empty());
    // Ni une écriture refusée ni une qui ne change rien ne prend de place.
    porte.refus(json!({ "type": "montrer_version", "video": id, "chemin": "v0/absent.mp4" }));
    porte.lire(legende(&id, "la même"));
    assert_eq!(porte.lire(legende(&id, "la même")), json!({ "fait": false }));
    for i in 1..IA_ECRITURES_HEURE {
        porte.lire(idee(&format!("idée {i}")));
    }
    let refus = porte.refus(idee("de trop"));
    assert!(refus.contains("60") && refus.contains("heure"), "{refus}");
    // Refermer puis rouvrir n'en rend pas soixante.
    porte.basculer(false);
    porte.basculer(true);
    assert_eq!(porte.refus(legende(&id, "de trop")), refus);
    assert_eq!(porte.fiche(&id).legendes[&Reseau::Tiktok], "la même");
    porte.lire(json!({ "type": "lire_idees" }));
    assert_eq!(siennes(), avant);
    porte.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": "la sienne" }));
}

#[test]
fn un_retour_se_dit_fait_mais_jamais_clos_ni_rouvert() {
    let (porte, id, retour) = pret();
    let repondre = |reponse: &str, fait: bool| porte.lire(json!({ "type": "repondre_retour", "video": id, "retour": retour, "reponse": reponse, "fait": fait }));
    repondre("Je regarde", false);
    assert_eq!(porte.fiche(&id).retours[0].etat, EtatRetour::Ouvert);
    repondre("Accéléré", true);
    assert_eq!(porte.fiche(&id).retours[0].etat, EtatRetour::Fait);
    porte.ok(json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": null, "etat": "clos", "reponse": null }));
    repondre("Encore un mot", true);
    let vu = porte.fiche(&id).retours.remove(0);
    assert_eq!((vu.etat, vu.reponse.as_deref(), vu.reponse_par), (EtatRetour::Clos, Some("Encore un mot"), Auteur::Ia));
    assert_eq!((vu.texte.as_str(), vu.par), ("Trop lent", Auteur::Utilisateur));
}

#[test]
fn seuls_le_script_et_la_legende_se_recrivent_et_jamais_par_dessus_un_changement() {
    let (porte, id, _) = pret();
    assert!(porte.refus(ecrire(&porte, &id, "v0/notes.txt", "pris")).contains("script ou la légende"));
    assert_eq!(fs::read_to_string(porte.chemin("videos/v0/notes.txt")).unwrap(), "à moi");
    assert!(porte.refus(json!({ "type": "ecrire_script", "video": id, "chemin": "v0/script.txt", "contenu": "sans lire" })).contains("lire_texte"));
    let prete = ecrire(&porte, &id, "v0/script.txt", "par-dessus");
    fs::write(porte.chemin("videos/v0/script.txt"), "réécrit par l'utilisateur").unwrap();
    assert!(porte.refus(prete).contains("changé entre-temps"));
    assert_eq!(script(&porte), "réécrit par l'utilisateur");
    assert!(porte.refus(json!({ "type": "ecrire_script", "video": id, "contenu": "un second" })).contains("déjà un script"));
}

#[test]
fn le_premier_script_nait_ecrit_et_designe() {
    let (porte, id) = sans_script();
    let demande = json!({ "type": "ecrire_script", "video": id, "contenu": "Il était une fois" });
    let rendu = porte.lire(demande.clone());
    assert_eq!((&rendu["fait"], &rendu["chemin"]), (&json!(true), &json!("v0/script.txt")));
    assert_eq!(script(&porte), "Il était une fois");
    assert_eq!(porte.fiche(&id).pieces[&Role::Script].chemin, "v0/script.txt");
    assert!(porte.historique().iter().take(2).all(|a| a.par == Auteur::Ia));
    // Le fichier est là, mais l'utilisateur ne veut plus qu'il soit le script : ce n'est pas à une IA de le reprendre.
    porte.ok(json!({ "type": "designer", "video": id, "role": "script", "chemin": null }));
    assert!(porte.refus(demande).contains("script.txt"));
    assert_eq!(script(&porte), "Il était une fois");
}

#[test]
fn un_premier_script_qui_ne_s_ecrit_pas_ne_laisse_pas_de_fichier_vide() {
    let (porte, id) = sans_script();
    let (textes, fichier) = (porte.chemin("Regie/Données de Régie/textes"), porte.chemin("videos/v0/script.txt"));
    porte.regie.ecouter(Box::new(move |_| {
        // Dès que le fichier vide est créé, l'endroit où ses versions se gardent se bouche.
        if fichier.exists() && !textes.exists() {
            fs::write(&textes, "bouché").unwrap();
        }
    }));
    porte.refus(json!({ "type": "ecrire_script", "video": id, "contenu": "Il était une fois" }));
    assert!(porte.chemin("Regie/Données de Régie/textes").is_file(), "l'échec a bien eu lieu après la création");
    assert!(!porte.chemin("videos/v0/script.txt").exists());
    assert_eq!(porte.fiche(&id).pieces.get(&Role::Script), None);
}

#[test]
fn une_action_de_l_ia_ne_s_annule_plus_une_fois_que_l_utilisateur_a_ecrit_derriere() {
    let (porte, id, _) = pret();
    porte.lire(legende(&id, "de l'IA"));
    let passee = porte.historique().remove(0).id;
    porte.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": "de lui" }));
    assert_eq!(porte.agir(json!({ "type": "annuler", "action": passee })).unwrap_err().code, CodeErreur::ChangeAilleurs);
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(porte.fiche(&id).legendes[&Reseau::Tiktok], "de l'IA");
}
