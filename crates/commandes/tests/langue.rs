//! À part des autres essais : la langue vaut pour tout le programme, et eux attendent le français.
#![allow(clippy::unwrap_used, clippy::panic)]
use regie_commandes::{Lieux, Programmes, Regie};
use regie_formats::{Action, Reponse};
use regie_langues::{courante, parler, LangueAppli};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn ouvrir(dossier: &Path) -> Regie {
    let lieux = Lieux { donnees: dossier.join("donnees"), personnel: dossier.join("personnel") };
    fs::create_dir_all(&lieux.personnel).unwrap();
    Regie::ouvrir(lieux, Programmes::default(), "0.1.0").unwrap()
}

fn agir(regie: &Regie, action: Value) -> Reponse {
    regie.agir(serde_json::from_value::<Action>(action).unwrap()).unwrap()
}

#[test]
fn la_langue_choisie_se_garde_et_l_exemple_s_ouvre_dans_chacune() {
    let dossier = tempfile::tempdir().unwrap();
    let reglages = dossier.path().join("donnees/reglages.json");
    for langue in LangueAppli::TOUTES {
        let regie = ouvrir(dossier.path());
        assert_eq!(agir(&regie, json!({ "type": "changer_langue", "langue": langue })), Reponse::ChangerLangue(langue));
        let Reponse::EssayerExemple(_) = agir(&regie, json!({ "type": "essayer_exemple" })) else { panic!("pas d'exemple") };
        let Reponse::Videos(videos) = agir(&regie, json!({ "type": "videos" })) else { panic!("pas de vidéos") };
        assert_eq!(videos.len(), 8, "{langue:?}");
        agir(&regie, json!({ "type": "quitter_exemple" }));
        drop(regie);
        // Au lancement suivant, l'ordinateur propose la sienne, et celle de l'utilisateur l'emporte.
        parler(LangueAppli::Fr);
        drop(ouvrir(dossier.path()));
        assert_eq!(courante(), langue);
    }

    // Une langue d'une version plus récente : ignorée, et le reste du fichier se garde.
    let mut lus: Value = serde_json::from_slice(&fs::read(&reglages).unwrap()).unwrap();
    lus["langue"] = json!("ja");
    lus["porte_ia"] = json!(true);
    fs::write(&reglages, lus.to_string()).unwrap();
    parler(LangueAppli::En);
    drop(ouvrir(dossier.path()));
    assert_eq!(courante(), LangueAppli::En);
    assert!(reglages.exists() && !reglages.with_file_name("reglages.illisible.json").exists());
}
