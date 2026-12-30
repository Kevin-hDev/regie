//! Les vidéos que Régie crée dans un projet se rangent ensemble, et la relecture les y retrouve.
use super::*;
use regie_formats::CodeErreur;

pub(super) fn nouvelle(banc: &Banc, titre: &str, source: Option<&str>) -> Result<Reponse, Erreur> {
    let liste = banc.demarrage().atelier.unwrap().fiche.listes.remove(0).id;
    banc.agir(json!({ "type": "creer_video", "titre": titre, "liste": liste, "idee": null, "accroche": null, "source": source }))
}

pub(super) fn creee(banc: &Banc, titre: &str, source: Option<&str>) -> Fiche {
    let Reponse::CreerVideo(creee) = nouvelle(banc, titre, source).unwrap() else { unreachable!() };
    banc.fiche(&creee.video)
}

#[test]
fn la_video_d_un_projet_nait_dans_le_dossier_de_regie_du_projet() {
    let banc = Banc::pret();
    assert_eq!(creee(&banc, "Le lac", Some("s")).dossier, "Vidéos de Régie/Le lac");
}

#[test]
fn le_dossier_existant_sert_et_un_fichier_du_meme_nom_est_refuse() {
    let banc = Banc::pret();
    banc.poser("videos/vidéos de régie/notes.txt", "le potager", 1);
    assert_eq!(creee(&banc, "Le lac", Some("s")).dossier, "vidéos de régie/Le lac");
    let autre = Banc::pret();
    autre.poser("videos/Vidéos de Régie", "pas un dossier", 1);
    assert_eq!(code(nouvelle(&autre, "Le lac", Some("s"))), CodeErreur::DemandeInvalide);
    assert!(autre.videos().is_empty());
}

#[test]
fn une_creation_qui_echoue_ne_laisse_pas_le_dossier_neuf() {
    let banc = Banc::pret();
    banc.poser("videos/autre.txt", "x", 1);
    let liste = banc.demarrage().atelier.unwrap().fiche.listes.remove(0).id;
    // Un fichier à la place de l'historique : la fiche ne peut pas s'inscrire.
    let historique = banc.chemin("Regie/Données de Régie/historique");
    if historique.exists() {
        std::fs::rename(&historique, banc.chemin("historique de côté")).unwrap();
    }
    std::fs::write(&historique, "x").unwrap();
    let demande = json!({ "type": "creer_video", "titre": "Le lac", "liste": liste, "idee": null, "accroche": null, "source": "s" });
    assert!(banc.agir(demande).is_err());
    assert!(!banc.chemin("videos/Vidéos de Régie").exists());
}

#[test]
fn la_relecture_garde_les_videos_du_dossier_de_regie_sans_le_prendre_pour_une_video() {
    let banc = Banc::sans_source();
    banc.poser("jardin/Vidéos de Régie/Semis/film.mp4", "des semis", 1);
    banc.ajouter("jardin", "dossier");
    assert_eq!(dossiers(&banc), ["Vidéos de Régie/Semis"]);
    let source = banc.sources()[0].id.clone();
    let lac = creee(&banc, "Le lac", Some(source.as_str()));
    assert_eq!(lac.dossier, "Vidéos de Régie/Le lac");
    banc.poser("jardin/Vidéos de Régie/Le lac/film.mp4", "le lac au matin", 2);
    banc.relire();
    assert_eq!(dossiers(&banc), ["Vidéos de Régie/Le lac", "Vidéos de Régie/Semis"]);
    std::fs::rename(banc.chemin("jardin/Vidéos de Régie/Le lac"), banc.chemin("jardin/Vidéos de Régie/Le grand lac")).unwrap();
    banc.relire();
    assert_eq!(dossiers(&banc), ["Vidéos de Régie/Le grand lac", "Vidéos de Régie/Semis"]);
    assert_eq!(banc.fiche(&lac.id).dossier, "Vidéos de Régie/Le grand lac");
}

fn dossiers(banc: &Banc) -> Vec<String> {
    let mut vus: Vec<String> = banc.videos().into_iter().map(|v| banc.fiche(&v.id).dossier).collect();
    vus.sort();
    vus
}

fn choisir(banc: &Banc, source: Option<&str>, lieu: Option<&str>) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "choisir_dossier_des_nouvelles", "source": source, "lieu": lieu }))
}

fn montre(banc: &Banc) -> String {
    banc.demarrage().atelier.unwrap().sources.into_iter().find(|s| s.id.as_str() == "s").unwrap().nouvelles.montre
}

#[test]
fn le_dossier_choisi_survit_au_redemarrage_et_se_rend() {
    let mut banc = Banc::pret();
    banc.poser("videos/Saison 2/notes.txt", "x", 1);
    assert_eq!(montre(&banc), "Vidéos de Régie");
    let lieu = banc.autoriser("videos/Saison 2");
    choisir(&banc, Some("s"), Some(&lieu)).unwrap();
    banc.relancer();
    assert_eq!(montre(&banc), "Saison 2");
    assert_eq!(creee(&banc, "Le lac", Some("s")).dossier, "Saison 2/Le lac");
    choisir(&banc, Some("s"), None).unwrap();
    assert_eq!(creee(&banc, "La mer", Some("s")).dossier, "Vidéos de Régie/La mer");
}

#[test]
fn le_dossier_choisi_hors_du_projet_est_suivi_et_absent_il_refuse() {
    let banc = Banc::pret();
    banc.poser("dehors/notes.txt", "x", 1);
    let lieu = banc.autoriser("dehors");
    choisir(&banc, Some("s"), Some(&lieu)).unwrap();
    let fiche = creee(&banc, "Le lac", Some("s"));
    assert_eq!((fiche.dossier.as_str(), banc.sources().len()), ("Le lac", 2));
    std::fs::rename(banc.chemin("dehors"), banc.chemin("parti")).unwrap();
    assert_eq!(code(nouvelle(&banc, "La mer", Some("s"))), CodeErreur::SourceAbsente);
    assert!(!banc.chemin("videos/Vidéos de Régie").exists() && !banc.chemin("videos/La mer").exists());
}

#[test]
fn sans_projet_le_choix_remplace_mes_videos() {
    let banc = Banc::sans_source();
    banc.poser("jardin/notes.txt", "x", 1);
    let lieu = banc.autoriser("jardin");
    choisir(&banc, None, Some(&lieu)).unwrap();
    creee(&banc, "Le lac", None);
    assert!(banc.chemin("jardin/Le lac").is_dir() && !banc.chemin("Regie/Mes vidéos/Le lac").exists());
}

#[test]
fn un_dossier_jamais_designe_n_est_pas_retenu() {
    let banc = Banc::pret();
    banc.poser("dehors/notes.txt", "x", 1);
    let lieu = banc.chemin("dehors").display().to_string();
    assert!(choisir(&banc, Some("s"), Some(&lieu)).is_err());
}

/// Des notes à côté d'une vidéo seule le feraient prendre pour une vidéo, comme tout autre dossier.
#[test]
fn lu_pour_la_premiere_fois_il_ne_devient_pas_une_video() {
    let banc = Banc::sans_source();
    banc.poser("jardin/Vidéos de Régie/script.txt", "à retrouver", 1);
    banc.poser("jardin/Vidéos de Régie/Semis/film.mp4", "des semis", 1);
    banc.ajouter("jardin", "dossier");
    assert_eq!(dossiers(&banc), ["Vidéos de Régie/Semis"]);
    let vide = Banc::sans_source();
    vide.poser("jardin/Le lac/film.mp4", "le lac", 1);
    std::fs::create_dir(vide.chemin("jardin/Vidéos de Régie")).unwrap();
    vide.ajouter("jardin", "dossier");
    assert_eq!(dossiers(&vide), ["Le lac"]);
}

#[test]
fn le_projet_deplace_et_retrouve_emmene_son_dossier_choisi() {
    let banc = Banc::pret();
    banc.poser("videos/Saison 2/notes.txt", "x", 1);
    let lieu = banc.autoriser("videos/Saison 2");
    choisir(&banc, Some("s"), Some(&lieu)).unwrap();
    creee(&banc, "Le lac", Some("s"));
    std::fs::rename(banc.chemin("videos"), banc.chemin("ailleurs")).unwrap();
    banc.ok(json!({ "type": "retrouver_source", "source": "s", "lieu": banc.autoriser("ailleurs") }));
    assert_eq!(creee(&banc, "La mer", Some("s")).dossier, "Saison 2/La mer");
    assert!(banc.chemin("ailleurs/Saison 2/La mer").is_dir());
}

#[test]
fn le_dossier_sans_projet_suit_le_dossier_de_regie_deplace() {
    let banc = Banc::sans_source();
    banc.poser("Regie/Mes vidéos/Potager/notes.txt", "x", 1);
    let lieu = banc.autoriser("Regie/Mes vidéos/Potager");
    choisir(&banc, None, Some(&lieu)).unwrap();
    std::fs::create_dir(banc.chemin("disque")).unwrap();
    banc.ok(json!({ "type": "deplacer_atelier", "lieu": banc.autoriser("disque") }));
    nouvelle(&banc, "Le lac", None).unwrap();
    assert!(banc.chemin("disque/Regie/Mes vidéos/Potager/Le lac").is_dir());
}

#[test]
fn dans_un_dossier_choisi_sans_projet_les_places_de_regie_ne_vont_que_demandees() {
    let banc = Banc::sans_source();
    banc.poser("jardin/notes.txt", "x", 1);
    let lieu = banc.autoriser("jardin");
    choisir(&banc, None, Some(&lieu)).unwrap();
    creee(&banc, "Le lac", None);
    assert_eq!(std::fs::read_dir(banc.chemin("jardin/Le lac")).unwrap().count(), 1);
}
