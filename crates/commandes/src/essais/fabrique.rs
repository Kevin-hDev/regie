//! Des dossiers de vidéos fabriqués, et les demandes que les essais des sources répètent.
use super::*;
use regie_formats::{Bilan, Proposition, Role, VideoVue};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

impl Banc {
    /// Un atelier ouvert, sans aucune source.
    pub(super) fn sans_source() -> Self {
        Self::avec(Programmes::default())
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
        let Ok(entrees) = fs::read_dir(self.chemin("Regie/Données de Régie/fiches")) else { return BTreeMap::new() };
        let lues = entrees.map(|e| serde_json::from_slice::<Fiche>(&fs::read(e.unwrap().path()).unwrap()).unwrap());
        lues.map(|f| (f.titre.clone(), f)).collect()
    }

    pub(super) fn sources(&self) -> Vec<Source> {
        crate::atelier::lire_fiche_atelier(&self.chemin("Regie/Données de Régie")).unwrap().sources
    }

    pub(super) fn historique(&self) -> Vec<String> {
        let Reponse::Historique(liste) = self.ok(json!({ "type": "historique" })) else { unreachable!() };
        liste.into_iter().map(|a| a.quoi).collect()
    }

    /// Tout ce qu'il y a dans un dossier, avec l'empreinte de chaque fichier. Sauf le verrou, vide, que Windows refuse de lire tant qu'il est tenu.
    pub(super) fn photo(&self, relatif: &str) -> BTreeMap<PathBuf, String> {
        let fichiers = WalkDir::new(self.chemin(relatif)).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file() && e.file_name() != ".verrou");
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

/// Les machines Windows de GitHub ont quatre cœurs pour tous les essais à la fois : mesurer une vidéo y a pris
/// 52 secondes une fois, plus de 60 la suivante. Sur le Mac, 10 ne suffisaient pas avec les essais des écrans à côté. Rien n'attend pour rien : on sort dès que la chose arrive.
const PATIENCE: Duration = Duration::from_secs(if cfg!(windows) { 240 } else { 60 });

/// Attend qu'une chose arrive.
pub(super) fn attendre<T>(quoi: &str, mut essai: impl FnMut() -> Option<T>) -> T {
    let debut = std::time::Instant::now();
    loop {
        if let Some(rendu) = essai() {
            return rendu;
        }
        assert!(debut.elapsed() < PATIENCE, "jamais arrivé : {quoi}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Range un fichier en ligne, ou l'en ramène : le drapeau seul, sans aucun nuage derrière.
#[cfg(any(target_os = "macos", windows))]
pub(super) fn en_ligne(chemin: &Path, oui: bool) {
    let (programme, signes) = if cfg!(windows) { ("attrib", ["-O", "+O"]) } else { ("/usr/bin/chflags", ["dump", "nodump"]) };
    assert!(std::process::Command::new(programme).arg(signes[usize::from(oui)]).arg(chemin).status().unwrap().success());
}

/// Cette taille pour le système, presque rien sur le disque. Windows prend toute la place tant qu'on ne le lui dit pas.
pub(super) fn creuser(chemin: &Path, octets: u64) {
    if cfg!(windows) {
        assert!(std::process::Command::new("fsutil").args(["sparse", "setflag"]).arg(chemin).status().unwrap().success());
    }
    fs::File::options().write(true).open(chemin).unwrap().set_len(octets).unwrap();
}

/// Du JSON rangé dans du JSON, 250 fois, en moins d'un million d'octets. Avant serde_json 1.0.157, le lire arrêtait
/// tout le programme : la limite de profondeur repartait de zéro à chaque étage (RUSTSEC-2026-0650).
pub(super) fn poupees_russes() -> String {
    (0..250).fold("1".to_owned(), |dedans, _| {
        let texte = format!("{}{dedans}{}", "[".repeat(120), "]".repeat(120)).replace('\\', "\\u005c").replace('"', "\\u0022");
        format!(r#"{{"$serde_json::private::RawValue":"{texte}"}}"#)
    })
}

/// Un tube nommé : qui l'ouvre pour lire attend pour toujours que quelqu'un y écrive.
#[cfg(unix)]
pub(super) fn tube(chemin: &Path) {
    assert!(std::process::Command::new("mkfifo").arg(chemin).status().unwrap().success());
}

/// La réponse, ou l'échec de l'essai si rien ne vient en trois secondes.
#[cfg(unix)]
pub(super) fn sans_figer(banc: &Banc, demande: Value, tube: &Path) -> Result<Reponse, Erreur> {
    std::thread::scope(|fils| {
        let (dire, entendre) = std::sync::mpsc::channel();
        fils.spawn(move || dire.send(banc.agir(demande)).ok());
        entendre.recv_timeout(Duration::from_secs(3)).unwrap_or_else(|_| {
            // Ouvert dans les deux sens, le tube rend la main à qui l'attend : l'essai échoue au lieu de rester bloqué.
            let bouche = tube.to_owned();
            std::thread::spawn(move || while fs::OpenOptions::new().read(true).write(true).open(&bouche).and_then(|mut f| std::io::Write::write_all(&mut f, b"x")).is_ok() { std::thread::sleep(Duration::from_millis(20)) });
            unreachable!("figé par le tube {tube:?}")
        })
    })
}

#[cfg(unix)]
pub(super) fn droits(chemin: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(chemin, fs::Permissions::from_mode(mode)).unwrap();
}
