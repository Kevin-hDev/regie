//! Les paroles d'une vidéo montée : l'écran et la recherche y lisent ses sous-titres, à leur place dans le montage.
use super::entendre::{phrase, Dictee};
use super::*;
use regie_formats::{ParolesVues, Trouvaille};

fn vues(dictee: &Dictee) -> ParolesVues {
    let Reponse::Paroles(vues) = dictee.scene().banc.ok(json!({ "type": "paroles", "video": dictee.scene().id })) else { unreachable!() };
    vues
}

fn trouvees(dictee: &Dictee, texte: &str) -> Vec<(String, f64)> {
    let Reponse::Rechercher(trouvees) = dictee.scene().banc.ok(json!({ "type": "rechercher", "texte": texte })) else { unreachable!() };
    trouvees.into_iter().filter_map(|t| match t {
        Trouvaille::Parole { extrait, instant_s, .. } => Some((extrait, instant_s)),
        _ => None,
    }).collect()
}

#[test]
fn les_sous_titres_du_montage_passent_devant_l_ecoute_de_la_video() {
    let dictee = Dictee::parlante();
    dictee.entendra(1, &[(0, 1000, " Le film de départ")]);
    let Reponse::Ecouter(travail) = dictee.scene().banc.ok(json!({ "type": "ecouter", "video": dictee.scene().id, "langue": null })) else { unreachable!() };
    dictee.fin(&travail);
    // Un montage sans sous-titres : l'écoute de la vidéo.
    assert_eq!((vues(&dictee).du_montage, trouvees(&dictee, "départ")), (None, vec![("Le film de départ".to_owned(), 0.0)]));

    // « prise » se voit dès la deuxième seconde du montage, à partir de sa première ; puis de sa sixième, accélérée.
    let phrases = [phrase("a", 1.5, 2.5, "Les semis", true), phrase("c", 4.0, 5.0, "coupé au montage", false), phrase("b", 7.0, 8.0, "au jardin", false)];
    dictee.scene().changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": "prise", "phrases": phrases }])).unwrap();
    let lues = vues(&dictee);
    let du_montage: Vec<_> = lues.du_montage.unwrap().into_iter().map(|p| (p.id.to_string(), (p.debut_s * 1000.0).round(), (p.fin_s * 1000.0).round(), p.corrigee)).collect();
    assert_eq!(du_montage, [("a".to_owned(), 2500.0, 3500.0, true), ("b".to_owned(), 4800.0, 5600.0, false)]);
    assert_eq!(lues.ecoute.unwrap().phrases.len(), 1);
    assert_eq!((trouvees(&dictee, "semis"), trouvees(&dictee, "départ"), trouvees(&dictee, "coupé")), (vec![("Les semis".to_owned(), 2.5)], vec![], vec![]));

    // Un montage illisible se dit en l'ouvrant ; ici, il ne cache pas l'écoute.
    fs::write(dictee.scene().fichier(), "{ abîmé").unwrap();
    assert_eq!((vues(&dictee).du_montage, trouvees(&dictee, "départ").len()), (None, 1));
}
