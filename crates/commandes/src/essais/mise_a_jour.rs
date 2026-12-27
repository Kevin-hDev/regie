//! Mettre Régie à jour. `curl` est toujours un faux ; la clé et la signature sont l'exemple public de `minisign-verify`.
use super::fabrique::attendre;
use super::plateau::script;
use super::*;
use crate::Installateur;
use base64::prelude::{Engine, BASE64_STANDARD};
use regie_formats::{CodeErreur, EtatTravail, GenreTravail, Travail, DEPOT};
use std::sync::{mpsc, Arc, Mutex};

/// Le nom et le contenu que l'exemple signe.
const NOM: &str = "test";
const CONTENU: &[u8] = b"test";
const CLE: &str = "untrusted comment: minisign public key\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
const SIGNATURE: &str = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1633700835\tfile:test\tprehashed\nwLMDjy9FLAuxZ3q4NlEvkgtyhrr0gtTu6KC4KBJdITbbOeAi1zBIYo0v4iTgt8jJpIidRJnp94ABQkJAgAooBQ==";
const PAS_LA_BONNE: &str = "Le fichier reçu n'est pas celui de Régie : il est effacé, et rien n'a été installé. Réessaie plus tard.";

/// Dit la dernière version, ou envoie ce que GitHub aurait. Rien à envoyer : il échoue.
const CURL: &str = r#"printf '%s\n' "$*" >> '{faux}/appels'
sortie=; tete=; adresse=
while [ $# -gt 0 ]; do
  case "$1" in --output) sortie=$2;; --dump-header) tete=$2;; --url) adresse=$2;; esac
  shift
done
[ -z "$sortie" ] && exec cat '{faux}/reponse'
printf 'HTTP/2 302\r\ncontent-length: 0\r\n\r\nHTTP/2 200\r\nContent-Length: 4\r\n\r\n' > "$tete"
case "$adresse" in *.sig) cp '{faux}/signature' "$sortie";; *) cp '{faux}/paquet' "$sortie";; esac || exit 22"#;

/// Ce que l'installateur a reçu : le contenu du fichier et le numéro.
type Recus = Arc<Mutex<Vec<(Vec<u8>, String)>>>;

struct Scene {
    dossier: TempDir,
    regie: Regie,
    recus: Recus,
}

impl Scene {
    fn avec(fichier: fn(&str) -> String, refus: Option<&'static str>) -> Self {
        let dossier = tempfile::tempdir().unwrap();
        let curl = script(&dossier.path().join("curl"), &CURL.replace("{faux}", dossier.path().to_str().unwrap()));
        let recus = Recus::default();
        let lieux = Lieux { donnees: dossier.path().join("ordi"), personnel: dossier.path().join("perso") };
        let vus = Arc::clone(&recus);
        let installer = move |fichier: &Path, numero: &str| {
            vus.lock().unwrap().push((fs::read(fichier).unwrap(), numero.to_owned()));
            refus.map_or(Ok(()), |message| Err(Erreur::new(CodeErreur::Disque, message)))
        };
        let regie = Regie::ouvrir(lieux, Programmes { curl: Some(curl), ..Default::default() }, "0.1.0").unwrap();
        let regie = regie.avec_installateur(Installateur { cle: BASE64_STANDARD.encode(CLE), fichier, installer: Box::new(installer) });
        let scene = Self { dossier, regie, recus };
        scene.envoie("reponse", format!("\n{DEPOT}/releases/tag/v0.2.0"));
        scene.envoie("signature", BASE64_STANDARD.encode(SIGNATURE));
        scene.envoie("paquet", CONTENU);
        scene.regie.agir(action(json!({ "type": "version" }))).unwrap();
        scene.regie.versions.attendre();
        scene
    }

    fn neuve() -> Self {
        Self::avec(|_| NOM.into(), None)
    }

    fn envoie(&self, nom: &str, contenu: impl AsRef<[u8]>) {
        fs::write(self.dossier.path().join(nom), contenu).unwrap();
    }

    fn lancer(&self) -> Result<Travail, Erreur> {
        match self.regie.agir(action(json!({ "type": "mettre_a_jour" })))? {
            Reponse::MettreAJour(travail) => Ok(travail),
            _ => unreachable!(),
        }
    }

    fn etat(&self, travail: &Travail) -> EtatTravail {
        self.regie.travaux.liste().into_iter().find(|t| t.id == travail.id).unwrap().etat
    }

    fn fin(&self, travail: &Travail) -> EtatTravail {
        attendre("la fin de la mise à jour", || Some(self.etat(travail)).filter(|e| !matches!(e, EtatTravail::EnAttente | EtatTravail::EnCours { .. })))
    }

    fn installes(&self) -> usize {
        self.recus.lock().unwrap().len()
    }

    fn recu(&self) -> PathBuf {
        self.dossier.path().join("ordi/mise-a-jour").join(NOM)
    }
}

fn echec(message: &str) -> EtatTravail {
    EtatTravail::Echec { message: message.into() }
}

#[test]
fn telecharge_verifie_puis_installe() {
    let scene = Scene::neuve();
    let travail = scene.lancer().unwrap();
    assert_eq!((travail.genre, &travail.video), (GenreTravail::MiseAJour, &None));
    assert_eq!(scene.fin(&travail), EtatTravail::Fini { adresse: None });
    assert_eq!(*scene.recus.lock().unwrap(), [(CONTENU.to_vec(), "0.2.0".to_owned())]);
    let appels = fs::read_to_string(scene.dossier.path().join("appels")).unwrap();
    let demandes: Vec<_> = appels.lines().skip(1).collect();
    for (demande, fin) in demandes.iter().zip([".sig", ""]) {
        assert!(demande.starts_with("--disable --proto =https --proto-redir =https "), "{demande}");
        assert!(demande.ends_with(&format!(" --url {DEPOT}/releases/download/v0.2.0/{NOM}{fin}")), "{demande}");
    }
    assert_eq!(demandes.len(), 2);
}

/// La signature d'abord : ni un fichier changé, ni un autre fichier de Régie, ni la signature d'un autre.
#[test]
fn rien_ne_s_installe_sans_la_bonne_signature() {
    let change = SIGNATURE.replace("file:test", "file:tests");
    let ancienne = SIGNATURE.replace("RUQf6LRC", "RUQf6LRD");
    let cas: [(&str, Vec<u8>); 6] = [
        ("paquet", b"tesT".to_vec()),
        ("paquet", Vec::new()),
        ("signature", Vec::new()),
        ("signature", SIGNATURE.into()),
        ("signature", BASE64_STANDARD.encode(change).into()),
        ("signature", BASE64_STANDARD.encode(ancienne).into()),
    ];
    for (rang, (nom, contenu)) in cas.into_iter().enumerate() {
        let scene = Scene::neuve();
        scene.envoie(nom, contenu);
        assert_eq!(scene.fin(&scene.lancer().unwrap()), echec(PAS_LA_BONNE), "{rang}");
        assert_eq!((scene.installes(), scene.recu().exists()), (0, false), "{rang}");
    }
}

/// Bien signé par Régie, mais pour une autre version ou un autre ordinateur.
#[test]
fn une_autre_version_ne_passe_pas_pour_la_nouvelle() {
    let scene = Scene::avec(|numero| format!("Regie_{numero}"), None);
    assert_eq!(scene.fin(&scene.lancer().unwrap()), echec(PAS_LA_BONNE));
    assert_eq!(scene.installes(), 0);
}

#[test]
fn un_echec_se_dit_et_se_recommence() {
    let scene = Scene::neuve();
    fs::remove_file(scene.dossier.path().join("paquet")).unwrap();
    let EtatTravail::Echec { message } = scene.fin(&scene.lancer().unwrap()) else { unreachable!() };
    assert!(message.starts_with("La mise à jour n'a pas pu se télécharger."), "{message}");
    scene.envoie("paquet", CONTENU);
    assert_eq!(scene.fin(&scene.lancer().unwrap()), EtatTravail::Fini { adresse: None });
    let scene = Scene::avec(|_| NOM.into(), Some("Pas de place."));
    assert_eq!(scene.fin(&scene.lancer().unwrap()), echec("Pas de place."));
    assert!(!scene.recu().exists());
}

#[test]
fn les_autres_travaux_finissent_d_abord() {
    let scene = Scene::neuve();
    for arrete in [true, false] {
        let (finir, attend) = mpsc::channel::<()>();
        scene.regie.travaux.lancer(GenreTravail::Menage, None, None, move |_| Ok(attend.recv().err().map(|_| String::new()))).unwrap();
        let travail = scene.lancer().unwrap();
        attendre("le fichier reçu", || matches!(scene.etat(&travail), EtatTravail::EnCours { part } if part >= 1.0).then_some(()));
        // Demandée deux fois : c'est la même.
        assert_eq!(scene.lancer().unwrap().id, travail.id);
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert_eq!(scene.installes(), 0);
        if arrete {
            scene.regie.agir(action(json!({ "type": "arreter_travail", "travail": travail.id }))).unwrap();
            assert_eq!(scene.fin(&travail), EtatTravail::Arrete);
        }
        drop(finir);
        if !arrete {
            assert_eq!(scene.fin(&travail), EtatTravail::Fini { adresse: None });
        }
        assert_eq!(scene.installes(), usize::from(!arrete));
    }
}

#[test]
fn rien_a_installer_se_dit() {
    let mut scene = Scene::neuve();
    let installable = |scene: &Scene| matches!(scene.regie.agir(action(json!({ "type": "version" }))), Ok(Reponse::Version(vue)) if vue.installable);
    assert!(installable(&scene));
    scene.regie.installateur = None;
    assert!(!installable(&scene));
    let refus = scene.lancer().unwrap_err();
    assert!(refus.message.starts_with("Régie ne peut pas se mettre à jour toute seule ici."), "{}", refus.message);
    let scene = Scene::neuve();
    scene.regie.etat().unwrap().reglages.versions.lue = Some("0.1.0".into());
    assert_eq!(scene.lancer().unwrap_err().message, "Régie est déjà à jour.");
}

#[test]
fn le_reste_d_une_mise_a_jour_s_efface_a_l_ouverture() {
    let scene = Scene::neuve();
    scene.fin(&scene.lancer().unwrap());
    assert!(scene.recu().exists());
    scene.regie.fermer();
    let lieux = Lieux { donnees: scene.dossier.path().join("ordi"), personnel: scene.dossier.path().join("perso") };
    Regie::ouvrir(lieux, Programmes::default(), "0.2.0").unwrap();
    assert!(!scene.dossier.path().join("ordi/mise-a-jour").exists());
}
