//! Une IA trompée par un texte piégé : ce qu'elle ne peut ni lire, ni montrer, ni faire perdre à l'utilisateur.
use super::ecritures::{ecrire, idee, legende, pret, script};
use super::*;
use crate::auteur::au_nom_de_l_ia;
use regie_formats::bornes::{ACTIONS_ANNULABLES, IA_VERSIONS_PAR_TEXTE};
use regie_formats::{Auteur, Role};

pub(super) fn textes_gardes(porte: &Porte) -> Vec<String> {
    let versions = walkdir::WalkDir::new(porte.chemin("Regie/Données de Régie/textes")).into_iter().flatten().filter(|e| e.file_type().is_file());
    versions.map(|e| fs::read_to_string(e.path()).unwrap()).collect()
}

#[test]
fn elle_ne_lit_et_ne_montre_que_les_fichiers_de_la_video() {
    let (porte, id, _) = pret();
    fs::create_dir_all(porte.chemin("videos/prive/sous")).unwrap();
    for (chemin, contenu) in [("prive/sous/journal.md", "secret"), ("racine.txt", "à part"), ("v1/autre.txt", "d'une autre"), ("v1/film-autre.mp4", "film")] {
        fs::write(porte.chemin(&format!("videos/{chemin}")), contenu).unwrap();
    }
    for chemin in ["prive/sous/journal.md", "racine.txt", "v1/autre.txt"] {
        let refus = porte.refus(json!({ "type": "lire_texte", "video": id, "chemin": chemin }));
        assert!(refus.contains("lire_video"), "{chemin} : {refus}");
    }
    let avant = porte.fiche(&id).pieces.get(&Role::Regarder).cloned();
    for chemin in ["v1/film-autre.mp4", "v0/notes.txt", "prive/sous/journal.md"] {
        porte.refus(json!({ "type": "montrer_version", "video": id, "chemin": chemin }));
        assert_eq!(porte.fiche(&id).pieces.get(&Role::Regarder).cloned(), avant, "{chemin}");
    }
    assert_eq!(porte.lire(json!({ "type": "lire_texte", "video": id, "chemin": "v0/notes.txt" }))["contenu"], "à moi");
}

/// Entre deux récritures du script, une légende : elles ne se suivent plus, et chacune garderait sa version.
#[test]
fn ses_recritures_ne_chassent_pas_le_texte_de_l_utilisateur() {
    let (porte, id, _) = pret();
    for i in 0..25 {
        porte.lire(ecrire(&porte, &id, "v0/script.txt", &format!("ia {i}")));
        porte.lire(legende(&id, &format!("légende {i}")));
    }
    assert!(textes_gardes(&porte).contains(&"avant".into()));
    while script(&porte) != "avant" {
        porte.ok(json!({ "type": "annuler", "action": null }));
    }
}

#[test]
fn deux_textes_qu_elle_alterne_ne_chassent_pas_celui_de_l_utilisateur() {
    let (porte, id, _) = pret();
    for texte in ["pendant", "avant"].repeat(12).into_iter().chain(["pendant", "après"]) {
        porte.lire(ecrire(&porte, &id, "v0/script.txt", texte));
    }
    let gardes = textes_gardes(&porte);
    assert!(gardes.len() <= IA_VERSIONS_PAR_TEXTE && gardes.contains(&"avant".into()), "{gardes:?}");
    // « après » prolonge le dernier « pendant », de la même minute. Chaque « Annuler » change le texte, jusqu'à celui de l'utilisateur.
    for attendu in ["avant", "pendant", "avant", "pendant", "avant", "pendant", "avant", "pendant", "avant"] {
        porte.ok(json!({ "type": "annuler", "action": null }));
        assert_eq!(script(&porte), attendu);
    }
}

/// Soixante écritures par heure retardent la perte sans l'empêcher : l'essai passe par-dessous.
#[test]
fn ses_actions_ne_chassent_pas_celles_de_l_utilisateur() {
    let (porte, id, retour) = pret();
    let siennes = || porte.historique().into_iter().filter(|a| a.par == Auteur::Utilisateur).map(|a| a.id).collect::<Vec<_>>();
    let avant = siennes();
    let gardees = |dossier: &str| fs::read_dir(porte.chemin(dossier)).unwrap().flatten().filter(|e| e.path().is_file()).count();
    let de_la_video = format!("Regie/Données de Régie/historique/{id}");
    let deja = gardees(&de_la_video);
    let au_nom_de_l_ia = |action: Value| {
        let _ia = au_nom_de_l_ia(None);
        porte.ok(action);
    };
    for i in 0..=ACTIONS_ANNULABLES {
        au_nom_de_l_ia(json!({ "type": "ecrire_idee", "idee": null, "note": idee(&format!("ia {i}"))["note"] }));
        au_nom_de_l_ia(json!({ "type": "modifier_retour", "video": id, "retour": retour, "texte": null, "etat": null, "reponse": format!("ia {i}") }));
    }
    assert_eq!(siennes(), avant);
    let idees = gardees("Regie/Données de Régie/historique");
    assert!((ACTIONS_ANNULABLES..ACTIONS_ANNULABLES + avant.len()).contains(&idees), "{idees}");
    // Une réponse récrite a les places de ce qui se perd.
    assert_eq!(gardees(&de_la_video), deja + ACTIONS_ANNULABLES + 1);
}

#[test]
fn une_idee_d_une_ia_laisse_retablir_ce_que_l_utilisateur_vient_d_annuler() {
    let (porte, _, _) = pret();
    porte.ok(json!({ "type": "ecrire_idee", "idee": null, "note": idee("la sienne")["note"] }));
    porte.ok(json!({ "type": "annuler", "action": null }));
    porte.lire(idee("de l'IA"));
    porte.ok(json!({ "type": "retablir", "action": null }));
    let idees = porte.lire(json!({ "type": "lire_idees" }))["idees"].to_string();
    assert!(idees.contains("la sienne") && idees.contains("de l'IA"), "{idees}");
}
