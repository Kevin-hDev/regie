//! La légende de chaque réseau : écrite, vidée, annulée, et cent frappes en une seule action.
use super::*;
use crate::ecriture::coupure;
use crate::horloge::AVANCE_MS;
use regie_formats::{Evenement, Fait, Reseau};

fn ecrire(banc: &Banc, id: &Id, reseau: &str, texte: &str) -> Result<Fait, Erreur> {
    banc.agir(json!({ "type": "ecrire_legende", "video": id, "reseau": reseau, "texte": texte })).map(|reponse| match reponse {
        Reponse::EcrireLegende(fait) => fait,
        autre => unreachable!("{autre:?}"),
    })
}

/// Celles qui ne sont pas annulées.
fn actions(banc: &Banc) -> Vec<regie_formats::ActionPassee> {
    let Reponse::Historique(liste) = banc.ok(json!({ "type": "historique" })) else { unreachable!() };
    liste.into_iter().filter(|a| !a.annulee && a.quoi.starts_with("Légende")).collect()
}

fn legende(banc: &Banc, id: &Id, reseau: Reseau) -> Option<String> {
    banc.fiche(id).legendes.get(&reseau).cloned()
}

fn annuler(banc: &Banc) {
    banc.ok(json!({ "type": "annuler", "action": null }));
}

#[test]
fn une_legende_s_ecrit_se_vide_et_s_annule() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let annonces = banc.ecouter();
    let fait = ecrire(&banc, &id, "tiktok", "Une légende\nà deux lignes ").unwrap();
    assert_eq!(annonces.try_recv(), Ok(Evenement::Videos { videos: None }));
    assert_eq!(legende(&banc, &id, Reseau::Tiktok).as_deref(), Some("Une légende\nà deux lignes "));
    let [passee] = &actions(&banc)[..] else { unreachable!() };
    assert_eq!((passee.quoi.as_str(), passee.annulable, Some(&passee.id), passee.video.as_ref()), ("Légende TikTok changée", true, fait.action.as_ref(), Some(&id)));

    // Le même texte : rien à faire, rien à annuler, rien à annoncer.
    assert_eq!(ecrire(&banc, &id, "tiktok", "Une légende\nà deux lignes ").unwrap().action, None);
    assert_eq!(ecrire(&banc, &id, "youtube", " ").unwrap().action, None);
    assert!(annonces.try_recv().is_err());

    // Vide : ce réseau reprend la légende commune. Une minute n'est pas passée, mais l'appli a redémarré : la suite se reconnaît.
    banc.relancer();
    ecrire(&banc, &id, "tiktok", " \n").unwrap();
    assert!(!banc.fiche(&id).legendes.contains_key(&Reseau::Tiktok));
    ecrire(&banc, &id, "tiktok", "Retour").unwrap();
    assert_eq!(actions(&banc).len(), 1);
    annuler(&banc);
    assert_eq!((legende(&banc, &id, Reseau::Tiktok), actions(&banc).len()), (None, 0));
}

#[test]
fn cent_frappes_font_une_action_par_reseau_et_par_video() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(2);
    let frappes = |id: &Id, reseau: &str, nombre: usize| (1..=nombre).for_each(|n| ecrire(&banc, id, reseau, &"a".repeat(n)).map(|_| ()).unwrap());
    frappes(&ids[0], "tiktok", 100);
    assert_eq!(actions(&banc).len(), 1);
    frappes(&ids[0], "x", 5);
    frappes(&ids[1], "x", 5);
    let quoi: Vec<_> = actions(&banc).into_iter().map(|a| (a.quoi, a.video, a.annulable)).collect();
    let [un, deux] = &ids[..] else { unreachable!() };
    // Celle de TikTok attend que la suivante sur la même vidéo soit défaite.
    let attendu = |quoi: &str, id: &Id, annulable: bool| (quoi.to_owned(), Some(id.clone()), annulable);
    assert_eq!(quoi, [attendu("Légende X changée", deux, true), attendu("Légende X changée", un, true), attendu("Légende TikTok changée", un, false)]);
    // Chacune rend le texte d'avant la première frappe.
    annuler(&banc);
    assert_eq!((legende(&banc, deux, Reseau::X), legende(&banc, un, Reseau::X)), (None, Some("a".repeat(5))));
    annuler(&banc);
    assert_eq!((legende(&banc, un, Reseau::X), legende(&banc, un, Reseau::Tiktok)), (None, Some("a".repeat(100))));
    annuler(&banc);
    assert_eq!(legende(&banc, un, Reseau::Tiktok), None);

    // Un autre geste au milieu : la suite est une autre action, sinon on annulerait par-dessus lui.
    ecrire(&banc, un, "tiktok", "b").unwrap();
    banc.ok(json!({ "type": "renommer", "video": un, "titre": "Neuf" }));
    ecrire(&banc, un, "tiktok", "bc").unwrap();
    assert_eq!(actions(&banc).len(), 2);
    annuler(&banc);
    assert_eq!((legende(&banc, un, Reseau::Tiktok).as_deref(), banc.fiche(un).titre.as_str()), (Some("b"), "Neuf"));
}

#[test]
fn passe_une_minute_ou_changee_ailleurs_la_suite_est_une_autre_action() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    ecrire(&banc, &id, "instagram", "a").unwrap();
    AVANCE_MS.set(59_000);
    ecrire(&banc, &id, "instagram", "ab").unwrap();
    assert_eq!(actions(&banc).len(), 1);
    // La minute se compte depuis la première frappe : sinon une heure d'écriture s'annulerait d'un seul coup.
    AVANCE_MS.set(61_000);
    ecrire(&banc, &id, "instagram", "abc").unwrap();
    assert_eq!(actions(&banc).len(), 2);

    // Un autre ordinateur a changé le titre : son changement reste, et ne passe pas pour une frappe.
    let mut fiche = banc.fiche(&id);
    fiche.titre = "D'ailleurs".into();
    fs::write(banc.fichier_fiche(&id), serde_json::to_vec(&fiche).unwrap()).unwrap();
    ecrire(&banc, &id, "instagram", "abcd").unwrap();
    assert_eq!((banc.fiche(&id).titre.as_str(), legende(&banc, &id, Reseau::Instagram).as_deref(), actions(&banc).len()), ("D'ailleurs", Some("abcd"), 3));
    annuler(&banc);
    assert_eq!((banc.fiche(&id).titre.as_str(), legende(&banc, &id, Reseau::Instagram).as_deref()), ("D'ailleurs", Some("abc")));
}

/// Coupée à chaque pas : la légende est l'ancienne ou la nouvelle, jamais une autre, l'action s'annule toujours, et la suite passe.
#[test]
fn une_frappe_coupee_ou_ratee_ne_perd_rien() {
    for pas in 0..12 {
        let mut banc = Banc::pret();
        let id = banc.poser_fiches(1).remove(0);
        ecrire(&banc, &id, "tiktok", "a").unwrap();
        coupure::apres(Some(pas));
        let rate = ecrire(&banc, &id, "tiktok", "ab").is_err();
        coupure::apres(None);
        banc.relancer();
        let lue = legende(&banc, &id, Reseau::Tiktok).unwrap();
        assert!(lue == "ab" || (rate && lue == "a"), "pas {pas} : {lue}");
        assert!(actions(&banc)[0].annulable, "pas {pas}");
        ecrire(&banc, &id, "tiktok", "abc").unwrap();
        assert_eq!((legende(&banc, &id, Reseau::Tiktok).as_deref(), actions(&banc).len()), (Some("abc"), 1), "pas {pas}");
        annuler(&banc);
        assert_eq!(legende(&banc, &id, Reseau::Tiktok), None, "pas {pas}");
    }
}

/// Tapée puis effacée, ou retapée comme avant : rien n'a changé, donc rien à annuler. Annuler prend le vrai changement d'avant.
#[test]
fn revenue_a_son_etat_d_avant_elle_ne_laisse_pas_d_action() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let titre = banc.fiche(&id).titre;
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Le vrai titre" }));
    assert!(ecrire(&banc, &id, "tiktok", "a").unwrap().action.is_some());
    assert_eq!(ecrire(&banc, &id, "tiktok", "").unwrap(), Fait { action: None });
    assert_eq!((legende(&banc, &id, Reseau::Tiktok), actions(&banc).len()), (None, 0));
    // La frappe suivante est une nouvelle action, qui s'annule et se rétablit.
    ecrire(&banc, &id, "tiktok", "b").unwrap();
    annuler(&banc);
    assert_eq!((legende(&banc, &id, Reseau::Tiktok), banc.fiche(&id).titre.as_str()), (None, "Le vrai titre"));
    annuler(&banc);
    assert_eq!(banc.fiche(&id).titre, titre);
}

/// Un refus n'est pas une coupure : l'action d'avant décrit toujours la légende restée là.
#[test]
fn une_frappe_refusee_laisse_la_precedente_annulable() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    ecrire(&banc, &id, "tiktok", "a").unwrap();
    // Un dossier à la place du fichier où l'écriture se note d'abord.
    let intention = fs::read_dir(banc.chemin("ordi")).unwrap().count();
    let atelier: Value = serde_json::from_slice(&fs::read(banc.chemin("Regie/Données de Régie/atelier.json")).unwrap()).unwrap();
    let obstacle = banc.chemin(&format!("ordi/intention-{}.json", atelier["id"].as_str().unwrap()));
    fs::create_dir_all(obstacle.join("plein")).unwrap();
    assert!(ecrire(&banc, &id, "tiktok", "ab").is_err());
    fs::remove_dir(obstacle.join("plein")).unwrap();
    fs::remove_dir(&obstacle).unwrap();
    assert_eq!(fs::read_dir(banc.chemin("ordi")).unwrap().count(), intention);
    assert_eq!((legende(&banc, &id, Reseau::Tiktok).as_deref(), actions(&banc)[0].annulable), (Some("a"), true));
}

#[test]
fn chaque_reseau_porte_son_nom_et_les_refus_se_disent() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    for reseau in ["tiktok", "instagram", "youtube", "facebook", "linkedin", "x", "autre"] {
        ecrire(&banc, &id, reseau, "é".repeat(5_000).as_str()).unwrap();
    }
    let noms: Vec<_> = actions(&banc).into_iter().rev().map(|a| a.quoi).collect();
    assert_eq!(noms, ["TikTok", "Instagram", "YouTube", "Facebook", "LinkedIn", "X", "pour un autre réseau"].map(|nom| format!("Légende {nom} changée")));
    assert_eq!(ecrire(&banc, &id, "tiktok", &"é".repeat(5_001)).unwrap_err().message, "Cette légende est trop longue : 5000 caractères au plus.");
    let inconnue = nouvel_id();
    assert_eq!(ecrire(&banc, &inconnue, "tiktok", "a").unwrap_err().code, regie_formats::CodeErreur::Introuvable);
}
