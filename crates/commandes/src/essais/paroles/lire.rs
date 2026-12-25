//! Ce que whisper a écrit, en phrases : lettres coupées en deux, instants de travers, phrases inventées dans le silence.
use super::resultat;
use crate::paroles::lire_l_ecoute as lire;
use regie_formats::bornes::PHRASE_CARACTERES;
use regie_formats::{Langue, Phrase};

fn mots(phrase: &Phrase) -> Vec<(&str, f64, f64)> {
    phrase.mots.iter().map(|m| (m.texte.as_str(), m.debut_s, m.fin_s)).collect()
}

/// Le temps avance toujours, et reste dans la phrase.
fn en_ordre(phrases: &[Phrase], duree_s: f64) {
    for phrase in phrases {
        let instants: Vec<f64> = std::iter::once(phrase.debut_s).chain(phrase.mots.iter().flat_map(|m| [m.debut_s, m.fin_s])).chain([phrase.fin_s]).collect();
        assert!(instants.is_sorted() && instants[0] >= 0.0 && phrase.fin_s <= duree_s, "{instants:?}");
    }
}

#[test]
fn un_mot_commence_a_une_espace_et_garde_sa_ponctuation() {
    let octets = resultat("fr", &[(0, 3000, &[(b"[_BEG_]", 0, 0), (b" Aujourd", 0, 400), (b"'", 400, 500), (b"hui", 500, 900), (b",", 900, 1000), (b" 25", 1000, 1500), (b" jours", 1500, 2600), (b".", 2600, 3000), (b"[_TT_150]", 3000, 3000)])]);
    let entendu = lire(&octets, &[], 10.0).unwrap();
    assert_eq!(entendu.langue, Some(Langue::Fr));
    assert_eq!(entendu.phrases.iter().map(Phrase::texte).collect::<Vec<_>>(), ["Aujourd'hui, 25 jours."]);
    assert_eq!(mots(&entendu.phrases[0]), [("Aujourd'hui,", 0.0, 1.0), ("25", 1.0, 1.5), ("jours.", 1.5, 3.0)]);
}

/// « été », « Привет », « नमस्ते » et un émoji, coupés au milieu d'une lettre : le fichier n'est plus de l'UTF-8.
#[test]
fn une_lettre_coupee_entre_deux_jetons_se_retrouve_entiere() {
    for (langue, texte) in [("fr", " Un été 😀 à Nîmes"), ("ru", " Привет всем"), ("hi", " नमस्ते दोस्तों"), ("ar", " مرحبا بالجميع")] {
        for coupe in 1..texte.len() {
            let (a, b) = texte.as_bytes().split_at(coupe);
            let octets = resultat(langue, &[(0, 2000, &[(a, 0, 1000), (b, 1000, 2000)])]);
            assert_eq!(std::str::from_utf8(&octets).is_ok(), texte.is_char_boundary(coupe));
            let entendu = lire(&octets, &[], 2.0).unwrap();
            assert_eq!(entendu.phrases[0].texte(), texte.trim(), "coupé à {coupe}");
            assert_eq!(entendu.langue.unwrap().code(), langue);
            en_ordre(&entendu.phrases, 2.0);
        }
    }
}

/// Le texte du segment lui-même est coupé, quand la lettre l'est entre deux segments ; ou il porte déjà la marque d'une lettre perdue.
#[test]
fn aucune_lettre_perdue_ne_se_montre() {
    let octets = resultat("fr", &[(0, 1000, &[(b" caf\xc3", 0, 1000)]), (1000, 2000, &[(b"\xa9 noir", 1000, 2000)]), (2000, 3000, &[(" l\u{fffd}ait".as_bytes(), 2000, 3000)])]);
    let textes: Vec<String> = lire(&octets, &[], 3.0).unwrap().phrases.iter().map(Phrase::texte).collect();
    assert_eq!(textes, ["caf", "noir", "lait"]);
}

#[test]
fn les_instants_sont_ramenes_dans_l_ordre_et_dans_la_video() {
    let octets = resultat("fr", &[(500, 9000, &[(b" un", -300, 700), (b" deux", 600, 400), (b" trois", 2000, 8000), (b" quatre", 1500, 99_000)])]);
    let entendu = lire(&octets, &[], 4.0).unwrap();
    en_ordre(&entendu.phrases, 4.0);
    assert_eq!((entendu.phrases[0].debut_s, entendu.phrases[0].fin_s), (0.5, 4.0));
    // Aucun mot ne passe en un instant : deux mots au même moment ne se suivraient plus à l'écran.
    assert!(entendu.phrases[0].mots.iter().all(|m| m.fin_s > m.debut_s), "{:?}", mots(&entendu.phrases[0]));
}

#[test]
fn sans_instant_de_mot_le_temps_se_partage() {
    let octets = br#"{"result":{"language":"fr"},"transcription":[{"offsets":{"from":0,"to":1000},"text":" oui voila","tokens":[{"text":" oui voila"}]},{"offsets":{"from":1000,"to":2000},"text":" bon"}]}"#;
    let phrases = lire(octets, &[], 2.0).unwrap().phrases;
    assert_eq!(mots(&phrases[0]), [("oui", 0.0, 0.375), ("voila", 0.375, 1.0)]);
    assert_eq!(mots(&phrases[1]), [("bon", 1.0, 2.0)]);
}

#[test]
fn ce_qui_n_est_dit_par_personne_s_en_va() {
    let octets = resultat("en", &[(0, 2000, &[(b" Thank you.", 0, 2000)]), (2000, 4000, &[(b" ...", 2000, 4000)]), (4000, 5000, &[("♪ ♪".as_bytes(), 4000, 5000)])]);
    let entendu = lire(&octets, &[0.0..2.05], 5.0).unwrap();
    // Personne ne parle : la langue reconnue ne veut rien dire.
    assert_eq!((entendu.phrases.len(), entendu.langue), (0, None));
    // La même phrase, sur du son, reste.
    assert_eq!(lire(&octets, &[], 5.0).unwrap().phrases.len(), 1);
}

#[test]
fn les_bords_d_une_phrase_sortent_du_silence() {
    // whisper la fait commencer six secondes trop tôt et finir trop tard.
    let octets = resultat("fr", &[(0, 12_000, &[(b" Bonjour", 0, 4000), (b" tous", 7000, 8000), (b".", 8000, 12_000)])]);
    let phrases = lire(&octets, &[0.0..6.0, 9.5..f64::INFINITY], 20.0).unwrap().phrases;
    en_ordre(&phrases, 20.0);
    assert_eq!((phrases[0].debut_s, phrases[0].fin_s), (6.0, 9.5));
    assert_eq!(phrases[0].mots[0].debut_s, 6.0);
}

#[test]
fn une_phrase_trop_longue_se_decoupe_entre_deux_mots_et_un_mot_geant_en_morceaux() {
    let longue = " mot".repeat(600);
    let geant = format!(" {}", "a".repeat(2500));
    let octets = resultat("fr", &[(0, 60_000, &[(longue.as_bytes(), 0, 60_000)]), (60_000, 70_000, &[(geant.as_bytes(), 60_000, 70_000)])]);
    let phrases = lire(&octets, &[], 70.0).unwrap().phrases;
    en_ordre(&phrases, 70.0);
    assert!(phrases.iter().all(|p| p.texte().chars().count() <= PHRASE_CARACTERES));
    assert_eq!(phrases.iter().map(|p| p.mots.iter().filter(|m| m.texte == "mot").count()).sum::<usize>(), 600);
    assert_eq!(phrases.iter().map(|p| p.texte().matches('a').count()).sum::<usize>(), 2500);
    assert_eq!(phrases.len(), 3 + 3);
}

#[test]
fn une_langue_hors_de_la_liste_ne_se_dit_pas() {
    assert_eq!(lire(&resultat("ja", &[(0, 1000, &[("こんにちは".as_bytes(), 0, 1000)])]), &[], 1.0).unwrap().langue, None);
}

#[test]
fn un_fichier_qui_n_est_pas_celui_de_whisper_n_est_pas_lu() {
    for faux in [&b""[..], b"{", b"[]", b"{}", br#"{"result":{"language":"fr"},"transcription":[{"text":"x"}]}"#, br#"{"result":{"language":3},"transcription":[]}"#] {
        assert!(lire(faux, &[], 1.0).is_none(), "{}", String::from_utf8_lossy(faux));
    }
    assert!(lire(&resultat("fr", &[]), &[], 1.0).unwrap().phrases.is_empty());
}
