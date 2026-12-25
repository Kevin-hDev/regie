//! Tout ce que l'appli sait faire, d'affilée, sur de vrais fichiers : aucun fichier de départ ne change d'un octet.
use super::plateau::*;
use super::*;
use regie_formats::{EtatFichier, EtatTravail};

#[test]
fn apres_tout_le_parcours_chaque_fichier_de_depart_est_intact() {
    let mut banc = Banc::avec(programmes());
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/script.txt", "Le script du lac, avec des accents : été.", 1);
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.poser("clips/tour/debout.mp4", media("debout.mp4"), 1);
    banc.poser("clips/podcast/son.m4a", media("son.m4a"), 1);
    banc.poser("vrac/seul.mp4", media("film.mp4"), 1);
    banc.poser("bureau/depose.mp4", media("debout.mp4"), 1);
    let depart = [banc.photo("clips"), banc.photo("vrac"), banc.photo("bureau")];

    banc.examiner("clips", None);
    banc.ajouter("clips", "dossier");
    banc.ajouter("vrac", "fichier");
    let lieux = [banc.autoriser("bureau/depose.mp4")];
    banc.ok(json!({ "type": "copier_dans_atelier", "lieux": lieux }));
    banc.vue_quand("tour", |v| v.affiche.is_some());
    banc.vue_quand("depose", |v| v.affiche.is_some());
    banc.au_calme();

    let lac = banc.detail("lac");
    let id = lac.vue.id;
    banc.ok(json!({ "type": "lire_texte", "video": id, "chemin": "lac/script.txt" }));
    banc.ok(json!({ "type": "rechercher", "texte": "ete" }));
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Le lac" }));
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "lac/film.mp4" }));
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "publiee" } }));
    banc.retour(&id, "trop long").unwrap();
    let copie = banc.preparer("Le lac", "lac/film.mp4").unwrap();
    assert!(matches!(banc.fin(&copie.id), EtatTravail::Fini { adresse: Some(_) }));
    banc.ok(json!({ "type": "retirer_videos", "videos": [banc.vue("podcast").id] }));
    banc.ok(json!({ "type": "annuler", "action": null }));
    banc.relire();
    banc.relancer();
    banc.relire();
    assert!(banc.videos().iter().all(|v| v.fichier == EtatFichier::Present) && banc.videos().len() == 5);
    let vrac = banc.vue("seul").source;
    banc.ok(json!({ "type": "retirer_source", "source": vrac }));

    assert_eq!([banc.photo("clips"), banc.photo("vrac"), banc.photo("bureau")], depart);
}
