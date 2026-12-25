//! Les sous-titres emportés dans un dossier choisi : entiers, et sans rien y remplacer.
use super::*;
use regie_formats::CodeErreur;

impl Scene {
    fn exporter(&self, format: &str, relatif: &str) -> Result<String, Erreur> {
        let lieu = self.banc.autoriser(relatif);
        match self.banc.agir(json!({ "type": "exporter_sous_titres", "video": self.id, "format": format, "lieu": lieu }))? {
            Reponse::ExporterSousTitres(exporte) => Ok(exporte.nom),
            autre => unreachable!("{autre:?}"),
        }
    }

    /// Le contenu de chaque fichier du bureau.
    fn bureau(&self) -> Vec<(String, String)> {
        let mut fichiers: Vec<_> = fs::read_dir(self.banc.chemin("bureau")).unwrap().map(|e| e.unwrap()).map(|e| (e.file_name().into_string().unwrap(), fs::read_to_string(e.path()).unwrap())).collect();
        fichiers.sort();
        fichiers
    }
}

fn avec_bureau(scene: Scene) -> Scene {
    fs::create_dir(scene.banc.chemin("bureau")).unwrap();
    scene
}

#[test]
fn un_fichier_par_format_au_nom_de_la_video_sans_rien_remplacer() {
    let scene = avec_bureau(Scene::prete().ecoutee());
    fs::write(scene.banc.chemin("bureau/film.srt"), "à moi").unwrap();
    assert_eq!((scene.exporter("srt", "bureau").unwrap(), scene.exporter("vtt", "bureau").unwrap()), ("film 2.srt".to_owned(), "film.vtt".to_owned()));
    let srt = "1\n00:00:00,100 --> 00:00:01,000\nBonjour à tous.\n\n2\n00:00:01,000 --> 00:00:02,000\nOn plante des radis.\n\n";
    let vtt = format!("WEBVTT\n\n{}", srt.replace(',', "."));
    assert_eq!(scene.bureau(), [("film 2.srt".into(), srt.into()), ("film.srt".into(), "à moi".into()), ("film.vtt".into(), vtt)]);
    // Rien ne s'inscrit : la vidéo n'a pas changé.
    assert_eq!(scene.banc.historique()[0], "Paroles écoutées");
}

#[test]
fn un_titre_qui_ne_peut_pas_nommer_un_fichier_est_nettoye() {
    let scene = avec_bureau(Scene::prete().ecoutee());
    scene.banc.ok(json!({ "type": "renommer", "video": scene.id, "titre": "../Avant / après : l'été" }));
    let nom = scene.exporter("srt", "bureau").unwrap();
    assert!(!nom.contains(['/', ':']) && nom.ends_with(".srt") && nom.contains("l'été"), "{nom}");
    assert_eq!(scene.bureau().len(), 1);
}

#[test]
fn les_corrections_y_sont() {
    let scene = avec_bureau(Scene::prete().ecoutee());
    scene.corriger(0, "Bonsoir <tous>").unwrap();
    scene.exporter("vtt", "bureau").unwrap();
    assert!(scene.bureau()[0].1.contains("Bonsoir &lt;tous&gt;"));
}

#[test]
fn sans_paroles_ou_sans_dossier_on_dit_quoi_faire() {
    let sans = "Cette vidéo n'a pas encore de paroles. Écoute-la d'abord.";
    let scene = avec_bureau(Scene::prete());
    assert_eq!(refuse(scene.exporter("srt", "bureau"), sans), CodeErreur::DemandeInvalide);
    scene.entendra(resultat("fr", &[]));
    scene.reecouter();
    assert_eq!(refuse(scene.exporter("srt", "bureau"), sans), CodeErreur::DemandeInvalide);
    scene.entendra(deux_phrases());
    scene.reecouter();
    scene.banc.poser("un-fichier", "x", 1);
    assert_eq!(refuse(scene.exporter("srt", "un-fichier"), "Choisis un dossier où ranger les sous-titres."), CodeErreur::DemandeInvalide);
    assert_eq!(code(scene.banc.agir(json!({ "type": "exporter_sous_titres", "video": scene.id, "format": "srt", "lieu": "/jamais/montre" }))), CodeErreur::HorsLimites);
    assert!(scene.bureau().is_empty());
}

#[test]
fn coupe_il_ne_laisse_aucun_fichier_a_moitie() {
    use crate::ecriture::coupure;
    let scene = avec_bureau(Scene::prete().ecoutee());
    coupure::apres(Some(0));
    let rendu = scene.exporter("srt", "bureau");
    coupure::apres(None);
    assert_eq!((rendu.unwrap_err().code, scene.bureau()), (CodeErreur::Disque, vec![]));
}
