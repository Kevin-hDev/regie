//! Un export coupé net : faute de place, à chaque écriture, ou Régie tuée. Rouverte, elle ne montre que des fichiers entiers.
use super::export_page::{avant, dessin, rien_n_a_change};
use super::preparer::Atelier;
use super::*;
use crate::ecriture::coupure;
use crate::essais::fabrique::attendre;
use crate::essais::plateau::{ffmpeg_retenu, programmes};
use crate::montages::export::sur_place;
use crate::pose::place_libre;
use regie_formats::{CodeErreur, GenreTravail, Role};
use std::sync::atomic::{AtomicBool, Ordering};

/// La page de l'essai, sur un autre fil : l'export court sur celui-ci, où valent la place et les coupures d'essai.
fn mener_ici(atelier: &Atelier) -> Result<(), Erreur> {
    let banc = &atelier.scene.banc;
    let anciens: Vec<Id> = banc.travaux().into_iter().map(|t| t.id).collect();
    let fini = AtomicBool::new(false);
    std::thread::scope(|fil| {
        fil.spawn(|| {
            let travail = attendre("l'export", || banc.travaux().into_iter().find(|t| t.genre == GenreTravail::Export && !anciens.contains(&t.id)).map(|t| t.id).or_else(|| fini.load(Ordering::SeqCst).then(|| atelier.scene.id.clone())));
            // Il peut s'arrêter à tout moment : la page n'insiste pas.
            let pret = attendre("le tour de la page", || match atelier.commencer(&travail, false) {
                Err(e) if e.code == CodeErreur::Occupe => None,
                autre => Some(autre),
            });
            if pret.is_ok() && atelier.envoyer(&travail, 0, 90, &dessin(90)).is_ok() {
                atelier.finir(&travail, 90, None).unwrap();
            }
        });
        let rendu = sur_place(&banc.regie, &atelier.scene.id, "jardin");
        fini.store(true, Ordering::SeqCst);
        rendu
    })
}

#[test]
fn sans_place_rien_ne_se_dessine() {
    let atelier = Atelier::a_exporter(programmes());
    atelier.preparer();
    let avant = avant(&atelier);
    // L'image reçue, puis dans la vidéo finie, avec le son en plus, et le son brut entre les deux : bien moins d'un cinquième de Go.
    place_libre(Some(1 << 20));
    let refus = mener_ici(&atelier).unwrap_err();
    place_libre(None);
    assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::Disque, "Il manque 0,1 Go sur ce disque. Libère de la place, puis recommence."));
    rien_n_a_change(&atelier, &avant);
}

/// Coupé à chaque pas durable, puis rouvert : aucune version, ou celle d'avant, ou la neuve, toujours entière. Une première fois,
/// puis par-dessus la version qui en est sortie.
#[test]
fn coupe_a_chaque_pas_puis_rouvert_tout_est_entier() {
    let mut atelier = Atelier::a_exporter(programmes());
    for muet in [false, true] {
        let plan = &atelier.scene.montage().plans[0];
        let regle = avec(serde_json::to_value(plan).unwrap(), json!({ "muet": muet }));
        atelier.scene.changer("couper", json!([{ "quoi": "poser_plan", "plan": regle, "rang": null }])).unwrap();
        let avant = avant(&atelier);
        let ancienne = fs::read(atelier.place("jardin-finale.mp4")).ok();
        assert_eq!(ancienne.is_some(), muet);
        let pas = (0..60).find(|&pas| {
            coupure::apres(Some(pas));
            let rendu = mener_ici(&atelier);
            coupure::apres(None);
            let banc = &mut atelier.scene.banc;
            banc.regie.fermer();
            banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", programmes());
            banc.ok(json!({ "type": "demarrage" }));
            assert_eq!((atelier.scene.montage(), fs::read(atelier.place("film.mp4")).unwrap()), avant, "au pas {pas}");
            let posee = fs::read(atelier.place("jardin-finale.mp4")).ok();
            assert_eq!(atelier.restes(), posee.iter().map(|_| "jardin-finale.mp4").collect::<Vec<_>>(), "au pas {pas}");
            // La fiche n'a jamais noté que des fichiers contrôlés.
            if let Some(posee) = &posee {
                assert!(atelier.scene.banc.fiche(&atelier.scene.id).fabriques[&Role::Finale].empreintes.contains(&crate::reperes::empreinte(posee)), "au pas {pas}");
            }
            assert_eq!(posee != ancienne, rendu.is_ok(), "au pas {pas}");
            rendu.is_ok()
        });
        assert!(pas.is_some_and(|pas| pas >= 4), "pas coupés : {pas:?}");
    }
}

/// Le disque lâche entre la vidéo et son `.srt` : elle reste, l'échec se dit, et l'export suivant remplace celui d'avant.
#[test]
fn coupe_avant_le_srt_la_video_reste_et_le_suivant_le_refait() {
    let atelier = Atelier::a_exporter(programmes());
    let media = atelier.scene.montage().plans[0].media.clone();
    let dire = |texte: &str| {
        let phrase = json!({ "id": "a", "debut_s": 0.5, "fin_s": 1.5, "mots": [{ "debut_s": 0.5, "fin_s": 1.5, "texte": texte }], "corrigee": false });
        atelier.scene.changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": media, "phrases": [phrase] }])).unwrap();
    };
    let lu = || fs::read_to_string(atelier.place("jardin-finale.srt")).unwrap();
    dire("Semis");
    mener_ici(&atelier).unwrap();
    let message = (0..60).find_map(|pas| {
        // Finit d'abord ce que la coupure d'avant a laissé : ses écritures décaleraient les pas.
        dire("Récolte");
        coupure::apres(Some(pas));
        let rendu = mener_ici(&atelier);
        coupure::apres(None);
        rendu.unwrap_err().message.strip_prefix("La vidéo est exportée, mais pas le fichier de ses sous-titres. ").map(str::to_owned)
    }).unwrap();
    assert!(!message.contains("à toi"), "{message}");
    assert!(lu().contains("Semis"));
    assert_eq!(atelier.restes(), ["jardin-finale.mp4", "jardin-finale.srt"]);
    mener_ici(&atelier).unwrap();
    assert!(lu().contains("Récolte"));
}

/// Ce qu'un arrêt brutal laisse à cet instant : le disque est photographié, l'export oublié, puis Régie rouverte sur la photo.
fn tuer(mut atelier: Atelier, travail: &Id) -> Atelier {
    let photo = tempfile::tempdir().unwrap();
    let copier = |de: &Path, vers: &Path| {
        for entree in walkdir::WalkDir::new(de).min_depth(1).into_iter().map(Result::unwrap) {
            let place = vers.join(entree.path().strip_prefix(de).unwrap());
            if entree.file_type().is_dir() { fs::create_dir_all(place).unwrap() } else { assert!(fs::copy(entree.path(), place).is_ok()) }
        }
    };
    let dossier = atelier.scene.banc.chemin("");
    copier(&dossier, photo.path());
    atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
    atelier.scene.banc.fin(travail);
    atelier.scene.banc.regie.fermer();
    for entree in fs::read_dir(&dossier).unwrap().map(Result::unwrap) {
        fs::remove_dir_all(entree.path()).unwrap();
    }
    copier(photo.path(), &dossier);
    atelier.scene.banc.relancer();
    atelier
}

#[test]
fn tue_en_pleine_reception_ou_en_plein_assemblage_il_repart_propre() {
    for assemblage in [false, true] {
        let outils = tempfile::tempdir().unwrap();
        let (programmes, bloque, numero) = ffmpeg_retenu(outils.path());
        let atelier = Atelier::a_exporter(programmes);
        let avant = avant(&atelier);
        let travail = atelier.exporter("jardin").unwrap();
        atelier.a_dessiner(&travail, false);
        atelier.tout_envoyer(&travail, &dessin(90), 90);
        if assemblage {
            fs::remove_file(&numero).unwrap();
            fs::write(&bloque, "").unwrap();
            atelier.finir(&travail, 90, None).unwrap();
            attendre("FFmpeg", || numero.exists().then_some(()));
        }
        assert!(!atelier.restes().is_empty());
        let atelier = tuer(atelier, &travail);
        assert_eq!((atelier.scene.montage(), fs::read(atelier.place("film.mp4")).unwrap()), avant);
        assert_eq!(fs::read_dir(atelier.scene.banc.chemin("ordi/exports")).into_iter().flatten().count(), 0);
        // Rien au nom définitif. Un fichier caché à côté du film part au ménage du lendemain.
        assert!(atelier.restes().iter().all(|nom| nom.starts_with('.')), "{:?}", atelier.restes());
        assert!(atelier.scene.banc.fiche(&atelier.scene.id).fabriques.is_empty());
    }
}
