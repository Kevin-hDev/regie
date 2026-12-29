//! Un dossier de sons : ajouté, relu, retiré, et ce qu'il change au fichier de l'atelier.
use super::collection::son;
use super::historique::basculer;
use super::*;
use regie_formats::{Evenement, FicheAtelier, SourceVue, UsageSource};

const ATELIER: &str = "Regie/Données de Régie/atelier.json";

/// Aucune source n'y dit son usage.
const DE_LA_1_0_0: &str = r#"{
  "version": 1,
  "id": "a1b2c3",
  "revision": 4,
  "listes": [
    {
      "id": "l1",
      "nom": "Vidéo courte",
      "etapes": [
        {
          "id": "e1",
          "nom": "Montage",
          "exigences": []
        }
      ]
    }
  ],
  "sources": [
    {
      "id": "p1",
      "nom": "Potager",
      "decoupe": "fichier",
      "ignores": [
        "rushs"
      ]
    }
  ],
  "comptes": [],
  "lecons": [],
  "cree_le": "2026-12-20T09:00:00Z"
}"#;

impl Banc {
    fn source_vue(&self) -> SourceVue {
        let Reponse::Demarrage(vu) = self.ok(json!({ "type": "demarrage" })) else { unreachable!() };
        vu.atelier.unwrap().sources.remove(0)
    }

    fn version_de_l_atelier(&self) -> u32 {
        let fiche: FicheAtelier = serde_json::from_slice(&fs::read(self.chemin(ATELIER)).unwrap()).unwrap();
        fiche.version
    }
}

#[test]
fn un_dossier_de_sons_ne_fait_aucune_video_et_ses_sons_suivent_sa_vie() {
    let mut banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.poser("sons/loin/orage.mp3", son(2), 1);
    // Un film perdu là n'en devient pas une vidéo non plus.
    banc.poser("sons/essai.mp4", "x", 1);
    assert_eq!(banc.examiner("sons", None).sons_seuls, 0);
    assert_eq!(banc.ajouter_sons("sons").ajoutees, 0);
    assert_eq!(banc.historique()[0], "Dossier de sons ajouté");
    let vus = || (banc.videos().len(), banc.fiches().len(), banc.chemins_trouves());
    let attendu = (0, 0, vec!["loin/orage.mp3".to_owned(), "pluie.wav".to_owned()]);
    assert_eq!(vus(), attendu);
    assert_eq!(banc.relire().ajoutees, 0);
    assert_eq!(vus(), attendu);
    let source = banc.source_vue();
    assert_eq!((source.usage, source.videos, source.sons), (UsageSource::Sons, 0, Some(2)));

    let recu = banc.ecouter();
    banc.ok(json!({ "type": "retirer_source", "source": source.id }));
    assert!(recu.try_iter().any(|e| matches!(e, Evenement::Bibliotheque)));
    assert_eq!((banc.historique()[0].as_str(), banc.sons_trouves(json!({})).total), ("Dossier de sons retiré", 0));
    basculer(&banc, "annuler");
    banc.relire();
    assert_eq!(vus(), attendu);
    // Rouverte, Régie ne l'a pas encore lu : ce n'est pas « aucun son ».
    banc.relancer();
    assert_eq!(banc.source_vue().sons, None);
    banc.relire();
    assert_eq!(banc.source_vue().sons, Some(2));
}

#[test]
fn un_dossier_de_sons_deplace_perd_ses_sons_jusqu_a_ce_qu_on_le_retrouve() {
    let banc = Banc::sans_source();
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.ajouter_sons("sons");
    fs::rename(banc.chemin("sons"), banc.chemin("ailleurs")).unwrap();
    assert_eq!(banc.relire().sources_absentes, 1);
    assert_eq!((banc.sons_trouves(json!({})).total, banc.source_vue().sons), (0, Some(0)));
    let lieu = banc.autoriser("ailleurs");
    banc.ok(json!({ "type": "retrouver_source", "source": banc.sources()[0].id, "lieu": lieu }));
    assert_eq!((banc.chemins_trouves(), banc.videos().len()), (vec!["pluie.wav".to_owned()], 0));
}

#[test]
fn sans_video_un_dossier_dit_combien_il_a_de_sons() {
    let banc = Banc::sans_source();
    (1..4).for_each(|n| banc.poser(&format!("sons/{n}.wav"), son(n), 1));
    assert_eq!(banc.examiner("sons", None).sons_seuls, 3);
}

#[test]
fn une_video_ne_se_cree_pas_dans_un_dossier_de_sons() {
    let banc = Banc::sans_source();
    fs::create_dir(banc.chemin("sons")).unwrap();
    let lieu = banc.autoriser("sons");
    banc.ok(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Sons", "decoupe": "dossier", "usage": "sons" }));
    let Reponse::Demarrage(vu) = banc.ok(json!({ "type": "demarrage" })) else { unreachable!() };
    let liste = &vu.atelier.unwrap().fiche.listes[0].id;
    let refus = banc.agir(json!({ "type": "creer_video", "titre": "Semis", "liste": liste, "idee": null, "accroche": null, "source": banc.sources()[0].id, "lieu": null, "places": false }));
    assert_eq!(code(refus), regie_formats::CodeErreur::DemandeInvalide);
    assert!(banc.fiches().is_empty() && banc.photo("sons").is_empty());
}

#[test]
fn un_atelier_de_la_1_0_0_se_lit_et_reste_en_version_1_tant_qu_il_n_a_pas_de_dossier_de_sons() {
    let mut banc = Banc::sans_source();
    banc.poser("potager/semis.mp4", "x", 1);
    banc.poser("sons/pluie.wav", son(1), 1);
    banc.regie.fermer();
    fs::write(banc.chemin(ATELIER), DE_LA_1_0_0).unwrap();
    let ecrit = |banc: &Banc| serde_json::from_slice::<Value>(&fs::read(banc.chemin(ATELIER)).unwrap()).unwrap();
    // Relu puis écrit, rien n'y change : l'historique de la 1.0.0 en a noté l'empreinte.
    assert_eq!(serde_json::to_string_pretty(&serde_json::from_str::<FicheAtelier>(DE_LA_1_0_0).unwrap()).unwrap(), DE_LA_1_0_0);
    banc.relancer();
    assert_eq!(banc.source_vue().usage, UsageSource::Videos);

    banc.ajouter("potager", "fichier");
    let apres = ecrit(&banc);
    assert_eq!((&apres["version"], apres["sources"].as_array().unwrap().len()), (&json!(1), 2));
    assert!(!apres["sources"].to_string().contains("usage"));

    banc.ajouter_sons("sons");
    assert_eq!((banc.version_de_l_atelier(), &ecrit(&banc)["sources"][2]["usage"]), (2, &json!("sons")));
    // Sans ce dossier, la 1.0.0 peut de nouveau l'ouvrir.
    basculer(&banc, "annuler");
    assert_eq!(banc.version_de_l_atelier(), 1);
    basculer(&banc, "retablir");
    assert_eq!(banc.version_de_l_atelier(), 2);
    banc.relancer();
    assert!(banc.sources()[2].de_sons());
}

#[test]
fn un_atelier_neuf_est_en_version_1() {
    assert_eq!(Banc::sans_source().version_de_l_atelier(), 1);
}

/// Suivi avant que les dossiers de sons existent : ses vidéos sont des sons, et le restent.
#[test]
fn un_podcast_deja_suivi_garde_ses_videos_et_ne_propose_rien() {
    let mut banc = Banc::sans_source();
    (1..4).for_each(|n| banc.poser(&format!("podcast/épisode {n}.wav"), son(n), 1));
    assert_eq!(banc.ajouter("podcast", "fichier").ajoutees, 3);
    assert_eq!(banc.source_vue().sons, Some(0));
    let avant = banc.fiches();
    banc.relancer();
    banc.relire();
    assert_eq!((banc.fiches(), banc.version_de_l_atelier(), banc.source_vue().usage), (avant, 1, UsageSource::Videos));
    assert_eq!((banc.sons_trouves(json!({})).total, banc.source_vue().sons), (0, Some(0)));
    // Un film ajouté ensuite n'en fait pas des musiques.
    banc.poser("podcast/coulisses.mp4", "x", 1);
    banc.relire();
    assert_eq!(banc.sons_trouves(json!({})).total, 0);
}
