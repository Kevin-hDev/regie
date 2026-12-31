//! Toutes les transitions et tous les styles de texte, dans une seule vidéo que la vraie page exporte.
//! Une transition que la carte graphique refuse, ou une police qui ne s'ouvre pas, arrête l'export : aucun navigateur d'essai ne le dirait pour celui de l'appli.
use super::*;
use regie_formats::MontageLu;
use serde_json::{from_str, to_value, Value};

const DESSINS: &str = "../../ecrans";
/// Deux secondes d'une mire qui bouge, puis deux secondes d'un carré orange sur fond bleu.
const FILM: &str = "-f lavfi -i testsrc2=s=720x1280:r=30:d=2 -f lavfi -i color=c=0x102060:s=720x1280:r=30:d=2,drawbox=x=240:y=520:w=240:h=240:color=0xffa000:t=fill -filter_complex [0]format=yuv420p[a];[1]format=yuv420p[b];[a][b]concat=n=2,";
const PLAN_S: f64 = 0.6;
const IMAGES_PAR_PLAN: usize = 18;

fn transitions() -> Vec<String> {
    let contrat = std::fs::read_to_string(format!("{DESSINS}/plateforme/contrat/SorteTransition.ts")).unwrap();
    contrat.lines().filter(|l| l.starts_with("export type")).flat_map(|l| l.split('"').skip(1).step_by(2)).map(String::from).collect()
}

/// Une planche des images voulues, pour l'œil : `depart`, puis une par plan.
fn planche(finale: &Path, nom: &str, depart: usize) {
    std::fs::create_dir_all("../../.cache/essais").unwrap();
    let filtre = format!("select=eq(mod(n\\,{IMAGES_PAR_PLAN})\\,{depart}),scale=150:-2,tile=13x4");
    let rendu = Command::new("ffmpeg").args(["-v", "error", "-y", "-i"]).arg(finale).args(["-vf", &filtre, "-frames:v", "1"]).arg(format!("../../.cache/essais/{nom}.png")).status().unwrap();
    assert!(rendu.success());
}

/// « É » en dégradé garde la couleur de son accent : le moteur de l'appli l'effaçait, et ne laissait que le contour sombre.
fn accent_en_couleur(finale: &Path, rang: usize) {
    const LARGEUR: usize = 720;
    let filtre = format!("select=eq(n\\,{})", rang * IMAGES_PAR_PLAN + IMAGES_PAR_PLAN / 2);
    let lu = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(finale).args(["-vf", &filtre, "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]).output().unwrap();
    let premiere = |est: fn(&[u8]) -> bool| lu.stdout.as_chunks::<3>().0.iter().position(|point| est(point)).map(|point| point / LARGEUR).unwrap();
    let contour = premiere(|c| c[0] < 90 && c[1] < 30 && c[2] < 30);
    let jaune = premiere(|c| c[0] > 220 && c[1] > 190 && c[2] < 140);
    assert!(jaune - contour < 15, "accent sans couleur : contour à {contour}, couleur à {jaune}");
}

pub fn scene(regie: &Regie, dossier: &Path) {
    let film = filmer(regie, dossier, "potager", FILM);
    let sortes = transitions();
    let styles: Vec<Value> = from_str(&std::fs::read_to_string(format!("{DESSINS}/ecrans/montage/styles/stylesDeTexte.json")).unwrap()).unwrap();
    assert!(sortes.len() > 40 && styles.len() > 30 && styles.len() <= sortes.len(), "{} transitions, {} styles", sortes.len(), styles.len());
    let Reponse::LireMontage(MontageLu::Ouvert { vu }) = agir(regie, json!({ "type": "lire_montage", "video": film.video })) else { panic!() };
    let premier = to_value(&vu.montage.plans[0]).unwrap();
    let mut changements: Vec<Value> = (0..=sortes.len())
        .map(|rang| {
            let mut plan = premier.clone();
            plan["debut_s"] = json!(if rang % 2 == 0 { 0.7 } else { 2.7 });
            plan["duree_s"] = json!(PLAN_S);
            plan["transition"] = sortes.get(rang).map_or(Value::Null, |sorte| json!({ "sorte": sorte, "duree_s": 0.4 }));
            if rang > 0 {
                plan["id"] = json!(format!("plan{rang}"));
            }
            json!({ "quoi": "poser_plan", "rang": if rang == 0 { None } else { Some(rang) }, "plan": plan })
        })
        .collect();
    changements.extend(styles.iter().zip(0_u32..).map(|(un, rang)| {
        json!({ "quoi": "poser_dessus", "rang": null, "dessus": { "id": format!("texte{rang}"), "debut_s": PLAN_S * f64::from(rang), "duree_s": PLAN_S, "x": 0.0, "y": 0.0, "rotation": 0.0,
            "opacite": 1.0, "arrivee": "aucune", "depart": "aucune", "contenu": { "sorte": "texte", "texte": "Récolte d'été", "style": un["style"] } } })
    }));
    agir(regie, json!({ "type": "changer_montage", "video": film.video, "revision": vu.montage.revision, "geste": "texte", "aimant": true, "changements": changements }));
    let depart = Instant::now();
    let etat = fini(regie, &lancer(regie, &film, "720p"));
    assert!(matches!(etat, EtatTravail::Fini { .. }), "{etat:?}");
    println!("{} transitions et {} styles exportés en {:.1?}", sortes.len(), styles.len(), depart.elapsed());
    accent_en_couleur(&film.finale, styles.iter().position(|un| un["cle"] == "feu").unwrap());
    planche(&film.finale, "tour-transitions", 0);
    planche(&film.finale, "tour-styles", IMAGES_PAR_PLAN / 2);
}
