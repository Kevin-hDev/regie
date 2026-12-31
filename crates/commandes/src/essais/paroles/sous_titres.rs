//! Des phrases aux sous-titres : où ça se coupe, combien de temps ça reste, et ce que le fichier en dit.
use crate::paroles::en_sous_titres;
use regie_formats::bornes::{SOUS_TITRE_LIGNES, SOUS_TITRE_LIGNE_CARACTERES, SOUS_TITRE_LIGNE_MIN, SOUS_TITRE_MAX_S, SOUS_TITRE_MIN_S};
use regie_formats::{FormatSousTitres, Id, MotDit, Phrase};

/// Chaque mot dure `pas` secondes, sans pause ; « | » en marque une d'une seconde.
fn phrase(debut_s: f64, pas: f64, texte: &str) -> Phrase {
    let (mut ici, mut mots) = (debut_s, Vec::new());
    for mot in texte.split_whitespace() {
        if mot == "|" {
            ici += 1.0;
        } else {
            mots.push(MotDit { debut_s: ici, fin_s: ici + pas, texte: mot.into() });
            ici += pas;
        }
    }
    Phrase { id: Id::try_from("p".to_owned()).unwrap(), debut_s, fin_s: ici, mots, corrigee: false }
}

/// `(début, fin, lignes)`, relus du fichier comme le ferait un lecteur.
pub(in crate::essais) fn relire(srt: &str) -> Vec<(f64, f64, Vec<&str>)> {
    let instant = |texte: &str| {
        let nombres: Vec<f64> = texte.split([':', ',']).map(|n| n.parse().unwrap()).collect();
        nombres[0] * 3600.0 + nombres[1] * 60.0 + nombres[2] + nombres[3] / 1000.0
    };
    srt.split("\n\n").filter(|b| !b.is_empty()).enumerate().map(|(rang, bloc)| {
        let mut lignes = bloc.lines();
        assert_eq!(lignes.next(), Some((rang + 1).to_string().as_str()));
        let (de, a) = lignes.next().unwrap().split_once(" --> ").unwrap();
        (instant(de), instant(a), lignes.collect())
    }).collect()
}

fn titres(phrases: &[Phrase]) -> Vec<(f64, f64, Vec<String>)> {
    titres_de(phrases, SOUS_TITRE_LIGNE_CARACTERES)
}

fn titres_de(phrases: &[Phrase], ligne: u8) -> Vec<(f64, f64, Vec<String>)> {
    let srt = en_sous_titres(phrases, FormatSousTitres::Srt, ligne);
    let lus = relire(&srt);
    for (rang, (de, a, lignes)) in lus.iter().enumerate() {
        assert!(!lignes.is_empty() && lignes.len() <= SOUS_TITRE_LIGNES && lignes.iter().all(|l| (1..=usize::from(ligne)).contains(&l.chars().count())), "{lignes:?}");
        // Le temps d'être vu, quoi qu'il arrive après lui.
        assert!(a - de >= 0.299 && a - de <= SOUS_TITRE_MAX_S + 1e-9, "{de} {a}");
        assert!(lus.get(rang + 1).is_none_or(|suivant| suivant.0 >= *a), "se chevauchent : {rang}");
    }
    lus.into_iter().map(|(de, a, l)| (de, a, l.into_iter().map(Into::into).collect())).collect()
}

fn textes(phrases: &[Phrase]) -> Vec<String> {
    titres(phrases).into_iter().map(|(_, _, l)| l.join(" / ")).collect()
}

#[test]
fn le_fichier_srt_au_signe_pres() {
    let srt = en_sous_titres(&[phrase(1.25, 0.5, "Bonjour à tous."), phrase(3725.0, 0.5, "La suite & <fin>")], FormatSousTitres::Srt, SOUS_TITRE_LIGNE_CARACTERES);
    assert_eq!(srt, "1\n00:00:01,250 --> 00:00:02,750\nBonjour à tous.\n\n2\n01:02:05,000 --> 01:02:07,000\nLa suite & <fin>\n\n");
}

#[test]
fn le_fichier_vtt_au_signe_pres() {
    let vtt = en_sous_titres(&[phrase(1.25, 0.5, "a & b <i> --> c")], FormatSousTitres::Vtt, SOUS_TITRE_LIGNE_CARACTERES);
    assert_eq!(vtt, "WEBVTT\n\n1\n00:00:01.250 --> 00:00:04.250\na &amp; b &lt;i&gt; --&gt; c\n\n");
}

#[test]
fn ca_se_coupe_aux_pauses_puis_a_la_ponctuation_puis_au_nombre_de_caracteres() {
    // Une pause coupe toujours, même quand tout tiendrait.
    assert_eq!(textes(&[phrase(0.0, 0.3, "On attend | et voilà")]), ["On attend", "et voilà"]);
    // Trop long : la fin de phrase d'abord, même loin du milieu, sinon la virgule.
    let fin = "Voilà qui est dit. Maintenant on prend la bêche et on retourne toute la terre du carré jusqu'au fond";
    assert_eq!(textes(&[phrase(0.0, 0.2, fin)])[0], "Voilà qui est dit.");
    let virgule = "On prend la bêche la plus belle du jardin, puis on retourne toute la terre du carré sans se presser";
    assert_eq!(textes(&[phrase(0.0, 0.2, virgule)])[0], "On prend la bêche la plus belle du jardin,");
    // Aucun signe : au milieu, entre deux mots.
    let rien = "on prend la bêche la plus solide du jardin puis on retourne toute la terre du carré sans se presser";
    assert_eq!(textes(&[phrase(0.0, 0.2, rien)]).join(" ").replace(" / ", " "), rien);
}

#[test]
fn trop_lente_une_phrase_se_coupe_aussi() {
    let lus = titres(&[phrase(0.0, 1.5, "un deux trois quatre cinq six sept huit")]);
    assert!(lus.len() >= 2, "{lus:?}");
}

#[test]
fn court_il_tient_une_seconde_si_la_place_le_permet() {
    let seul = titres(&[phrase(1.0, 0.2, "Oui.")]);
    assert_eq!((seul[0].0, seul[0].1), (1.0, 1.0 + SOUS_TITRE_MIN_S));
    // Le suivant arrive avant : il s'arrête à lui.
    let serres = titres(&[phrase(1.0, 0.2, "Oui."), phrase(1.6, 0.4, "Non merci.")]);
    assert_eq!((serres[0].1, serres[1].0), (1.6, 1.6));
    // Trop tôt pour qu'on ait lu le premier : c'est le suivant qui attend.
    let colles = titres(&[phrase(1.0, 0.2, "Oui."), phrase(1.05, 1.0, "Non merci.")]);
    assert_eq!((colles[0].1, colles[1].0, colles[1].1), (2.0, 2.0, 3.05));
}

/// Deux personnes à la fois, ou un fichier retouché : aucun ne se perd, aucun n'en couvre un autre.
#[test]
fn des_phrases_qui_se_recouvrent_se_suivent() {
    let lus = titres(&[phrase(1.0, 1.0, "Un deux trois"), phrase(2.0, 0.5, "En même temps"), phrase(2.0, 0.5, "Moi aussi")]);
    assert_eq!(lus.iter().map(|(_, _, l)| l[0].as_str()).collect::<Vec<_>>(), ["Un deux trois", "En même temps", "Moi aussi"]);
}

#[test]
fn un_mot_plus_long_qu_une_ligne_ne_se_perd_pas() {
    let geant = "é".repeat(100);
    let lus = textes(&[phrase(0.0, 2.0, &format!("Voici {geant} fin"))]);
    assert_eq!(lus.iter().map(|t| t.matches('é').count()).sum::<usize>(), 100);
    assert!(lus[0].starts_with("Voici") && lus.last().unwrap().ends_with("fin"));
}

#[test]
fn un_signe_isole_reste_avec_son_mot() {
    assert_eq!(textes(&[phrase(0.0, 0.3, "Tu viens ?")]), ["Tu viens\u{a0}?"]);
    // Même au bord d'une ligne.
    let juste = format!("{} viens ? oui", "a".repeat(34));
    assert!(titres(&[phrase(0.0, 0.3, &juste)]).iter().all(|(_, _, l)| l.iter().all(|l| !l.starts_with('?'))));
}

/// Un long discours, à toutes les vitesses : les bornes tiennent, et tous les mots y sont, dans l'ordre.
#[test]
fn rien_ne_se_perd_dans_un_long_discours() {
    let mots: Vec<String> = (0..400).map(|i| format!("{}{}", "m".repeat(1 + i * 7 % 13), if i % 11 == 0 { "," } else if i % 29 == 0 { "." } else { "" })).collect();
    for pas in [0.02, 0.2, 0.45, 2.0] {
        let discours: Vec<Phrase> = mots.chunks(50).enumerate().map(|(rang, m)| phrase(rang as f64 * 50.0 * pas, pas, &m.join(" "))).collect();
        assert_eq!(textes(&discours).join(" ").replace(" / ", " "), mots.join(" "), "{pas}");
    }
}

/// Une vidéo verticale demande des lignes courtes : rien ne se perd, tout se coupe plus souvent.
#[test]
fn des_lignes_plus_courtes_gardent_tous_les_mots() {
    let dites = [phrase(0.0, 0.3, "Une ligne courte se lit d'un coup d'œil, même au milieu d'une image verticale très chargée.")];
    let mots = |ligne: u8| titres_de(&dites, ligne).into_iter().flat_map(|(_, _, l)| l).collect::<Vec<_>>().join(" ");
    assert!(titres_de(&dites, 20).len() > titres_de(&dites, SOUS_TITRE_LIGNE_CARACTERES).len());
    assert_eq!(mots(20), mots(SOUS_TITRE_LIGNE_CARACTERES));
    assert_eq!(mots(SOUS_TITRE_LIGNE_MIN), mots(SOUS_TITRE_LIGNE_CARACTERES));
}
