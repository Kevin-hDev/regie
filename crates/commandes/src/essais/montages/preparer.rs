//! « Préparer », le travail : avec le vrai FFmpeg, sur de vrais petits médias faits ici.
use super::*;
use crate::essais::plateau::{fabriquer, media, programmes};
use regie_formats::{EtatFichier, EtatTravail, Evenement, Id, MediaVu, Mesures};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;

/// Six aplats de HLG, côte à côte. Leurs valeurs une fois en BT.709 viennent de `essais-editeur/hdr/tables.py`.
pub(super) const APLATS: [(&str, [u8; 3]); 6] = [("404040", [54, 54, 54]), ("808080", [98, 98, 98]), ("bfbfbf", [154, 154, 154]), ("b4643c", [175, 62, 37]), ("3c8c5a", [0, 112, 66]), ("5050aa", [54, 64, 146])];

pub(super) fn aplats(sortie: &std::path::Path, transfert: &str) {
    let entrees: String = APLATS.iter().map(|(c, _)| format!("-f lavfi -i color=c=0x{c}:s=60x360:r=10:d=1 ")).collect();
    let filtre = "[0][1][2][3][4][5]hstack=inputs=6,scale=out_color_matrix=bt2020:out_range=limited:flags=accurate_rnd+full_chroma_int,format=yuv420p10le";
    let hdr = format!(",setparams=colorspace=bt2020nc:color_primaries=bt2020:color_trc={transfert}:range=tv");
    let (ajout, points) = if transfert == "bt709" { (String::new(), "yuv420p") } else { (hdr, "yuv420p10le") };
    let filtre = if transfert == "bt709" { filtre.replace("bt2020", "bt709").replace("10le", "") } else { filtre.to_owned() };
    fabriquer(sortie, &format!("{entrees}-filter_complex {filtre}{ajout} -c:v libx264 -preset ultrafast -qp 0 -pix_fmt {points}"));
}

pub(super) struct Atelier {
    pub(super) scene: Scene,
    pub(super) dossier: tempfile::TempDir,
}

impl Atelier {
    /// Une vidéo montée sur `film.mp4` : un plan, 2 s avec son.
    pub(super) fn neuf(programmes: Programmes) -> Self {
        let banc = Banc::avec(programmes);
        banc.poser("videos/film/film.mp4", media("film.mp4"), 0);
        banc.ajouter("videos", "dossier");
        let id = banc.fiches()["film"].id.clone();
        banc.ok(json!({ "type": "monter", "video": id }));
        Self { scene: Scene { banc, id }, dossier: tempfile::tempdir().unwrap() }
    }

    /// Fabrique un fichier à côté, puis l'ajoute au montage comme le fera « Ajouter » : mesuré, et désigné sans être copié.
    pub(super) fn ajouter(&self, id: &str, nom: &str, genre: Genre, recette: &str) {
        let sortie = self.dossier.path().join(nom);
        match recette.strip_prefix("aplats ") {
            Some(transfert) => aplats(&sortie, transfert),
            None => fabriquer(&sortie, recette),
        }
        self.scene.banc.poser(&format!("videos/film/{nom}"), std::fs::read(&sortie).unwrap(), 0);
        let place = self.scene.banc.chemin(&format!("videos/film/{nom}"));
        let mesures: Mesures = crate::medias::mesurer(&programmes(), &place, &AtomicBool::new(false)).unwrap();
        let repere = crate::reperes::repere(&place).unwrap();
        let Some(OrigineMedia::Fichier { source, .. }) = self.scene.montage().medias.first().map(|m| m.origine.clone()) else { unreachable!() };
        let origine = OrigineMedia::Fichier { source, chemin: format!("film/{nom}"), repere };
        let media = MediaMontage { id: Id::try_from(id.to_owned()).unwrap(), origine, nom: nom.into(), genre, mesures };
        self.scene.poser_sans_page(|montage| montage.medias.push(media)).unwrap();
    }

    pub(super) fn lancer(&self) -> Id {
        let Reponse::PreparerMontage(travail) = self.scene.banc.ok(json!({ "type": "preparer_montage", "video": self.scene.id })) else { unreachable!() };
        travail.id
    }

    pub(super) fn preparer(&self) -> MontageVu {
        let travail = self.lancer();
        let fin = self.scene.banc.fin(&travail);
        assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
        self.scene.vu()
    }

    pub(super) fn chemin(&self, adresse: &Option<String>) -> PathBuf {
        self.scene.banc.regie.medias.fichier(adresse.as_deref().unwrap()).unwrap()
    }

    pub(super) fn media(&self, vu: &MontageVu, id: &str) -> MediaVu {
        let cle = if id == "film" { vu.montage.medias[0].id.clone() } else { Id::try_from(id.to_owned()).unwrap() };
        vu.medias[&cle].clone()
    }

    /// Chaque copie, avec sa date : de quoi voir qu'aucune n'a été refaite.
    pub(super) fn copies(&self) -> Vec<(String, std::time::SystemTime)> {
        let mut copies: Vec<_> = std::fs::read_dir(&self.scene.banc.regie.medias.copies.dossier).into_iter().flatten().map(|e| {
            let e = e.unwrap();
            (e.file_name().into_string().unwrap(), e.metadata().unwrap().modified().unwrap())
        }).collect();
        copies.sort();
        copies
    }
}

/// La première image, en `[r, v, b]`, et ses côtés.
pub(super) fn image(chemin: &std::path::Path) -> (Vec<u8>, usize, usize) {
    let sonde = Command::new("ffprobe").args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height", "-of", "csv=p=0"]).arg(chemin).output().unwrap();
    let cotes: Vec<usize> = String::from_utf8(sonde.stdout).unwrap().trim().split(',').filter_map(|n| n.parse().ok()).collect();
    let points = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(chemin).args(["-frames:v", "1", "-vf", "scale=in_color_matrix=bt709:in_range=limited:flags=accurate_rnd+full_chroma_int+full_chroma_inp,format=rgb24", "-f", "rawvideo", "-"]).stdin(Stdio::null()).output().unwrap();
    (points.stdout, cotes[0], cotes[1])
}

#[test]
fn trois_videos_et_un_son_sont_prets_d_un_coup_et_rien_ne_se_refait() {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("debout", "debout.mp4", Genre::Video, "-display_rotation 90 -f lavfi -i testsrc2=s=640x360:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    atelier.ajouter("hlg", "hlg.mp4", Genre::Video, "aplats arib-std-b67");
    atelier.ajouter("air", "air.m4a", Genre::Son, "-f lavfi -i sine=d=2 -c:a aac");
    let avant = atelier.scene.vu();
    assert_eq!((avant.a_preparer, &atelier.media(&avant, "hlg").original), (4, &None));
    let annonces = atelier.scene.banc.ecouter();
    let vu = atelier.preparer();
    assert_eq!(vu.a_preparer, 0);
    // Un média prêt s'annonce sans attendre les autres.
    let dites = annonces.try_iter().filter(|a| matches!(a, Evenement::Videos { .. })).count();
    assert!(dites >= 4, "{dites}");
    for id in ["film", "debout", "hlg"] {
        let media = atelier.media(&vu, id);
        assert_eq!((media.fichier, &media.panne), (EtatFichier::Present, &None), "{id}");
        assert!(media.legere.is_some() && media.original.is_some(), "{id}");
        let bande = media.bande.unwrap();
        let (_, large, haut) = image(&atelier.chemin(&Some(bande.adresse.clone())));
        assert_eq!((large, haut), (25 * bande.largeur as usize, (bande.hauteur * bande.nombre.div_ceil(bande.colonnes)) as usize), "{id}");
    }
    // La vidéo ordinaire se lit sur son fichier de départ ; l'HDR, sur une copie.
    let film = atelier.chemin(&atelier.media(&vu, "film").original);
    assert_eq!(film, dunce::canonicalize(atelier.scene.banc.chemin("videos/film/film.mp4")).unwrap());
    assert!(atelier.chemin(&atelier.media(&vu, "hlg").original).starts_with(&atelier.scene.banc.regie.medias.copies.dossier));
    // Deux sons : celui du film et la musique ; les deux autres vidéos n'en ont pas.
    let sons: Vec<_> = vu.sons.iter().map(|s| (s.media.clone(), s.vitesse)).collect();
    assert_eq!(sons.len(), 2, "{sons:?}");
    let copies = atelier.copies();
    atelier.preparer();
    assert_eq!(atelier.copies(), copies);
}

/// Une durée qui ne tombe pas sur une seconde, puis une image qui s'arrête avant son son.
#[test]
fn chaque_case_de_la_bande_a_son_image() {
    let atelier = Atelier::neuf(programmes());
    let rouge = "-c:v libx264 -preset ultrafast -pix_fmt yuv420p";
    atelier.ajouter("entame", "entame.mp4", Genre::Video, &format!("-f lavfi -i color=red:s=64x64:r=25:d=2.4 {rouge}"));
    atelier.ajouter("bref", "bref.mp4", Genre::Video, &format!("-f lavfi -i color=red:s=64x64:r=25:d=1.2 -f lavfi -i sine=d=4.3 -c:a aac {rouge}"));
    let vu = atelier.preparer();
    for (id, nombre) in [("entame", 3), ("bref", 5)] {
        let bande = atelier.media(&vu, id).bande.unwrap();
        assert_eq!(bande.nombre, nombre, "{id}");
        let (points, large, haut) = image(&atelier.chemin(&Some(bande.adresse.clone())));
        let rouges: Vec<u8> = (0..nombre as usize).map(|rang| points[(haut / 2 * large + rang * bande.largeur as usize + bande.largeur as usize / 2) * 3]).collect();
        assert!(rouges.iter().all(|r| *r > 200), "{id} : {rouges:?}");
    }
}

#[test]
fn un_fichier_illisible_se_dit_et_n_empeche_pas_les_autres() {
    let atelier = Atelier::neuf(programmes());
    atelier.ajouter("abime", "abime.mp4", Genre::Video, "-f lavfi -i testsrc2=s=64x64:r=5:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    atelier.ajouter("photo", "serre.png", Genre::Image, "-f lavfi -i color=red:s=4000x2000 -frames:v 1");
    std::fs::write(atelier.scene.banc.chemin("videos/film/abime.mp4"), "plus une vidéo").unwrap();
    let vu = atelier.preparer();
    let abime = atelier.media(&vu, "abime");
    assert_eq!((abime.panne.as_deref(), abime.legere, vu.a_preparer), (Some(crate::medias::illisible()), None, 0));
    assert!(atelier.media(&vu, "film").bande.is_some());
    let photo = atelier.media(&vu, "photo");
    assert_eq!(photo.legere, photo.original);
    let (_, large, haut) = image(&atelier.chemin(&photo.legere));
    assert_eq!((large, haut), (3840, 1920));
}

#[cfg(unix)]
#[test]
fn pendant_une_preparation_le_menage_refuse_et_un_arret_ne_laisse_rien_a_moitie() {
    use crate::essais::fabrique::attendre;
    use crate::essais::plateau::ffmpeg_retenu;
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(outils.path());
    let atelier = Atelier::neuf(programmes);
    std::fs::write(&bloque, "").unwrap();
    let travail = atelier.lancer();
    attendre("FFmpeg", || numero.exists().then_some(()));
    let vider = json!({ "type": "vider_reste", "reste": "copies" });
    assert_eq!(atelier.scene.banc.agir(vider.clone()).unwrap_err().message, "Un export ou une préparation est en cours. Attends la fin, puis recommence.");
    atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
    assert_eq!(atelier.scene.banc.fin(&travail), EtatTravail::Arrete);
    assert!(atelier.copies().iter().all(|(nom, _)| nom.ends_with(".txt")), "{:?}", atelier.copies());
    std::fs::remove_file(&bloque).unwrap();
    atelier.preparer();
    let Reponse::Menage(vu) = atelier.scene.banc.ok(json!({ "type": "menage" })) else { unreachable!() };
    let poids: u64 = atelier.copies().iter().map(|(nom, _)| atelier.scene.banc.regie.medias.copies.dossier.join(nom).metadata().unwrap().len()).sum();
    assert!(poids > 0 && vu.restes.copies == poids, "{} et {poids}", vu.restes.copies);
    atelier.scene.banc.ok(json!({ "type": "vider_reste", "reste": "copies" }));
}
