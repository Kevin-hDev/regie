//! Sur le Mac : la nouvelle appli prend la place de l'ancienne d'un seul geste, pendant que Régie tourne encore.
use crate::Depart;
use rustix::fs::{access, renameat_with, Access, RenameFlags, CWD};
use rustix::process::{test_kill_process, Pid};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, io};

/// À côté de l'appli, donc sur le même disque : le seul endroit d'où l'échange se fait d'un coup.
const A_COTE: &str = ".regie-mise-a-jour";
const APPLI: &str = "Régie.app";
/// Plus que la fermeture n'en prend, même forcée.
const PATIENCE: Duration = Duration::from_secs(20);

pub(crate) fn fichier(numero: &str) -> String {
    format!("Regie_{numero}_macos_aarch64.tar.gz")
}

/// Ce programme, dans son appli. Aucun, quand il a été lancé seul.
pub(crate) fn programme() -> Option<PathBuf> {
    let programme = dunce::canonicalize(std::env::current_exe().ok()?).ok()?;
    programme.ancestors().nth(3)?.join("Contents/Info.plist").is_file().then_some(programme)
}

fn paquet() -> Option<PathBuf> {
    Some(programme()?.ancestors().nth(3)?.to_owned())
}

/// Au passage, l'ancienne appli mise de côté par la dernière mise à jour s'efface : plus rien ne s'en sert.
pub(crate) fn possible() -> bool {
    let Some(paquet) = paquet() else { return false };
    if let Err(cause) = retirer(&paquet.with_file_name(A_COTE)) {
        eprintln!("ancienne version non effacée : {:?}", cause.kind());
    }
    // Une image disque, ou l'endroit d'où macOS lance une appli à peine téléchargée, sont en lecture seule.
    [paquet.parent().unwrap_or(&paquet), &paquet].iter().all(|lieu| access(*lieu, Access::WRITE_OK).is_ok())
}

/// L'échange, ou rien : au moindre écart, l'appli en place n'a pas bougé. Rend de quoi la rouvrir.
pub(crate) fn installer(fichier: &Path, numero: &str, rouvrir: Option<Depart>) -> io::Result<Option<Command>> {
    let paquet = paquet().ok_or(io::ErrorKind::NotFound)?;
    echanger(fichier, numero, &paquet)?;
    Ok(rouvrir.map(|depart| {
        let mut commande = Command::new("/usr/bin/open");
        commande.arg("-n").arg(&paquet).args(["--args", crate::APRES, &std::process::id().to_string()]);
        if depart == Depart::Ordinateur {
            commande.arg(crate::AU_DEMARRAGE);
        }
        commande
    }))
}

fn echanger(fichier: &Path, numero: &str, paquet: &Path) -> io::Result<()> {
    let a_cote = paquet.with_file_name(A_COTE);
    retirer(&a_cote)?;
    fs::create_dir(&a_cote)?;
    let nouveau = a_cote.join(APPLI);
    let fait = executer(Command::new("/usr/bin/tar").arg("-xzf").arg(fichier).arg("-C").arg(&a_cote)).and_then(|_| {
        // Une appli mal rangée ne s'ouvrirait plus : mieux vaut le savoir avant.
        let dit = executer(Command::new("/usr/bin/plutil").args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"]).arg(nouveau.join("Contents/Info.plist")))?;
        if dit.trim() != numero {
            return Err(io::Error::other("un autre numéro"));
        }
        executer(Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict"]).arg(&nouveau))?;
        Ok(renameat_with(CWD, &nouveau, CWD, paquet, RenameFlags::EXCHANGE)?)
    });
    if fait.is_err() {
        retirer(&a_cote)?;
    }
    fait
}

fn retirer(dossier: &Path) -> io::Result<()> {
    match fs::remove_dir_all(dossier) {
        Err(cause) if cause.kind() != io::ErrorKind::NotFound => Err(cause),
        _ => Ok(()),
    }
}

fn executer(commande: &mut Command) -> io::Result<String> {
    let sortie = commande.stdin(Stdio::null()).output()?;
    if !sortie.status.success() {
        return Err(io::Error::other(format!("{:?} : {}", commande.get_program(), sortie.status)));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).into_owned())
}

/// Attend que l'ancienne Régie ait fini de se fermer : elle tient encore l'atelier, et une seconde ouverture lui serait renvoyée.
pub(crate) fn attendre(ancienne: Option<OsString>) {
    let Some(numero) = ancienne.and_then(|n| n.to_str()?.parse().ok()).filter(|n| *n > 0).and_then(Pid::from_raw) else { return };
    let debut = Instant::now();
    while test_kill_process(numero).is_ok() && debut.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod essais {
    use super::*;
    use tempfile::TempDir;

    fn lancer(programme: &str, arguments: &[&str], chemins: &[&Path]) {
        executer(Command::new(programme).args(arguments).args(chemins)).unwrap();
    }

    /// Une appli minuscule, signée comme l'est Régie : sans identité.
    fn appli(place: &Path, numero: &str) {
        let contenu = place.join("Contents");
        fs::create_dir_all(contenu.join("MacOS")).unwrap();
        fs::create_dir_all(contenu.join("Resources")).unwrap();
        fs::copy("/usr/bin/true", contenu.join("MacOS/regie")).unwrap();
        fs::write(contenu.join("Resources/numero"), numero).unwrap();
        fs::write(
            contenu.join("Info.plist"),
            format!("<plist version=\"1.0\"><dict><key>CFBundleExecutable</key><string>regie</string><key>CFBundleIdentifier</key><string>exemple.regie</string><key>CFBundleShortVersionString</key><string>{numero}</string></dict></plist>"),
        )
        .unwrap();
        lancer("/usr/bin/codesign", &["--force", "--sign", "-"], &[place]);
    }

    struct Scene(TempDir);

    impl Scene {
        fn neuve() -> Self {
            let scene = Self(tempfile::tempdir().unwrap());
            fs::create_dir_all(scene.0.path().join("ici")).unwrap();
            fs::create_dir_all(scene.0.path().join("envoi")).unwrap();
            appli(&scene.en_place(), "1.0.0");
            appli(&scene.envoyee(), "1.1.0");
            scene
        }

        /// L'utilisateur a pu la renommer.
        fn en_place(&self) -> PathBuf {
            self.0.path().join("ici/Ma Régie.app")
        }

        fn envoyee(&self) -> PathBuf {
            self.0.path().join("envoi").join(APPLI)
        }

        fn archive(&self) -> PathBuf {
            let archive = self.0.path().join("nouvelle.tar.gz");
            lancer("/usr/bin/tar", &["-czf"], &[&archive, Path::new("-C"), &self.0.path().join("envoi"), Path::new(".")]);
            archive
        }

        fn numero(&self) -> String {
            fs::read_to_string(self.en_place().join("Contents/Resources/numero")).unwrap()
        }

        fn a_cote(&self) -> bool {
            self.0.path().join("ici").join(A_COTE).exists()
        }
    }

    #[test]
    fn la_nouvelle_prend_la_place_et_garde_le_nom() {
        let scene = Scene::neuve();
        // Le reste d'une mise à jour coupée ne gêne pas la suivante.
        fs::create_dir_all(scene.0.path().join("ici").join(A_COTE).join(APPLI)).unwrap();
        echanger(&scene.archive(), "1.1.0", &scene.en_place()).unwrap();
        assert_eq!(scene.numero(), "1.1.0");
        lancer("/usr/bin/codesign", &["--verify", "--deep", "--strict"], &[&scene.en_place()]);
        // L'ancienne, encore en marche, reste entière à côté jusqu'à la prochaine ouverture.
        let ancienne = scene.0.path().join("ici").join(A_COTE).join(APPLI).join("Contents/Resources/numero");
        assert_eq!(fs::read_to_string(ancienne).unwrap(), "1.0.0");
    }

    #[test]
    fn le_nom_demande_est_celui_qui_est_publie() {
        assert!(include_str!("../../../outils/preparer-version.sh").contains(&format!("\"{}\"", fichier("${numero}"))));
    }

    #[test]
    fn au_moindre_ecart_rien_ne_bouge() {
        type Abime = fn(&Scene) -> PathBuf;
        let abimer: [(&str, Abime); 4] = [
            ("un autre numéro", |scene| {
                fs::remove_dir_all(scene.envoyee()).unwrap();
                appli(&scene.envoyee(), "1.2.0");
                scene.archive()
            }),
            ("une appli changée après sa signature", |scene| {
                fs::write(scene.envoyee().join("Contents/Resources/numero"), "changé").unwrap();
                scene.archive()
            }),
            ("pas d'appli dedans", |scene| {
                fs::rename(scene.envoyee(), scene.0.path().join("envoi/Autre.app")).unwrap();
                scene.archive()
            }),
            ("une archive coupée", |scene| {
                let archive = scene.archive();
                let entiere = fs::read(&archive).unwrap();
                fs::write(&archive, &entiere[..entiere.len() / 2]).unwrap();
                archive
            }),
        ];
        for (cas, abimer) in abimer {
            let scene = Scene::neuve();
            let archive = abimer(&scene);
            assert!(echanger(&archive, "1.1.0", &scene.en_place()).is_err(), "{cas}");
            assert_eq!((scene.numero().as_str(), scene.a_cote()), ("1.0.0", false), "{cas}");
        }
    }

    #[test]
    fn attend_la_fin_de_l_ancienne() {
        let mut ancienne = Command::new("/bin/sleep").arg("0.6").spawn().unwrap();
        let numero = ancienne.id().to_string();
        // Sans lui, le programme fini resterait inscrit : son lanceur, ici, c'est nous.
        let fin = std::thread::spawn(move || ancienne.wait());
        let debut = Instant::now();
        attendre(Some(numero.into()));
        assert!(debut.elapsed() >= Duration::from_millis(500) && debut.elapsed() < PATIENCE);
        fin.join().unwrap().unwrap();
        for rien in [None, Some("".into()), Some("-1".into()), Some("abc".into())] {
            let debut = Instant::now();
            attendre(rien);
            assert!(debut.elapsed() < Duration::from_millis(200));
        }
    }
}
