//! Des dossiers de vidéos fabriqués, et les demandes que les essais des sources répètent.
use super::*;
use regie_formats::{Bilan, Proposition, Role, VideoVue};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

impl Banc {
    /// Un atelier ouvert, sans aucune source.
    pub(super) fn sans_source() -> Self {
        Self::avec(Programmes { ffmpeg: None, ffprobe: None })
    }

    pub(super) fn avec(programmes: Programmes) -> Self {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir(dossier.path().join("perso")).unwrap();
        let regie = ouvrir_avec(dossier.path(), "ordi", programmes);
        let banc = Self { dossier, regie };
        let lieu = banc.autoriser("Regie");
        banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }));
        banc
    }

    /// Un fichier fini depuis longtemps ; `minute` range les fichiers entre eux dans le temps.
    pub(super) fn poser(&self, relatif: &str, contenu: impl AsRef<[u8]>, minute: u64) {
        let chemin = self.chemin(relatif);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(&chemin, contenu).unwrap();
        vieillir(&chemin, minute);
    }

    pub(super) fn examiner(&self, relatif: &str, decoupe: Option<&str>) -> Proposition {
        let lieu = self.autoriser(relatif);
        let Reponse::ExaminerSource(p) = self.ok(json!({ "type": "examiner_source", "lieu": lieu, "decoupe": decoupe })) else { unreachable!() };
        p
    }

    pub(super) fn tenter_ajout(&self, relatif: &str, decoupe: &str) -> Result<Bilan, Erreur> {
        let lieu = self.autoriser(relatif);
        match self.agir(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Mes vidéos", "decoupe": decoupe }))? {
            Reponse::AjouterSource(b) => Ok(b),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn ajouter(&self, relatif: &str, decoupe: &str) -> Bilan {
        self.tenter_ajout(relatif, decoupe).unwrap()
    }

    pub(super) fn relire(&self) -> Bilan {
        let Reponse::RelireSources(b) = self.ok(json!({ "type": "relire_sources" })) else { unreachable!() };
        b
    }

    pub(super) fn videos(&self) -> Vec<VideoVue> {
        let Reponse::Videos(v) = self.ok(json!({ "type": "videos" })) else { unreachable!() };
        v
    }

    /// Les fiches telles qu'elles sont sur le disque, par titre.
    pub(super) fn fiches(&self) -> BTreeMap<String, Fiche> {
        let Ok(entrees) = fs::read_dir(self.chemin("Regie/fiches")) else { return BTreeMap::new() };
        let lues = entrees.map(|e| serde_json::from_slice::<Fiche>(&fs::read(e.unwrap().path()).unwrap()).unwrap());
        lues.map(|f| (f.titre.clone(), f)).collect()
    }

    pub(super) fn sources(&self) -> Vec<Source> {
        crate::atelier::lire_fiche_atelier(&self.chemin("Regie")).unwrap().sources
    }

    pub(super) fn historique(&self) -> Vec<String> {
        let Reponse::Historique(liste) = self.ok(json!({ "type": "historique" })) else { unreachable!() };
        liste.into_iter().map(|a| a.quoi).collect()
    }

    /// Tout ce qu'il y a dans un dossier, avec l'empreinte de chaque fichier.
    pub(super) fn photo(&self, relatif: &str) -> BTreeMap<PathBuf, String> {
        let fichiers = WalkDir::new(self.chemin(relatif)).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file());
        fichiers.map(|e| (e.path().to_owned(), crate::reperes::empreinte(&fs::read(e.path()).unwrap()))).collect()
    }
}

pub(super) fn vieillir(chemin: &Path, minute: u64) {
    let date = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + 60 * minute);
    fs::File::options().write(true).open(chemin).unwrap().set_modified(date).unwrap();
}

pub(super) fn chemin_de(fiche: &Fiche, role: Role) -> Option<&str> {
    fiche.pieces.get(&role).map(|p| p.chemin.as_str())
}

/// Attend qu'une chose arrive, dix secondes au plus.
pub(super) fn attendre<T>(quoi: &str, mut essai: impl FnMut() -> Option<T>) -> T {
    let debut = std::time::Instant::now();
    loop {
        if let Some(rendu) = essai() {
            return rendu;
        }
        assert!(debut.elapsed() < Duration::from_secs(10), "jamais arrivé : {quoi}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
