//! Le son d'une vidéo exportée, réécouté note par note : chaque piste a la sienne.
use super::export_page::FINI;
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::{fabriquer, programmes};
use crate::essais::studio::{db, ecouter, note, F};
use regie_formats::Partie;

/// Un son de la bibliothèque, fabriqué par ce filtre de FFmpeg.
fn ranger(banc: &Banc, id: &str, duree_s: f64, filtre: &str) {
    changer_l_element(banc, id, |e| (e.titre, e.fichier, e.mesures) = (id.into(), format!("{id}.wav"), Some(mesures(duree_s)))).unwrap();
    fabriquer(&banc.chemin(&format!("Regie/Bibliothèque/Musiques/{id}.wav")), &format!("-f lavfi -i {filtre}"));
}

/// Huit secondes d'image, et ce son.
fn atelier(son: &str) -> Atelier {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("prise", "prise.mp4", Genre::Video, &format!("-f lavfi -i color=gray:s=320x180:r=25:d=8 -f lavfi -i {son} -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le -f mov"));
    let depart = atelier.scene.montage().plans[0].id.clone();
    let prise = avec(plan("prise", 0.0, 8.0), json!({ "media": "prise" }));
    atelier.scene.changer("remplacer", json!([{ "quoi": "poser_plan", "plan": prise, "rang": null }, { "quoi": "retirer_plan", "id": depart }])).unwrap();
    atelier
}

fn poser(piste: &str, id: &str, morceau: &str, reglages: Value) -> Value {
    json!({ "quoi": "poser_son", "piste": piste, "son": avec(partie(id, morceau), reglages) })
}

fn entendre(atelier: &Atelier) -> Vec<f32> {
    assert_eq!(atelier.mener("jardin", 240), FINI);
    let son = ecouter(&atelier.place("jardin-finale.mp4"));
    assert!((son.len() as f64 / F - 8.0).abs() < 0.05, "{}", son.len());
    son
}

const SILENCE: &str = "anullsrc=r=48000:cl=stereo:d=8";

#[test]
fn chaque_son_s_entend_a_sa_place_a_son_volume_et_a_sa_vitesse() {
    // On parle de 3 à 5 s.
    let atelier = atelier("aevalsrc=0.3*sin(2*PI*440*t)*between(t\\,3\\,5):s=48000:d=8");
    let banc = &atelier.scene.banc;
    ranger(banc, "fond", 8.0, "sine=f=1000:d=8:r=48000");
    ranger(banc, "coupe", 8.0, "sine=f=2000:d=8:r=48000");
    ranger(banc, "vite", 4.8, "aevalsrc=0.125*sin(2*PI*(500+1000*gte(t\\,2.4))*t):s=48000:d=4.8");
    ranger(banc, "lent", 1.6, "sine=f=3000:d=1.6:r=48000");
    atelier.scene.changer("ajouter", json!([
        poser_piste("fond", "musique"), poser("fond", "f", "fond", json!({ "volume": -19.0, "baisse_db": 10.0 })),
        { "quoi": "poser_piste", "id": "coupe", "sorte": "musique", "coupee": true }, poser("coupe", "c", "coupe", json!({ "volume": 0.0 })),
        poser_piste("vitesses", "musique"), poser("vitesses", "v", "vite", json!({ "volume": -12.0, "vitesse": 1.2, "depart_s": 2.4 })),
        // Le même, à la même vitesse, mais dont la hauteur suit.
        poser("vitesses", "h", "vite", json!({ "volume": -12.0, "vitesse": 1.2, "depart_s": 2.4, "garder_hauteur": false, "debut_s": 3.0 })),
        poser("vitesses", "l", "lent", json!({ "volume": -12.0, "vitesse": 0.8, "garder_hauteur": false, "debut_s": 5.5 })),
    ])).unwrap();
    // Un fichier remplacé par un plus court : ce qui part après sa fin ne s'entend pas, et n'empêche rien.
    atelier.scene.poser_sans_page(|montage| {
        let parties = &mut montage.pistes.last_mut().unwrap().parties;
        let trop_loin = Partie { id: nouvel_id(), depart_s: 1.7, ..parties.iter().find(|p| p.id.as_str() == "l").unwrap().clone() };
        parties.push(trop_loin);
    }).unwrap();
    let son = entendre(&atelier);
    let niveau = |frequence: f64, de_s: f64, a_s: f64| db(note(&son, frequence, de_s, a_s));
    // La musique descend de ce qu'on a demandé sous la voix, et remonte après.
    let (libre, sous_la_voix, apres) = (niveau(1000.0, 1.0, 2.0), niveau(1000.0, 3.6, 4.6), niveau(1000.0, 7.0, 7.8));
    assert!((libre - sous_la_voix - 10.0).abs() < 0.5 && (libre - apres).abs() < 0.5, "{libre} {sous_la_voix} {apres}");
    // Une voix faite à 0,3 contre une musique faite à un huitième, 19 dB plus bas.
    assert!((niveau(440.0, 3.6, 4.6) - libre - db(0.3 / 0.125) - 19.0).abs() < 0.5);
    // La piste coupée se tait. Les vitesses : deux secondes chacune, l'une à sa hauteur, l'autre dont la hauteur suit.
    let absent = |frequence, de_s, a_s| niveau(frequence, de_s, a_s) < libre - 30.0;
    assert!(absent(2000.0, 1.0, 7.0));
    // Partie de la moitié de son fichier, elle va jusqu'au bout de ses deux secondes.
    let juste = |frequence, de_s, a_s| (niveau(frequence, de_s, a_s) - libre - 7.0).abs() < 0.5;
    assert!(juste(1500.0, 0.2, 1.8) && juste(1500.0, 1.65, 1.95) && absent(1800.0, 0.2, 1.8) && absent(1500.0, 2.1, 2.9));
    assert!(juste(1800.0, 3.2, 4.8) && absent(1500.0, 3.2, 4.8));
    assert!(juste(2400.0, 5.7, 7.3) && absent(3000.0, 5.7, 7.3) && absent(2400.0, 7.6, 7.95));
}

#[test]
fn un_montage_sans_aucun_son_donne_une_piste_de_silence() {
    let atelier = atelier(SILENCE);
    let prise = avec(plan("prise", 0.0, 8.0), json!({ "media": "prise", "muet": true }));
    atelier.scene.changer("couper", json!([{ "quoi": "poser_plan", "plan": prise, "rang": null }])).unwrap();
    assert!(entendre(&atelier).iter().all(|x| x.abs() < 1e-4));
    assert!(atelier.scene.banc.fiche(&atelier.scene.id).musique.deja.is_empty());
}

/// Un clic seul dans huit secondes de silence n'atteint pas le niveau des réseaux, si fort qu'on le monte. Rien n'est cassé pour autant.
#[test]
fn un_seul_bruit_bref_ne_fait_pas_echouer_l_export() {
    let atelier = atelier(SILENCE);
    ranger(&atelier.scene.banc, "clic", 1.0, "aevalsrc=0.5*sin(2*PI*1000*t)*between(t\\,0.5\\,0.505):s=48000:d=1");
    atelier.scene.changer("ajouter", json!([poser_piste("p", "bruitage"), poser("p", "c", "clic", json!({ "debut_s": 3.0 }))])).unwrap();
    let son = entendre(&atelier);
    let fort = son.iter().fold(0f32, |fort, x| fort.max(x.abs()));
    assert!((0.3..0.9).contains(&fort), "{fort}");
}
