//! La nouvelle version. `curl` est toujours un faux : aucun essai n'interroge le vrai GitHub.
use super::plateau::{script, vivant};
use super::*;
use regie_formats::{CodeErreur, Evenement, VersionVue, DEPOT};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Note ses arguments et son numéro, puis rend le contenu de `reponse`. `echoue` : il rate. `dort` : il ne répond pas.
const CURL: &str = r#"printf '%s\n' "$*" >> '{faux}/appels'
echo $$ > '{faux}/numero'
[ -e '{faux}/dort' ] && exec sleep 30
[ -e '{faux}/echoue' ] && exit 22
cat '{faux}/reponse'"#;

const PLUS_TARD_MS: u64 = 61 * 60_000;

struct Scene {
    dossier: TempDir,
    version: &'static str,
    regie: Arc<Regie>,
}

fn ouvrir_regie(dossier: &Path, version: &str) -> Arc<Regie> {
    let curl = script(&dossier.join("curl"), &CURL.replace("{faux}", dossier.to_str().unwrap()));
    let lieux = Lieux { donnees: dossier.join("ordi"), personnel: dossier.join("perso") };
    Arc::new(Regie::ouvrir(lieux, Programmes { curl: Some(curl), ..Default::default() }, version).unwrap())
}

fn sorti(numero: &str) -> String {
    format!("HTTP/2 302 \r\nlocation: ailleurs\r\n\r\n\n{DEPOT}/releases/tag/v{numero}")
}

impl Scene {
    fn avec(version: &'static str, reponse: &str) -> Self {
        let dossier = tempfile::tempdir().unwrap();
        fs::write(dossier.path().join("reponse"), reponse).unwrap();
        let regie = ouvrir_regie(dossier.path(), version);
        Self { dossier, version, regie }
    }

    fn neuve(reponse: &str) -> Self {
        Self::avec("0.1.0", reponse)
    }

    fn faux(&self, nom: &str) -> PathBuf {
        self.dossier.path().join(nom)
    }

    fn rouvrir(&mut self) {
        self.regie.fermer();
        self.regie = ouvrir_regie(self.dossier.path(), self.version);
    }

    /// Ce que l'écran demande en s'ouvrant, puis la réponse de GitHub, attendue. Rend les annonces reçues.
    fn lancement(&self) -> usize {
        let (envoi, recu) = mpsc::channel();
        self.regie.ecouter(Box::new(move |e| drop(envoi.send(e))));
        self.vue();
        self.regie.versions.attendre();
        recu.try_iter().filter(|e| matches!(e, Evenement::Version)).count()
    }

    fn vue(&self) -> VersionVue {
        let Reponse::Version(v) = self.regie.agir(action(json!({ "type": "version" }))).unwrap() else { unreachable!() };
        v
    }

    /// Le bouton « Chercher maintenant ».
    fn demander(&self) -> Result<VersionVue, regie_formats::Erreur> {
        let Reponse::DemanderVersion(v) = self.regie.agir(action(json!({ "type": "demander_version" })))? else { unreachable!() };
        Ok(v)
    }

    fn appels(&self) -> Vec<String> {
        fs::read_to_string(self.faux("appels")).unwrap_or_default().lines().map(str::to_owned).collect()
    }

    fn reglages(&self) -> Value {
        serde_json::from_slice(&fs::read(self.faux("ordi/reglages.json")).unwrap()).unwrap()
    }

    fn journal(&self) -> String {
        fs::read_to_string(self.faux("ordi/journal.jsonl")).unwrap_or_default()
    }
}

#[test]
fn une_version_plus_recente_se_dit_une_fois() {
    let mut scene = Scene::neuve(&sorti("0.2.0"));
    assert_eq!(scene.vue(), VersionVue { chercher: true, nouvelle: None, installable: false, depot: DEPOT.into(), page: format!("{DEPOT}/releases/latest") });
    assert_eq!(scene.lancement(), 1);
    assert_eq!(scene.vue().nouvelle.as_deref(), Some("0.2.0"));
    assert_eq!(scene.appels(), [format!("--disable --proto =https --silent --head --max-time 10 --max-filesize 65536 --write-out \\n%{{redirect_url}} {DEPOT}/releases/latest")]);
    scene.rouvrir();
    crate::horloge::AVANCE_MS.set(PLUS_TARD_MS);
    assert_eq!(scene.lancement(), 0);
    assert_eq!((scene.appels().len(), scene.vue().nouvelle.as_deref()), (2, Some("0.2.0")));
}

#[test]
fn jamais_deux_demandes_dans_la_meme_heure() {
    let mut scene = Scene::neuve("");
    fs::write(scene.faux("echoue"), "").unwrap();
    scene.lancement();
    scene.lancement();
    scene.rouvrir();
    scene.lancement();
    assert_eq!(scene.appels().len(), 1);
    assert!(scene.journal().contains("version_non_lue"));
    crate::horloge::AVANCE_MS.set(PLUS_TARD_MS);
    scene.lancement();
    assert_eq!(scene.appels().len(), 2);
    // Une date dans le futur, ou illisible, compte comme ancienne.
    for (rang, date) in ["2999-01-01T00:00:00Z", "hier"].into_iter().enumerate() {
        scene.regie.fermer();
        let mut reglages = scene.reglages();
        reglages["versions"]["demandee_le"] = json!(date);
        fs::write(scene.faux("ordi/reglages.json"), reglages.to_string()).unwrap();
        scene.rouvrir();
        scene.lancement();
        assert_eq!(scene.appels().len(), 3 + rang);
    }
}

#[test]
fn demandee_elle_part_dans_l_heure_et_meme_eteinte() {
    let scene = Scene::neuve(&sorti("0.1.0"));
    scene.lancement();
    fs::write(scene.faux("reponse"), sorti("0.2.0")).unwrap();
    scene.regie.agir(action(json!({ "type": "chercher_versions", "oui": false }))).unwrap();
    let vue = scene.demander().unwrap();
    assert_eq!((vue.chercher, vue.nouvelle.as_deref(), scene.appels().len()), (false, Some("0.2.0"), 2));
    // Elle compte comme la demande de l'heure.
    scene.regie.agir(action(json!({ "type": "chercher_versions", "oui": true }))).unwrap();
    scene.lancement();
    assert_eq!(scene.appels().len(), 2);
}

#[test]
fn demandee_son_echec_dit_pourquoi() {
    let scene = Scene::neuve(&sorti("0.2.0"));
    scene.demander().unwrap();
    fs::write(scene.faux("reponse"), "").unwrap();
    let muette = scene.demander().unwrap_err();
    assert!(muette.reessayable && muette.message.contains("sans numéro de version"), "{}", muette.message);
    fs::write(scene.faux("echoue"), "").unwrap();
    let coupee = scene.demander().unwrap_err();
    assert!(coupee.reessayable && coupee.message.contains("n'a pas pu joindre GitHub"), "{}", coupee.message);
    assert_eq!(scene.vue().nouvelle.as_deref(), Some("0.2.0"));
    assert_eq!(scene.journal().matches("version_non_lue").count(), 2);
}

#[test]
fn eteint_rien_ne_part() {
    let mut scene = Scene::neuve(&sorti("0.2.0"));
    let Reponse::ChercherVersions(vue) = scene.regie.agir(action(json!({ "type": "chercher_versions", "oui": false }))).unwrap() else { unreachable!() };
    assert!(!vue.chercher);
    scene.rouvrir();
    assert_eq!(scene.lancement(), 0);
    assert_eq!((scene.appels().len(), scene.vue().chercher), (0, false));
}

#[test]
fn une_reponse_qui_n_est_pas_un_numero_ne_change_rien() {
    let bon = format!("{DEPOT}/releases/tag/v");
    let cas = [
        "https://exemple.org/releases/tag/v9.0.0".to_owned(),
        format!("\n{DEPOT}/releases"),
        String::new(),
        format!("{bon}1.2"),
        format!("{bon}1.2.3-beta"),
        format!("{bon}01.2.3"),
        format!("{bon}+1.2.3"),
        format!("{bon}1.2.3/../x"),
        format!("{bon}99999999999.0.0"),
        format!("{bon}1.2\n.3"),
        format!("{bon}9.0.0\n"),
        format!("{}\n{bon}9.0.0", "x".repeat(200 * 1024)),
    ];
    for reponse in cas {
        let scene = Scene::neuve(&reponse);
        let debut: String = reponse.chars().take(80).collect();
        assert_eq!((scene.lancement(), scene.vue().nouvelle), (0, None), "{debut}");
        assert_eq!(scene.reglages()["versions"]["lue"], Value::Null, "{debut}");
        assert!(scene.journal().contains("version_non_lue"), "{debut}");
    }
}

#[test]
fn dix_vient_apres_neuf() {
    let scene = Scene::avec("0.9.0", &sorti("0.10.0"));
    assert_eq!((scene.lancement(), scene.vue().nouvelle.as_deref()), (1, Some("0.10.0")));
}

#[test]
fn la_meme_ou_une_plus_ancienne_ne_se_dit_pas() {
    for numero in ["0.1.0", "0.0.9"] {
        let scene = Scene::neuve(&sorti(numero));
        assert_eq!((scene.lancement(), scene.vue().nouvelle), (0, None), "{numero}");
        assert_eq!(scene.reglages()["versions"]["lue"], json!(numero));
    }
}

#[test]
fn fermer_n_attend_pas_une_reponse_qui_ne_vient_pas() {
    let scene = Scene::neuve("");
    fs::write(scene.faux("dort"), "").unwrap();
    scene.vue();
    super::fabrique::attendre("curl", || fs::read_to_string(scene.faux("numero")).ok().filter(|n| n.ends_with('\n')));
    let debut = Instant::now();
    scene.regie.fermer();
    assert!(debut.elapsed() < Duration::from_secs(2));
    assert!(!vivant(&scene.faux("numero")));
}

#[test]
fn le_journal_se_montre_et_ne_s_envoie_pas() {
    const REFUS: &str = "Le journal se montre seulement dans son dossier.";
    let scene = Scene::neuve("");
    let journal = json!({ "type": "journal" });
    scene.vue();
    let montre = scene.regie.montrable(&serde_json::from_value(journal.clone()).unwrap()).unwrap();
    assert_eq!(montre, scene.faux("ordi/journal.jsonl"));
    for demande in [
        json!({ "type": "examiner_fichier", "fichier": journal }),
        json!({ "type": "transformer", "fichiers": [journal], "outil": { "type": "volume", "lufs": -14.0 } }),
        json!({ "type": "jeter", "fichiers": [journal] }),
        json!({ "type": "ouvrir_envoi", "fichiers": [journal], "legende_de": null }),
    ] {
        let refus = scene.regie.agir(action(demande)).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::DemandeInvalide, REFUS));
    }
    fs::remove_file(montre).unwrap();
    assert_eq!(scene.regie.montrable(&serde_json::from_value(journal).unwrap()).unwrap_err().code, CodeErreur::Introuvable);
}
