//! Le dossier choisi pour l'export : la copie qui y va, ce qui la refuse, et la vidéo qui reste rangée avec la sienne.
use super::export_page::FINI;
use super::export_son::{atelier, SILENCE};
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::programmes;
use regie_formats::{CodeErreur, CopieExport, Role};

/// Un dossier à part, choisi par l'utilisateur, et ce qu'une demande en redonne.
pub(super) fn choisi(atelier: &Atelier) -> (tempfile::TempDir, PathBuf, String) {
    let dossier = tempfile::tempdir().unwrap();
    let lieu = atelier.scene.banc.regie.autoriser(&[dossier.path().to_owned()]).unwrap().remove(0);
    (dossier, PathBuf::from(&lieu), lieu)
}

pub(super) fn copie(atelier: &Atelier, travail: &Id) -> Option<CopieExport> {
    let Reponse::Travaux(travaux) = atelier.scene.banc.ok(json!({ "type": "travaux" })) else { unreachable!() };
    travaux.into_iter().find(|t| t.id == *travail).unwrap().copie
}

/// Un export mené au bout vers ce dossier, et ce qu'il dit de sa copie.
pub(super) fn exporter(atelier: &Atelier, lieu: &str, suite: Value) -> Option<CopieExport> {
    let travail = atelier.demander_l_export("jardin", avec(json!({ "dossier": lieu }), suite)).unwrap();
    atelier.dessiner(&travail, 90);
    assert_eq!(atelier.scene.banc.fin(&travail), FINI);
    copie(atelier, &travail)
}

pub(super) fn noms(dossier: &Path) -> Vec<String> {
    let mut noms: Vec<_> = fs::read_dir(dossier).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    noms.sort();
    noms
}

pub(super) fn faite(dossier: &Path, nom: &str) -> Option<CopieExport> {
    Some(CopieExport { lieu: Some(dossier.join(nom).into_os_string().into_string().unwrap()), panne: None })
}

#[test]
fn la_copie_est_identique_sous_un_nom_libre_et_la_video_reste_avec_la_sienne() {
    let atelier = Atelier::a_exporter(programmes());
    let (_garde, ailleurs, lieu) = choisi(&atelier);
    fs::write(ailleurs.join("jardin-finale.mp4"), "à moi").unwrap();
    assert_eq!(exporter(&atelier, &lieu, json!({})), faite(&ailleurs, "jardin-finale-2.mp4"));
    let finale = atelier.scene.banc.fiches()["film"].fabriques[&Role::Finale].chemin.clone();
    assert_eq!(finale, "film/jardin-finale.mp4");
    assert_eq!(fs::read(ailleurs.join("jardin-finale-2.mp4")).unwrap(), fs::read(atelier.place("jardin-finale.mp4")).unwrap());
    // Refaite, la vidéo d'avant de son dossier est remplacée ; dans le dossier choisi, rien ne l'est.
    assert_eq!(exporter(&atelier, &lieu, json!({})), faite(&ailleurs, "jardin-finale-3.mp4"));
    assert_eq!(noms(&ailleurs), ["jardin-finale-2.mp4", "jardin-finale-3.mp4", "jardin-finale.mp4"]);
    assert_eq!(fs::read(ailleurs.join("jardin-finale.mp4")).unwrap(), b"\xc3\xa0 moi");
    // Celle que « Montrer dans le Finder » recevra.
    let montree = json!({ "type": "lieu", "lieu": ailleurs.join("jardin-finale-3.mp4") });
    assert!(atelier.scene.banc.regie.montrable(&serde_json::from_value(montree).unwrap()).is_ok());
}

#[test]
fn les_sous_titres_et_le_son_seul_suivent() {
    let atelier = atelier(SILENCE);
    let mots = json!([{ "debut_s": 1.0, "fin_s": 2.0, "texte": "Semis" }]);
    atelier.scene.changer("sous_titres", json!([{ "quoi": "poser_phrases", "media": "prise", "phrases": [{ "id": "a", "debut_s": 1.0, "fin_s": 2.0, "mots": mots, "corrigee": false }] }])).unwrap();
    let (_garde, ailleurs, lieu) = choisi(&atelier);
    // Un `.srt` à l'utilisateur prend le numéro : lu avec la copie, il dirait autre chose qu'elle.
    fs::write(ailleurs.join("jardin-finale.srt"), "à moi").unwrap();
    let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "srt": true })).unwrap();
    atelier.dessiner(&travail, 240);
    assert_eq!(atelier.scene.banc.fin(&travail), FINI);
    assert_eq!(copie(&atelier, &travail), faite(&ailleurs, "jardin-finale-2.mp4"));
    assert_eq!(fs::read(ailleurs.join("jardin-finale-2.srt")).unwrap(), fs::read(atelier.place("jardin-finale.srt")).unwrap());
    assert_eq!(noms(&ailleurs), ["jardin-finale-2.mp4", "jardin-finale-2.srt", "jardin-finale.srt"]);
    for format in ["m4a", "wav"] {
        let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "format": format })).unwrap();
        assert!(matches!(atelier.scene.banc.fin(&travail), regie_formats::EtatTravail::Fini { adresse: Some(_) }));
        let nom = format!("jardin-son.{format}");
        assert_eq!(copie(&atelier, &travail), faite(&ailleurs, &nom));
        assert_eq!(fs::read(ailleurs.join(&nom)).unwrap(), fs::read(atelier.place(&nom)).unwrap());
    }
}

#[test]
fn le_dossier_ou_l_export_se_pose_deja_ne_donne_pas_de_second_fichier() {
    let atelier = Atelier::a_exporter(programmes());
    let lieu = atelier.scene.banc.regie.autoriser(&[atelier.scene.banc.chemin("videos/film")]).unwrap().remove(0);
    let avant = atelier.restes().len();
    assert_eq!(exporter(&atelier, &lieu, json!({})), None);
    assert_eq!(atelier.restes().len(), avant + 1);
}

#[test]
fn un_dossier_qui_ne_convient_pas_est_refuse_avant_de_commencer() {
    let atelier = Atelier::a_exporter(programmes());
    let refuse = |lieu: &Path, code: CodeErreur, phrase: &str| {
        for format in ["video", "wav"] {
            let refus = atelier.demander_l_export("jardin", json!({ "dossier": lieu, "format": format })).unwrap_err();
            assert_eq!((refus.code, refus.message.as_str()), (code, phrase), "{format}");
        }
    };
    let autoriser = |lieu: &Path| PathBuf::from(atelier.scene.banc.regie.autoriser(&[lieu.to_owned()]).unwrap().remove(0));
    let base = tempfile::tempdir().unwrap();
    let base = dunce::canonicalize(base.path()).unwrap();
    refuse(&base, CodeErreur::HorsLimites, "Ce dossier n'a pas été choisi. Désigne-le avec le bouton de choix.");

    let parti = base.join("parti");
    fs::create_dir(&parti).unwrap();
    let parti = autoriser(&parti);
    fs::remove_dir(&parti).unwrap();
    refuse(&parti, CodeErreur::Introuvable, "Le dossier choisi pour l'export est introuvable. Rebranche son disque, ou choisis-en un autre.");

    let fichier = base.join("notes.txt");
    fs::write(&fichier, "semis").unwrap();
    refuse(&autoriser(&fichier), CodeErreur::DemandeInvalide, "Ce que tu as choisi n'est pas un dossier. Choisis-en un.");

    #[cfg(unix)]
    {
        let ferme = base.join("ferme");
        fs::create_dir(&ferme).unwrap();
        let ferme = autoriser(&ferme);
        droits(&ferme, 0o500);
        let attendu = if cfg!(target_os = "macos") { "Le Mac refuse l'accès à ce dossier. Autorise Régie dans Réglages Système, Confidentialité et sécurité, Fichiers et dossiers, puis recommence." } else { "L'ordinateur refuse l'accès à ce dossier. Vérifie que ton compte a les droits pour le lire et y écrire, puis recommence." };
        refuse(&ferme, CodeErreur::Disque, attendu);
        droits(&ferme, 0o700);
    }
    assert!(atelier.restes().iter().all(|nom| !nom.starts_with("jardin")));
}

#[cfg(unix)]
fn droits(dossier: &Path, mode: u32) {
    fs::set_permissions(dossier, std::os::unix::fs::PermissionsExt::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn une_copie_ratee_a_la_fin_laisse_l_export_reussi_et_le_dit() {
    let atelier = Atelier::a_exporter(programmes());
    let (_garde, ailleurs, lieu) = choisi(&atelier);
    let travail = atelier.demander_l_export("jardin", json!({ "dossier": lieu })).unwrap();
    atelier.a_dessiner(&travail, false);
    // Le dossier se ferme pendant que la page dessine.
    droits(&ailleurs, 0o500);
    atelier.dessiner(&travail, 90);
    let fin = atelier.scene.banc.fin(&travail);
    droits(&ailleurs, 0o700);
    assert_eq!(fin, FINI);
    let rendu = copie(&atelier, &travail).unwrap();
    assert_eq!(rendu.lieu, None);
    assert!(rendu.panne.is_some_and(|p| !p.is_empty()));
    assert!(atelier.place("jardin-finale.mp4").is_file());
    assert!(noms(&ailleurs).is_empty());
}
