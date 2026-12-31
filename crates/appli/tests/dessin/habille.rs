//! Un montage habillé, exporté par la vraie page : chaque effet se relit dans la vidéo finie, à côté du film et des polices livrées.
use super::*;
use regie_formats::MontageLu;
use serde_json::{from_str, to_value, Value};
use std::ops::Range;

const L: usize = 720;
const H: usize = 1280;
/// Deux secondes d'une mire qui bouge, puis deux secondes d'un carré orange de `CARRE` points au milieu d'un fond bleu.
const FILM: &str = "-f lavfi -i testsrc2=s=720x1280:r=30:d=2 -f lavfi -i color=c=0x102060:s=720x1280:r=30:d=2,drawbox=x=240:y=520:w=240:h=240:color=0xffa000:t=fill -filter_complex [0]format=yuv420p[a];[1]format=yuv420p[b];[a][b]concat,";
const CARRE: f64 = 240.0;
/// Images de la vidéo finie : le premier plan seul, le milieu de la transition, le second plan sous ses textes, puis sans.
const VUES: [usize; 4] = [15, 45, 63, 87];
/// Ce que le film montre à l'image 15 du premier plan, à la coupe, et à l'entrée du second.
const DU_FILM: [usize; 3] = [15, 45, 75];
const TITRE: &str = "Semer en mars";
const PHRASE: &str = "Les tomates d'abord";

type Image = Vec<[u8; 3]>;

fn lire<const N: usize>(film: &Path, rangs: [usize; N]) -> [Image; N] {
    let choix = rangs.map(|n| format!("eq(n\\,{n})")).join("+");
    let rendu = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(film).args(["-vf", &format!("select={choix},format=rgb24"), "-fps_mode", "passthrough", "-f", "rawvideo", "-"]).output().unwrap();
    let images: Vec<Image> = rendu.stdout.as_chunks().0.chunks(L * H).map(<[_]>::to_vec).collect();
    images.try_into().unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&rendu.stderr)))
}

/// En moyenne, sur 255, entre ces colonnes.
fn ecart(une: &Image, autre: &Image, colonnes: Range<usize>) -> f64 {
    let points = || (0..H).flat_map(|y| colonnes.clone().map(move |x| y * L + x)).flat_map(|i| (0..3).map(move |c| (i, c)));
    points().map(|(i, c)| f64::from(une[i][c].abs_diff(autre[i][c]))).sum::<f64>() / points().count() as f64
}

/// Largeur, hauteur et nombre des points blancs, entre ces lignes.
fn encre(image: &Image, lignes: Range<usize>) -> [f64; 3] {
    let blancs: Vec<(usize, usize)> = lignes.flat_map(|y| (0..L).map(move |x| (x, y))).filter(|(x, y)| { let [r, _, b] = image[y * L + x]; r > 128 && b > 128 }).collect();
    let etendue = |de: fn(&(usize, usize)) -> usize| blancs.iter().map(de).max().map_or(0, |max| max + 1 - blancs.iter().map(de).min().unwrap());
    [etendue(|p| p.0), etendue(|p| p.1), blancs.len()].map(|n| n as f64)
}

/// La même mesure d'un texte que la page écrit seule, sans passer par l'éditeur, dans cette police livrée.
fn modele(fenetre: &WebviewWindow, police: &str, texte: &str, taille: f64) -> [f64; 3] {
    demander(fenetre, &format!("globalThis.modele = null; (async () => {{
        document.fonts.add(await new FontFace('essai-{police}', await (await fetch('/polices/{police}.woff2')).arrayBuffer()).load());
        const c = new OffscreenCanvas({L}, 300).getContext('2d');
        c.fillStyle = '#102060'; c.fillRect(0, 0, {L}, 300);
        c.fillStyle = '#ffffff'; c.font = '400 {taille}px essai-{police}'; c.textAlign = 'center'; c.fillText({texte:?}, {L} / 2, 180);
        const {{ data }} = c.getImageData(0, 0, {L}, 300);
        const blancs = Array.from({{ length: data.length / 4 }}, (_, i) => i).filter((i) => data[4 * i] > 128 && data[4 * i + 2] > 128);
        const etendue = (places) => places.reduce((a, b) => Math.max(a, b)) - places.reduce((a, b) => Math.min(a, b)) + 1;
        globalThis.modele = [etendue(blancs.map((i) => i % {L})), etendue(blancs.map((i) => Math.floor(i / {L}))), blancs.length];
    }})(); 0")).unwrap();
    attendre(&format!("le modèle en {police}"), || from_str::<Option<[f64; 3]>>(&demander(fenetre, "globalThis.modele")?).ok()?)
}

fn dans_sa_police(fenetre: &WebviewWindow, vu: [f64; 3], police: &str, texte: &str, taille: f64) {
    let loin = |modele: [f64; 3]| vu.iter().zip(modele).map(|(vu, voulu)| (vu / voulu - 1.0).abs()).fold(0.0, f64::max);
    let [sien, secours] = [police, "inter"].map(|une| loin(modele(fenetre, une, texte, taille)));
    println!("« {texte} » : à {:.1} % de {police}, à {:.0} % d'Inter", 100.0 * sien, 100.0 * secours);
    assert!(sien < 0.06 && secours > 0.2, "{vu:?}");
}

/// Côte à côte, pour l'œil.
fn garder(finale: &Path) {
    let choix = VUES.map(|n| format!("eq(n\\,{n})")).join("+");
    std::fs::create_dir_all("../../.cache/essais").unwrap();
    let rendu = Command::new("ffmpeg").args(["-v", "error", "-y", "-i"]).arg(finale).args(["-vf", &format!("select={choix},tile=4x1"), "-frames:v", "1", "../../.cache/essais/montage-habille.png"]).status().unwrap();
    assert!(rendu.success());
}

fn habiller(regie: &Regie, video: &Id) {
    let Reponse::LireMontage(MontageLu::Ouvert { vu }) = agir(regie, json!({ "type": "lire_montage", "video": video })) else { panic!() };
    let plan = |change: Value| {
        let mut plan = to_value(&vu.montage.plans[0]).unwrap();
        plan.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        plan
    };
    let style = |police: &str, taille: f64| json!({ "police": police, "gras": false, "taille": taille, "couleur": "#ffffff", "contour": null, "fond": null, "alignement": "centre", "largeur": 1.0 });
    let mots: Vec<Value> = PHRASE.split(' ').zip([3.0, 3.2, 3.4]).map(|(mot, de)| json!({ "debut_s": de, "fin_s": de + 0.2, "texte": mot })).collect();
    agir(regie, json!({ "type": "changer_montage", "video": video, "revision": vu.montage.revision, "geste": "texte", "aimant": true, "changements": [
        { "quoi": "poser_plan", "rang": null, "plan": plan(json!({ "duree_s": 1.5, "transition": { "sorte": "volet", "duree_s": 0.6 } })) },
        { "quoi": "poser_plan", "rang": 1, "plan": plan(json!({ "id": "second", "debut_s": 2.5, "duree_s": 1.5, "mouvement": { "de": 1.0, "a": 1.5 } })) },
        { "quoi": "poser_dessus", "rang": null, "dessus": { "id": "titre", "debut_s": 2.0, "duree_s": 0.6, "x": 0.0, "y": -0.3, "rotation": 0.0, "opacite": 1.0, "arrivee": "aucune", "depart": "aucune", "contenu": { "sorte": "texte", "texte": TITRE, "style": style("caveat", 180.0) } } },
        { "quoi": "style_sous_titres", "style": style("jetbrains-mono", 81.0), "hauteur": 0.18, "mot_par_mot": false },
        { "quoi": "poser_phrases", "media": vu.montage.plans[0].media, "phrases": [{ "id": "phrase", "debut_s": 3.0, "fin_s": 3.6, "mots": mots, "corrigee": false }] },
    ] }));
}

pub fn scene(fenetre: &WebviewWindow, regie: &Regie, dossier: &Path) {
    let film = filmer(regie, dossier, "verger", FILM);
    habiller(regie, &film.video);
    let etat = fini(regie, &lancer(regie, &film, "720p"));
    assert!(matches!(etat, EtatTravail::Fini { .. }), "{etat:?}");
    garder(&film.finale);
    let [seul, melee, ecrite, nue] = lire(&film.finale, VUES);
    let [attendue, avant, apres] = lire(&film.depart, DU_FILM);

    let [juste, gauche, droite] = [ecart(&seul, &attendue, 0..L), ecart(&melee, &avant, 0..L / 2 - 20), ecart(&melee, &apres, L / 2 + 20..L)];
    println!("hors transition, à {juste:.1} du film ; au milieu du volet, {gauche:.1} à gauche et {droite:.1} à droite");
    // La mire bouge de 2 à 3 d'une image à la suivante ; d'un plan à l'autre, il y a plus de 100.
    // Sans carte graphique, Chromium garde 95 % du bleu : l'image juste y est à 2,9, et ses voisines à 4,5.
    let admis = if cfg!(windows) { 3.5 } else { 1.5 };
    assert!(juste < admis && gauche < admis && droite < admis);

    let grossi = |image: &Image| image[H / 2 * L..][..L].iter().filter(|[r, _, b]| *r > 128 && *b < 128).count() as f64 / CARRE;
    println!("le mouvement : {:.2} puis {:.2} fois", grossi(&ecrite), grossi(&nue));
    assert!((grossi(&ecrite) - 1.2).abs() < 0.02 && (grossi(&nue) - 1.467).abs() < 0.02);

    dans_sa_police(fenetre, encre(&ecrite, 0..H / 2), "caveat", TITRE, 120.0);
    dans_sa_police(fenetre, encre(&ecrite, H / 2..H), "jetbrains-mono", PHRASE, 54.0);
    assert_eq!(encre(&nue, 0..H), [0.0; 3], "un texte reste après sa fin");
}
