//! Le fichier `.srt` posé à côté de la vidéo exportée : quand, sous quel nom, et ce qu'il dit.
use super::export_page::FINI;
use super::export_son::{atelier, SILENCE};
use super::preparer::Atelier;
use super::*;
use crate::essais::paroles::sous_titres::relire;
use regie_formats::{EtatTravail, Role};

/// Deux silences : un quart de seconde, puis une demi-seconde.
fn sous_titre(atelier: &Atelier) {
    let phrase = |id: &str, debut_s: f64, texte: &str| {
        let mots: Vec<&str> = texte.split(' ').collect();
        let pas = 1.0 / mots.len() as f64;
        let mots: Vec<Value> = mots.iter().enumerate().map(|(rang, mot)| json!({ "debut_s": debut_s + rang as f64 * pas, "fin_s": debut_s + (rang + 1) as f64 * pas, "texte": mot })).collect();
        json!({ "id": id, "debut_s": debut_s, "fin_s": debut_s + 1.0, "mots": mots, "corrigee": false })
    };
    let phrases = [phrase("a", 1.0, "On sème"), phrase("b", 2.25, "les radis au potager"), phrase("c", 3.75, "puis on arrose")];
    atelier.scene.changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": "prise", "phrases": phrases }])).unwrap();
}

fn exporter(atelier: &Atelier, nom: &str, srt: Value) -> EtatTravail {
    let travail = atelier.demander_l_export(nom, srt).unwrap();
    atelier.dessiner(&travail, 240);
    atelier.scene.banc.fin(&travail)
}

fn lu(atelier: &Atelier, nom: &str) -> Vec<(f64, f64, String)> {
    let srt = fs::read_to_string(atelier.place(nom)).unwrap();
    relire(&srt).into_iter().map(|(de, a, lignes)| (de, a, lignes.join(" / "))).collect()
}

#[test]
fn le_srt_suit_la_video_et_n_est_ecrit_que_si_on_le_demande() {
    let atelier = atelier(SILENCE);
    // Aucun sous-titre : la case ne donne pas un fichier vide.
    assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), FINI);
    sous_titre(&atelier);
    assert_eq!(exporter(&atelier, "jardin", json!({})), FINI);
    assert!(atelier.place("jardin-finale.mp4").is_file() && !atelier.place("jardin-finale.srt").exists());

    assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), FINI);
    // Un court silence ne fait pas clignoter l'écran, un vrai le laisse vide.
    let voulu = [(1.0, 2.25, "On sème"), (2.25, 3.25, "les radis au potager"), (3.75, 4.75, "puis on arrose")];
    assert_eq!(lu(&atelier, "jardin-finale.srt"), voulu.map(|(de, a, texte)| (de, a, texte.to_owned())));

    // Refait, il remplace celui d'avant, avec le montage du moment et la largeur choisie.
    let banc = &atelier.scene.banc;
    banc.ok(json!({ "type": "changer_preference", "preference": { "nom": "sous_titres_caracteres", "valeur": 16 } }));
    atelier.scene.changer("sous_titres", json!([{ "quoi": "retirer_phrase", "media": "prise", "id": "a" }])).unwrap();
    assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), FINI);
    let voulu = [(2.25, 3.25, "les radis au / potager"), (3.75, 4.75, "puis on arrose")];
    assert_eq!(lu(&atelier, "jardin-finale.srt"), voulu.map(|(de, a, texte)| (de, a, texte.to_owned())));

    // Le nom de la vidéo est pris par un autre fichier : le sien prend le même numéro qu'elle.
    banc.poser("videos/film/potager-finale.mp4", "à moi", 1);
    assert_eq!(exporter(&atelier, "potager", json!({ "srt": true })), FINI);
    let srt: Vec<_> = atelier.restes().into_iter().filter(|nom| nom.starts_with("potager")).collect();
    assert_eq!(srt, ["potager-finale-2.mp4", "potager-finale-2.srt", "potager-finale.mp4"]);
}

/// Il dirait l'ancien texte sur la nouvelle vidéo : décoché, ou le montage sans plus aucune phrase, il part.
#[test]
fn l_ancien_srt_part_avec_la_video_qu_il_accompagnait() {
    let atelier = atelier(SILENCE);
    let avec_srt = || {
        assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), FINI);
        atelier.restes().contains(&"jardin-finale.srt".to_owned())
    };
    sous_titre(&atelier);
    assert!(avec_srt());
    assert_eq!(exporter(&atelier, "jardin", json!({})), FINI);
    assert!(!atelier.place("jardin-finale.srt").exists());
    assert!(avec_srt());
    atelier.scene.changer("sous_titres", json!(["a", "b", "c"].map(|id| json!({ "quoi": "retirer_phrase", "media": "prise", "id": id })))).unwrap();
    assert!(!avec_srt());

    // Exportée sous un autre nom, la vidéo d'avant reste, et garde le sien.
    sous_titre(&atelier);
    assert!(avec_srt());
    assert_eq!(exporter(&atelier, "potager", json!({})), FINI);
    assert_eq!(atelier.restes(), ["jardin-finale.mp4", "jardin-finale.srt", "potager-finale.mp4", "prise.mp4"]);
}

/// Aucun geste n'efface un fichier de l'utilisateur. La vidéo est faite : ce qui manque à côté d'elle se dit, sans la perdre.
#[test]
fn un_srt_a_l_utilisateur_garde_ses_octets_et_la_video_reste() {
    let atelier = atelier(SILENCE);
    sous_titre(&atelier);
    let place = atelier.place("jardin-finale.srt");
    let gardee = |contenu: &str| {
        fs::write(&place, contenu).unwrap();
        let message = "La vidéo est exportée, mais pas le fichier de ses sous-titres. Il y a déjà un fichier « jardin-finale.srt » à toi à côté de cette vidéo. Renomme-le, puis recommence.";
        assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), EtatTravail::Echec { message: message.into() });
        assert_eq!(fs::read_to_string(&place).unwrap(), contenu);
        // Sans la case, Régie n'a rien à écrire ici, et rien à y dire.
        assert_eq!((exporter(&atelier, "jardin", json!({})), fs::read_to_string(&place).unwrap().as_str()), (FINI, contenu));
        assert_eq!(atelier.restes(), ["jardin-finale.mp4", "jardin-finale.srt", "prise.mp4"]);
        assert!(atelier.scene.banc.fiche(&atelier.scene.id).pieces.contains_key(&Role::Finale));
    };
    gardee("à moi");
    fs::remove_file(&place).unwrap();
    assert_eq!(exporter(&atelier, "jardin", json!({ "srt": true })), FINI);
    // Écrit par Régie, puis corrigé à la main.
    gardee(&fs::read_to_string(&place).unwrap().replace("radis", "navets"));
}
