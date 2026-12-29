//! Jeter : chaque refus, et ce qui part vraiment. La corbeille d'ici est un dossier temporaire.
use super::menage::{contenu, creux, ou, piece, poser, retenir};
use super::*;
use crate::PanneCorbeille;
use regie_formats::{CodeErreur, Jetes, Role};

/// Un banc dont la corbeille est le dossier `corbeille`.
pub(super) fn banc() -> Banc {
    let Banc { dossier, regie } = Banc::pret();
    let corbeille = dunce::canonicalize(dossier.path()).unwrap().join("corbeille");
    fs::create_dir(&corbeille).unwrap();
    let regie = regie.avec_corbeille(Box::new(move |f| fs::rename(f, corbeille.join(f.file_name().unwrap())).map_err(|_| PanneCorbeille::Refusee)));
    Banc { dossier, regie }
}

fn cible(chemin: &str) -> Value {
    json!({ "type": "source", "source": "s", "chemin": chemin })
}

pub(super) fn jeter(banc: &Banc, chemins: &[&str]) -> Result<Jetes, Erreur> {
    match banc.agir(json!({ "type": "jeter", "fichiers": chemins.iter().map(|c| cible(c)).collect::<Vec<_>>() }))? {
        Reponse::Jeter(j) => Ok(j),
        autre => unreachable!("{autre:?}"),
    }
}

/// Deux copies `a.mp4` et `b.mp4`, déjà cherchées.
fn deux_copies() -> Banc {
    let banc = banc();
    poser(&banc, "videos/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    banc.bilan();
    banc
}

/// Refusé avec ce message, et rien n'a bougé.
pub(super) fn refuse(banc: &Banc, chemin: &str, message: &str) {
    let avant = banc.photo("videos");
    let jetes = jeter(banc, &[chemin]).unwrap();
    assert_eq!((jetes.nombre, jetes.octets), (0, 0));
    assert_eq!(jetes.refus.iter().map(|r| r.message.as_str()).collect::<Vec<_>>(), [message]);
    assert_eq!(banc.photo("videos"), avant);
    assert!(banc.photo("corbeille").is_empty());
}

/// Ligne 7.
#[test]
fn hors_de_la_liste() {
    let banc = deux_copies();
    poser(&banc, "videos/c.mp4", &contenu(1));
    refuse(&banc, "c.mp4", "Ce fichier n'est plus dans la liste. Relance la recherche.");
}

#[test]
fn change_depuis_la_recherche() {
    let banc = deux_copies();
    poser(&banc, "videos/a.mp4", b"autre chose");
    refuse(&banc, "a.mp4", "Ce fichier a changé depuis la recherche. Relance-la avant de le jeter.");
}

#[cfg(unix)]
#[test]
fn un_lien_symbolique_a_sa_place() {
    let banc = deux_copies();
    fs::remove_file(banc.chemin("videos/a.mp4")).unwrap();
    std::os::unix::fs::symlink(banc.chemin("videos/b.mp4"), banc.chemin("videos/a.mp4")).unwrap();
    refuse(&banc, "a.mp4", "Ce fichier n'est plus là. Vérifie qu'il n'a pas été déplacé, puis recommence.");
}

#[test]
fn une_video_s_en_sert() {
    let banc = banc();
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "videos/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    banc.citer(&id, |f| drop(f.pieces.insert(Role::Regarder, piece("a.mp4"))));
    banc.bilan();
    refuse(&banc, "a.mp4", "La vidéo « Vidéo 0 » s'en sert.");
}

#[test]
fn le_dernier_exemplaire() {
    let banc = deux_copies();
    fs::remove_file(banc.chemin("videos/b.mp4")).unwrap();
    refuse(&banc, "a.mp4", "C'est le dernier exemplaire : Régie le garde.");
}

#[test]
fn la_corbeille_ne_prend_pas() {
    for (panne, message) in [
        (true, "Ce disque n'a pas de corbeille. Montre le fichier dans son dossier pour l'effacer toi-même."),
        (false, "L'ordinateur a refusé de jeter ce fichier. Vérifie qu'il n'est pas ouvert ailleurs, puis recommence."),
    ] {
        let Banc { dossier, regie } = deux_copies();
        let regie = regie.avec_corbeille(Box::new(move |_| Err(if panne { PanneCorbeille::Absente } else { PanneCorbeille::Refusee })));
        refuse(&Banc { dossier, regie }, "a.mp4", message);
    }
}

#[test]
fn sans_corbeille_tout_est_refuse() {
    let banc = Banc::pret();
    poser(&banc, "videos/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    banc.bilan();
    let avant = banc.photo("videos");
    let refus = jeter(&banc, &["a.mp4"]).unwrap_err();
    assert_eq!(refus.message, "Régie ne sait pas encore jeter un fichier sur cet ordinateur. Montre-le dans son dossier, puis jette-le de là.");
    assert_eq!(banc.photo("videos"), avant);
}

/// Ligne 3 bis, le refus.
#[test]
fn une_fiche_abimee_fait_tout_refuser() {
    for abimee in ["abimee.json", "abimee (conflit).json"] {
        let banc = deux_copies();
        poser(&banc, &format!("Regie/Données de Régie/fiches/{abimee}"), b"{ pas fini");
        let avant = banc.photo("videos");
        let refus = jeter(&banc, &["a.mp4"]).unwrap_err();
        assert_eq!(refus.code, CodeErreur::FichierIllisible);
        assert_eq!(refus.message, "Une fiche de vidéo ne se lit pas : Régie ne sait plus quels fichiers elle utilise. Répare-la avant de jeter quoi que ce soit.");
        assert_eq!(banc.photo("videos"), avant);
        // Son travail ne passe pas pour une recherche : l'écran dirait le refus deux fois.
        assert_eq!(serde_json::to_value(banc.travaux().pop().unwrap().genre).unwrap(), "jeter");
        // La recherche, elle, marche.
        assert_eq!(banc.bilan().doublons.len(), 1);
    }
}

/// Ligne 3 bis : une fiche d'une autre source protège ce que le relevé d'ici montre.
#[test]
fn cite_par_une_source_qui_recouvre() {
    let banc = banc();
    banc.poser_source("t", "videos/2026");
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "videos/2026/x.mp4", &contenu(1));
    poser(&banc, "videos/copie.mp4", &contenu(1));
    banc.citer(&id, |f| {
        f.source = Id::try_from("t".to_owned()).unwrap();
        f.pieces.insert(Role::Regarder, piece("x.mp4"));
    });
    let bilan = banc.bilan();
    let cite = bilan.doublons[0].exemplaires.iter().find(|f| f.nom == "x.mp4").unwrap();
    let avant = banc.photo("videos");
    let fichiers = json!([cite.fichier]);
    let Reponse::Jeter(jetes) = banc.ok(json!({ "type": "jeter", "fichiers": fichiers })) else { unreachable!() };
    assert_eq!(jetes.nombre, 0, "{}", ou(cite));
    assert_eq!(jetes.refus[0].message, "La vidéo « Vidéo 0 » s'en sert.");
    assert_eq!(banc.photo("videos"), avant);
}

/// Ligne 8.
#[test]
fn tout_coche_la_derniere_copie_reste() {
    let banc = banc();
    for nom in ["a", "b", "c"] {
        poser(&banc, &format!("videos/{nom}.mp4"), &contenu(1));
    }
    banc.bilan();
    let jetes = jeter(&banc, &["a.mp4", "b.mp4", "c.mp4"]).unwrap();
    assert_eq!((jetes.nombre, jetes.octets), (2, 2 * super::menage::MO as u64));
    assert_eq!(jetes.refus.len(), 1);
    assert_eq!(jetes.refus[0].message, "C'est le dernier exemplaire : Régie le garde.");
    assert_eq!(banc.photo("videos").len(), 1);
    assert!(banc.menage().bilan.unwrap().doublons.is_empty());
}

/// Ligne 9.
#[test]
fn une_video_s_en_sert_depuis_la_recherche() {
    let banc = banc();
    let id = banc.poser_fiches(1).remove(0);
    poser(&banc, "videos/v0/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    banc.bilan();
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "v0/a.mp4" }));
    refuse(&banc, "v0/a.mp4", "La vidéo « Vidéo 0 » s'en sert.");
    // Un autre ordinateur l'a désigné : seule la fiche sur le disque le dit.
    banc.ailleurs(&id, |f| drop(f.pieces.insert(Role::Script, piece("b.mp4"))));
    refuse(&banc, "b.mp4", "La vidéo « Vidéo 0 » s'en sert.");
}

/// Ligne 10.
#[test]
fn jete_il_est_entier_dans_la_corbeille() {
    let banc = deux_copies();
    let jetes = jeter(&banc, &["a.mp4"]).unwrap();
    assert_eq!((jetes.nombre, jetes.refus.len()), (1, 0));
    assert!(!banc.chemin("videos/a.mp4").exists());
    assert_eq!(fs::read(banc.chemin("corbeille/a.mp4")).unwrap(), contenu(1));
    assert_eq!(fs::read(banc.chemin("videos/b.mp4")).unwrap(), contenu(1));
}

/// Une recherche lit longtemps : ce qui est jeté pendant ce temps ne doit pas revenir dans son bilan.
#[test]
fn jete_pendant_une_recherche_il_ne_revient_pas() {
    let banc = deux_copies();
    creux(&banc, "videos/vieux.mp4", 201_000_000, 91);
    assert_eq!(banc.bilan().oublies.len(), 1);
    poser(&banc, "videos/c.mp4", &contenu(2));
    poser(&banc, "videos/d.mp4", &contenu(2));
    let (arrive, partir) = retenir(&banc, || {});
    let travail = banc.chercher();
    arrive.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
    assert_eq!(jeter(&banc, &["vieux.mp4"]).unwrap().nombre, 1);
    partir.send(()).unwrap();
    banc.fin(&travail.id);
    let bilan = banc.menage().bilan.unwrap();
    assert!(bilan.oublies.is_empty(), "{:?}", bilan.oublies);
    assert_eq!(bilan.doublons.len(), 2);
}

/// Le bilan d'un atelier ne dit rien d'un autre.
#[test]
fn change_d_atelier_le_bilan_d_avant_ne_se_montre_ni_ne_se_jette() {
    let banc = deux_copies();
    let autre = banc.chemin("autre");
    fs::create_dir(&autre).unwrap();
    let lieu = banc.autoriser("autre");
    banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    assert!(banc.menage().bilan.is_none());
    refuse(&banc, "a.mp4", "Ce fichier n'est plus dans la liste. Relance la recherche.");
}
