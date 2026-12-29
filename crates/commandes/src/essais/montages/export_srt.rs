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

/// La vidéo est faite : ce qui manque à côté d'elle se dit, sans la perdre.
#[test]
fn un_srt_impossible_a_ecrire_se_dit_et_la_video_reste() {
    let atelier = atelier(SILENCE);
    sous_titre(&atelier);
    fs::create_dir_all(atelier.place("jardin-finale.srt/occupé")).unwrap();
    let EtatTravail::Echec { message } = exporter(&atelier, "jardin", json!({ "srt": true })) else { unreachable!() };
    assert!(message.starts_with("La vidéo est exportée, mais pas le fichier de ses sous-titres. "), "{message}");
    assert!(atelier.place("jardin-finale.mp4").is_file());
    assert!(atelier.scene.banc.fiche(&atelier.scene.id).pieces.contains_key(&Role::Finale));
}
