//! Les images arrêtées : vues entières quel que soit le programme qui a exporté la vidéo, et jamais là où quelque chose bouge.
use super::*;

/// Les cinq façons d'exporter mesurées pour choisir la recette. Celles de VideoToolbox n'existent que sur Mac.
const EXPORTS: &[&str] = &[
    "-c:v libx264 -preset ultrafast",
    "-c:v libx264 -preset ultrafast -b:v 3M -g 30",
    #[cfg(target_os = "macos")]
    "-c:v h264_videotoolbox -b:v 5M",
    #[cfg(target_os = "macos")]
    "-c:v h264_videotoolbox -b:v 10M -g 30",
    #[cfg(target_os = "macos")]
    "-c:v hevc_videotoolbox -b:v 8M -g 60",
];

const VITE: &str = EXPORTS[0];

/// Ce que Régie trouve d'arrêté dans chacune de ces vidéos : son image, et comment elle s'exporte.
fn figes(films: &[(&str, &str)]) -> Vec<Vec<(f64, f64)>> {
    let dossier = tempfile::tempdir().unwrap();
    let (banc, _) = finie(programmes(), "sain.mp4");
    banc.comptes(&[Compte { fige_s: Some(regie_formats::bornes::FIGE_MIN_S), ..compte("a", &[Reseau::Tiktok]) }]);
    banc.mesuree();
    films.iter().zip(2..).map(|((image, export), minute)| {
        let film = dossier.path().join(format!("{minute}.mp4"));
        fabriquer(&film, &format!("-f lavfi -i {image} -pix_fmt yuv420p {export}"));
        banc.remplacer(fs::read(film).unwrap(), minute);
        let controle = banc.mesuree();
        assert_eq!(controle.analyse, EtatAnalyse::Faite, "{image} {export}");
        controle.figes.iter().map(|p| (p.debut_s, p.fin_s)).collect()
    }).collect()
}

/// Un fichier exporté varie un peu d'une image à l'autre, même quand rien ne bouge, et saute à chaque image complète.
#[test]
#[cfg_attr(windows, ignore = "le FFmpeg livré lit ces formats, il ne sait pas les fabriquer")]
fn une_image_arretee_se_voit_entiere_quel_que_soit_l_export() {
    let image = "testsrc2=s=1080x1920:r=30:d=4,noise=alls=8,setpts=PTS+5/TB*gte(T\\,2),fps=30";
    let films: Vec<_> = EXPORTS.iter().map(|export| (image, *export)).collect();
    for (trouve, export) in figes(&films).iter().zip(EXPORTS) {
        assert!(matches!(trouve[..], [(debut, 7.0)] if (1.95..=2.1).contains(&debut)), "{export} : {trouve:?}");
    }
}

#[test]
#[cfg_attr(windows, ignore = "le FFmpeg livré lit ces formats, il ne sait pas les fabriquer")]
fn un_petit_objet_qui_bouge_n_est_jamais_une_image_arretee() {
    let image = "color=gray:s=1080x1920:r=30:d=5,noise=alls=8[fond];color=white:s=40x40:r=30:d=5[objet];[fond][objet]overlay=x=100+20*t:y=900";
    let films: Vec<_> = EXPORTS.iter().map(|export| (image, *export)).collect();
    assert_eq!(figes(&films), vec![Vec::new(); EXPORTS.len()]);
}

/// Un enregistrement d'écran n'a d'images que quand quelque chose change ; un diaporama en a une par seconde.
#[test]
fn courte_lente_ou_irreguliere_une_video_se_lit_pareil() {
    let trouves = figes(&[
        ("color=red:s=108x192:r=30:d=0.3", VITE),
        ("color=red:s=108x192:r=30:d=0.5", VITE),
        ("testsrc2=s=108x192:r=1:d=3", VITE),
        ("testsrc2=s=108x192:r=30:d=5,select=lte(t\\,1)+gte(t\\,4)", "-fps_mode vfr -c:v libx264"),
        ("testsrc2=s=108x192:r=60:d=2,tpad=stop_mode=clone:stop_duration=2", VITE),
    ]);
    let attendus: [&[(f64, f64)]; 5] = [&[], &[(0.0, 0.5)], &[(0.0, 1.0), (1.0, 2.0), (2.0, 3.0)], &[(1.0, 4.0)], &[(2.0, 4.0)]];
    assert_eq!(trouves, attendus);
}

/// Une musique plus longue que l'image, un son qui part avant elle, une seule image sous une musique : le lecteur montre une image arrêtée.
#[test]
fn une_image_plus_courte_que_le_son_reste_arretee_a_l_ecran() {
    let film = |retard: u32, duree_s: f64| format!("sine=r=48000:d=6 -itsoffset {retard} -f lavfi -i testsrc2=s=108x192:r=30:d={duree_s}");
    let trouves = figes(&[(&film(0, 4.0), VITE), (&film(2, 4.0), VITE), (&film(0, 0.03), VITE), (&film(0, 5.8), VITE)]);
    let [fin, debut, seule, presque] = &trouves[..] else { unreachable!() };
    assert!(matches!(fin[..], [(3.9..=4.0, 5.95..=6.05)]), "{fin:?}");
    assert!(matches!(debut[..], [(0.0, 1.95..=2.1)]), "{debut:?}");
    assert!(matches!(seule[..], [(0.0..=0.5, 5.95..=6.05)]), "{seule:?}");
    assert!(presque.is_empty(), "{presque:?}");
}

#[test]
fn un_eclair_coupe_l_arret_en_deux_et_un_clignotement_n_en_est_pas_un() {
    let clignote = |quand: &str| format!("color=gray:s=1080x1920:r=30:d=4,drawbox=x=500:y=900:w=60:h=60:color=white:t=fill:enable={quand}");
    let (eclair, deux_par_seconde) = (clignote("eq(n\\,60)"), clignote("lt(mod(t\\,0.5)\\,0.25)"));
    assert_eq!(figes(&[(&eclair, VITE), (&deux_par_seconde, VITE)]), [vec![(0.0, 2.0), (2.03, 4.0)], vec![]]);
}
