//! De la voix au fichier `.srt` : un montage écouté, sous-titré, exporté, puis relu contre le son de la vidéo exportée.
use super::entendre::{Dictee, FINI};
use super::*;
use crate::essais::paroles::sous_titres::relire;
use crate::essais::plateau::fabriquer;
use crate::essais::studio::{ecouter, note, F};
use regie_formats::Travail;

/// Cinq secondes : le fichier de 1 à 3,6 s, puis de 6 à 9 s, une fois et quart plus vite.
fn monter(dictee: &Dictee) -> u32 {
    let scene = dictee.scene();
    let depart = scene.montage().plans[0].id.clone();
    let un = |id: &str, debut_s: f64, duree_s: f64, vitesse: f64| json!({ "quoi": "poser_plan", "plan": avec(plan(id, debut_s, duree_s), json!({ "media": "prise", "vitesse": vitesse })), "rang": null });
    scene.changer("ajouter", json!([un("a", 1.0, 2.6, 1.0), un("b", 6.0, 2.4, 1.25), { "quoi": "retirer_plan", "id": depart }])).unwrap();
    assert_eq!(scene.montage().duree_s(), 5.0);
    150
}

/// `(début, fin, texte)` du fichier `.srt`, et le son de la vidéo.
fn exporter(dictee: &Dictee, images: u32) -> (Vec<(f64, f64, String)>, Vec<f32>) {
    let travail = dictee.atelier.demander_l_export("jardin", json!({ "srt": true })).unwrap();
    dictee.atelier.dessiner(&travail, images);
    assert_eq!(dictee.scene().banc.fin(&travail), FINI);
    let srt = fs::read_to_string(dictee.atelier.place("jardin-finale.srt")).unwrap();
    let lus = relire(&srt).into_iter().map(|(de, a, lignes)| (de, a, lignes.join(" "))).collect();
    (lus, ecouter(&dictee.atelier.place("jardin-finale.mp4")))
}

/// Où cette note sonne : le premier et le dernier instant où elle vaut au moins la moitié de son plus fort, au centième de seconde.
fn sonne(son: &[f32], frequence: f64) -> (f64, f64) {
    let forces: Vec<(f64, f64)> = (0..(son.len() as f64 / F * 100.0) as usize - 2).map(|pas| pas as f64 / 100.0).map(|t| (t, note(son, frequence, t, t + 0.02))).collect();
    let fort = forces.iter().map(|(_, force)| *force).fold(0.0, f64::max);
    let forts: Vec<f64> = forces.into_iter().filter(|(_, force)| *force > fort / 2.0).map(|(t, _)| t).collect();
    (forts[0], forts[forts.len() - 1] + 0.02)
}

/// La voix est faite de deux notes, une par phrase. Ce que whisper en dit est daté sur le son que Régie lui a donné.
#[test]
fn les_sous_titres_exportes_tombent_sur_la_voix() {
    let dictee = Dictee::prete(|_| ());
    let voix = "aevalsrc=0.3*sin(2*PI*600*t)*between(t\\,2\\,3)+0.3*sin(2*PI*1500*t)*between(t\\,7\\,8.5):s=48000:d=10";
    dictee.atelier.ajouter("prise", "prise.mp4", Genre::Video, &format!("-f lavfi -i color=gray:s=64x64:r=25:d=10 -f lavfi -i {voix} -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le -f mov"));
    let images = monter(&dictee);
    dictee.entendra(1, &[(1000, 2000, " Les semis"), (6000, 7500, " au jardin")]);
    assert_eq!(dictee.fin(&dictee.ecrire(false).unwrap()), FINI);
    let entendu = ecouter(&dictee.faux("1.wav"));
    let (lus, son) = exporter(&dictee, images);
    assert_eq!(lus.iter().map(|(.., texte)| texte.as_str()).collect::<Vec<_>>(), ["Les semis", "au jardin"]);
    let pres = |a: f64, b: f64| (a - b).abs() < 0.1;
    for ((de, a, texte), (frequence, dit)) in lus.iter().zip([(600.0, (1.0, 2.0)), (1500.0, (6.0, 7.5))]) {
        let (donne, sorti) = (sonne(&entendu, frequence), sonne(&son, frequence));
        assert!(pres(donne.0, dit.0) && pres(donne.1, dit.1), "{texte} : donné à whisper de {donne:?}");
        assert!(pres(*de, sorti.0) && pres(*a, sorti.1), "{texte} : écrit de {de} à {a}, entendu de {sorti:?}");
    }
}

/// Le vrai whisper et une vraie voix, dans un montage coupé et accéléré.
/// `REGIE_MODELE=<le modèle> cargo test --offline -p regie-commandes -- --ignored vraie_voix_montee --nocapture`
#[test]
#[ignore = "demande whisper-cli, son modèle de 1,6 Go et `say`"]
fn une_vraie_voix_montee_donne_des_sous_titres_a_leur_place() {
    let modele = std::env::var_os("REGIE_MODELE").expect("REGIE_MODELE : le chemin du modèle");
    let dictee = Dictee::prete(|p| p.whisper = Some("whisper-cli".into()));
    let place = dictee.scene().banc.chemin(&format!("ordi/modeles/{}", crate::essais::paroles::NOM));
    fs::remove_file(&place).unwrap();
    std::os::unix::fs::symlink(modele, place).unwrap();
    let voix = |nom: &str, texte: &str| {
        let sortie = dictee.faux(nom);
        assert!(std::process::Command::new("say").args(["-v", "Thomas", "-o"]).arg(&sortie).arg(texte).status().unwrap().success());
        sortie
    };
    let (un, deux) = (voix("un.aiff", "Bonjour à tous."), voix("deux.aiff", "On plante des radis."));
    let monte = dictee.faux("monte.wav");
    let filtre = "[0]adelay=2000:all=1[a];[1]adelay=6500:all=1[b];[a][b]amix=inputs=2:normalize=0,apad=whole_dur=10,atrim=end=10";
    fabriquer(&monte, &format!("-i {} -i {} -filter_complex {filtre}", un.display(), deux.display()));
    dictee.atelier.ajouter("prise", "prise.mp4", Genre::Video, &format!("-f lavfi -i color=gray:s=64x64:r=25:d=10 -i {} -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le -f mov", monte.display()));
    let images = monter(&dictee);
    let Travail { id, .. } = dictee.ecrire(false).unwrap();
    let debut = std::time::Instant::now();
    while !matches!(dictee.scene().banc.travaux().into_iter().find(|t| t.id == id).unwrap().etat, regie_formats::EtatTravail::Fini { .. } | regie_formats::EtatTravail::Echec { .. }) {
        assert!(debut.elapsed().as_secs() < 600);
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let (lus, _) = exporter(&dictee, images);
    println!("{:.1} s d'écoute : {lus:?}", debut.elapsed().as_secs_f64());
    let ou = |mot: &str| lus.iter().find(|(.., texte)| texte.to_lowercase().contains(mot)).unwrap_or_else(|| panic!("{mot} : {lus:?}")).0;
    // La voix de `say` part quelques centièmes après le début de son fichier : 1 s, et 2,6 + 0,5 / 1,25.
    assert!((ou("bonjour") - 1.0).abs() < 0.4 && (ou("plante") - 3.0).abs() < 0.4, "{lus:?}");
}
