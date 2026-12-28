//! La connexion à Metricool. Le navigateur, le trousseau et Metricool sont toujours faux : aucun essai ne touche les vrais.
use super::plateau::script;
use super::*;
use crate::{Coffre, Navigateur, PanneCoffre, Secret};
use regie_formats::{CodeErreur, Evenement, MetricoolLu, MetricoolVu};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;

/// Rend le fichier au nom de la page demandée, dans une réponse au bon numéro. `code_<page>` : ce code, une seule fois.
/// `refus_<page>` : autant de refus d'abord. `<page>_suite` : ce qui se lit après la première réponse donnée.
const CURL: &str = r#"[ "$1" = --disable ] || exit 2
for adresse; do :; done
corps=$(cat)
printf '%s\n' "$*" >> '{faux}/appels'
printf '%s\n' "$corps" >> '{faux}/entrees'
[ -e '{faux}/muet' ] && exit 6
[ -e '{faux}/lent' ] && exec sleep 20
case "$adresse" in
*/register) page=inscription ;;
*/token) page=cles ;;
*) case "$*" in *'%{http_code} %header{mcp-session-id} http'*) ;; *) exit 2 ;; esac
  case "$corps" in
  *initialize*) page=bonjour ;;
  *notifications/*) printf '\n202 '; exit 0 ;;
  *getBrandSettings*) page=marques ;;
  *getScheduledPosts*) page=publications ;;
  *IGRE02*) page=instagram ;;
  *TKPO02*) page=tiktok ;;
  *YTVV02*) page=youtube ;;
  esac ;;
esac
if [ -e "{faux}/code_$page" ]; then
  code=$(cat "{faux}/code_$page"); rm "{faux}/code_$page"
  printf '{}\n%s ' "$code"; exit 0
fi
case "$page" in
inscription|cles) cat "{faux}/$page"; printf '\n200 ' ;;
*) refus=$(cat "{faux}/refus_$page" 2>/dev/null || echo 0)
  if [ "$refus" -gt 0 ]; then echo $((refus - 1)) > "{faux}/refus_$page"; page=refus; fi
  numero=$(printf '%s' "$corps" | sed -n 's/.*\\"id\\":\([0-9][0-9]*\).*/\1/p')
  printf 'event: message\ndata: {"jsonrpc":"2.0","id":%s,"result":%s}\n\n200 passage-7' "$numero" "$(cat "{faux}/$page")"
  if [ -e "{faux}/${page}_suite" ]; then mv "{faux}/${page}_suite" "{faux}/$page"; fi ;;
esac"#;

#[derive(Clone, Default)]
pub(super) struct Trousseau(pub Arc<Mutex<BTreeMap<String, String>>>);

impl Coffre for Trousseau {
    fn garder(&self, quoi: Secret, secret: &str) -> Result<(), PanneCoffre> {
        self.0.lock().unwrap().insert(quoi.nom(), secret.into());
        Ok(())
    }
    fn lire(&self, quoi: Secret) -> Result<Option<String>, PanneCoffre> {
        Ok(self.0.lock().unwrap().get(&quoi.nom()).cloned())
    }
    fn oublier(&self, quoi: Secret) -> Result<(), PanneCoffre> {
        self.0.lock().unwrap().remove(&quoi.nom());
        Ok(())
    }
}

/// Ce que l'utilisateur fait dans son navigateur.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Geste {
    Accepte,
    Refuse,
    /// Une page qui n'est pas celle de Régie revient d'abord.
    AutrePageDAbord,
    RienNeSouvre,
}

pub(super) struct Scene {
    pub banc: Banc,
    pub trousseau: Trousseau,
    pub reponse: Arc<Mutex<Geste>>,
    /// Les adresses ouvertes dans le navigateur.
    pub ouvertes: Arc<Mutex<Vec<String>>>,
}

fn revenir(retour: &str, questions: &str) -> String {
    let (hote, chemin) = retour.strip_prefix("http://").unwrap().split_once('/').unwrap();
    // Comme un navigateur : `localhost` se cherche en IPv6 d'abord.
    let place = if hote.starts_with("localhost") { "::1" } else { "127.0.0.1" };
    let mut ligne = TcpStream::connect((place, hote.split_once(':').unwrap().1.parse().unwrap())).unwrap();
    write!(ligne, "GET /{chemin}?{questions} HTTP/1.1\r\nHost: {hote}\r\n\r\n").unwrap();
    let mut page = String::new();
    ligne.read_to_string(&mut page).unwrap();
    page
}

fn navigateur(reponse: Arc<Mutex<Geste>>, ouvertes: Arc<Mutex<Vec<String>>>) -> Navigateur {
    Box::new(move |adresse| {
        ouvertes.lock().unwrap().push(adresse.into());
        let faire = *reponse.lock().unwrap();
        let lues: BTreeMap<String, String> = form_urlencoded::parse(adresse.split_once('?').unwrap().1.as_bytes()).into_owned().collect();
        let (retour, etat) = (lues["redirect_uri"].clone(), lues["state"].clone());
        if faire != Geste::RienNeSouvre {
            thread::spawn(move || {
                if faire == Geste::AutrePageDAbord {
                    assert!(revenir(&retour, "code=vole&state=autre").starts_with("HTTP/1.1 400"));
                    assert!(revenir(&retour.replace("/metricool", "/autre"), "").starts_with("HTTP/1.1 404"));
                }
                let suite = if faire == Geste::Refuse { "error=access_denied" } else { "code=mon-code" };
                revenir(&retour, &format!("{suite}&state={etat}"));
            });
        }
        faire != Geste::RienNeSouvre
    })
}

impl Scene {
    pub(super) fn neuve() -> Self {
        let Banc { dossier, regie } = Banc::pret();
        regie.fermer();
        let (trousseau, reponse, ouvertes) = (Trousseau::default(), Arc::new(Mutex::new(Geste::Accepte)), Arc::default());
        let curl = script(&dossier.path().join("curl"), &CURL.replace("{faux}", dossier.path().to_str().unwrap()));
        let regie = ouvrir_avec(dossier.path(), "ordi", Programmes { curl: Some(curl), ..Default::default() });
        let regie = regie.avec_coffre(Box::new(trousseau.clone())).avec_navigateur(navigateur(Arc::clone(&reponse), Arc::clone(&ouvertes)));
        let scene = Self { banc: Banc { dossier, regie }, trousseau, reponse, ouvertes };
        scene.poser("inscription", &json!({ "client_id": "client-1" }).to_string());
        scene.poser("cles", &json!({ "access_token": "acces-1", "refresh_token": "suite-1", "expires_in": 3600, "scope": "mcp:read" }).to_string());
        scene.poser("bonjour", &json!({ "protocolVersion": "2025-06-18", "capabilities": {} }).to_string());
        scene.rendre("marques", json!({ "data": [{ "id": 41, "label": "Ma marque", "networksData": { "instagramData": {}, "tiktokData": {}, "youtubeData": null } }] }));
        scene.rendre("publications", json!({ "data": [] }));
        scene.poser("refus", &json!({ "isError": true, "content": [{ "type": "text", "text": "The result exceeds the maximum allowed size." }] }).to_string());
        ["instagram", "tiktok", "youtube"].into_iter().for_each(|reseau| scene.rendre(reseau, json!({ "headers": [{ "columns": [], "rowCount": 0 }], "rows": [] })));
        scene
    }

    pub(super) fn poser(&self, nom: &str, texte: &str) {
        fs::write(self.banc.dossier.path().join(nom), texte).unwrap();
    }

    /// Le résultat d'un outil de Metricool : son JSON, écrit dans un texte.
    pub(super) fn rendre(&self, page: &str, donnees: Value) {
        self.poser(page, &json!({ "content": [{ "type": "text", "text": donnees.to_string() }] }).to_string());
    }

    pub(super) fn lu(&self, nom: &str) -> String {
        fs::read_to_string(self.banc.dossier.path().join(nom)).unwrap_or_default()
    }

    pub(super) fn connecter(&self) -> Result<MetricoolVu, Erreur> {
        match self.banc.agir(json!({ "type": "connecter_metricool" }))? {
            Reponse::ConnecterMetricool(vu) => Ok(vu),
            _ => unreachable!(),
        }
    }

    pub(super) fn lire(&self) -> Result<MetricoolLu, Erreur> {
        match self.banc.agir(json!({ "type": "lire_metricool" }))? {
            Reponse::LireMetricool(lu) => Ok(lu),
            _ => unreachable!(),
        }
    }

    pub(super) fn voir(&self) -> MetricoolVu {
        match self.banc.ok(json!({ "type": "metricool" })) {
            Reponse::Metricool(vu) => vu,
            _ => unreachable!(),
        }
    }
}

#[test]
fn l_accord_se_donne_dans_le_navigateur_et_pour_lire_seulement() {
    let scene = Scene::neuve();
    assert!(scene.voir().possible && !scene.voir().connecte);
    let recu = scene.banc.ecouter();
    let vu = scene.connecter().unwrap();
    assert!(vu.connecte && vu.lu_le.is_none());
    assert!(recu.try_iter().any(|e| e == Evenement::Metricool));
    let ouvertes = scene.ouvertes.lock().unwrap().clone();
    let [adresse] = &ouvertes[..] else { unreachable!("{ouvertes:?}") };
    assert!(adresse.starts_with("https://app.metricool.com/oauth/authorize?response_type=code&client_id=client-1&redirect_uri=http%3A%2F%2F127.0.0.1%3A"), "{adresse}");
    assert!(adresse.contains("scope=mcp%3Aread&") && adresse.contains("code_challenge_method=S256") && !adresse.contains("write"), "{adresse}");
    let entrees = scene.lu("entrees");
    assert!(entrees.contains("grant_type=authorization_code&code=mon-code") && entrees.contains("code_verifier=") && !entrees.contains("write"));
    // Ce qui est secret ne passe ni par les arguments, ni par les fichiers de Régie, ni par ses traces.
    assert!(!scene.lu("appels").contains("mon-code"));
    for entree in fs::read_dir(scene.banc.dossier.path().join("ordi")).unwrap().flatten().filter(|e| e.path().is_file()) {
        let texte = String::from_utf8_lossy(&fs::read(entree.path()).unwrap()).into_owned();
        assert!(!["acces-1", "suite-1", "mon-code"].iter().any(|s| texte.contains(s)), "{:?}", entree.path());
    }
}

#[test]
fn une_reponse_d_ailleurs_ne_connecte_pas_et_n_arrete_rien() {
    let scene = Scene::neuve();
    *scene.reponse.lock().unwrap() = Geste::AutrePageDAbord;
    assert!(scene.connecter().unwrap().connecte);
    assert!(!scene.lu("entrees").contains("vole"));
}

#[test]
fn un_refus_un_navigateur_ferme_ou_un_droit_d_ecrire_ne_connectent_rien() {
    let scene = Scene::neuve();
    *scene.reponse.lock().unwrap() = Geste::Refuse;
    assert_eq!(scene.connecter().unwrap_err().code, CodeErreur::DemandeInvalide);
    *scene.reponse.lock().unwrap() = Geste::RienNeSouvre;
    assert_eq!(scene.connecter().unwrap_err().code, CodeErreur::ProgrammeAbsent);
    *scene.reponse.lock().unwrap() = Geste::Accepte;
    scene.poser("cles", &json!({ "access_token": "acces-1", "scope": "mcp:read mcp:write" }).to_string());
    scene.connecter().unwrap_err();
    assert!(!scene.voir().connecte && scene.trousseau.0.lock().unwrap().is_empty());
    assert_eq!(scene.lire().unwrap_err().code, CodeErreur::Introuvable);
}

#[test]
fn metricool_qui_refuse_le_numero_de_l_ordinateur_recoit_son_nom() {
    let scene = Scene::neuve();
    scene.poser("code_inscription", "400");
    assert!(scene.connecter().unwrap().connecte);
    assert!(scene.ouvertes.lock().unwrap()[0].contains("redirect_uri=http%3A%2F%2Flocalhost%3A"));
}

#[test]
fn la_cle_se_renouvelle_seule_et_la_nouvelle_est_gardee() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    scene.poser("cles", &json!({ "access_token": "acces-2", "refresh_token": "suite-2", "expires_in": 3600 }).to_string());
    scene.poser("code_publications", "401");
    scene.lire().unwrap();
    assert!(scene.lu("entrees").contains("grant_type=refresh_token&refresh_token=suite-1"));
    assert!(scene.lu("entrees").contains("Bearer acces-2"));
    assert!(scene.trousseau.0.lock().unwrap().values().any(|v| v.contains("suite-2")));
    // Retiré chez Metricool : l'utilisateur sait quoi faire, et rien ne se perd.
    scene.poser("code_publications", "401");
    scene.poser("code_cles", "400");
    let panne = scene.lire().unwrap_err();
    assert!(panne.message.contains("Connecte Metricool à nouveau"), "{}", panne.message);
    assert!(scene.voir().connecte && scene.voir().lu_le.is_some());
}

#[test]
fn deconnecter_ne_laisse_ni_cle_ni_copie() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    scene.lire().unwrap();
    assert!(scene.lu("ordi/metricool.json").contains("lu_le"));
    scene.banc.ok(json!({ "type": "oublier_metricool" }));
    assert!(scene.trousseau.0.lock().unwrap().is_empty() && scene.lu("ordi/metricool.json").is_empty());
    assert!(!scene.voir().connecte);
}

#[test]
fn sans_reseau_ou_sans_navigateur_regie_le_dit() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    scene.poser("muet", "");
    let panne = scene.lire().unwrap_err();
    assert!(panne.reessayable && panne.message.contains("connexion à internet"), "{}", panne.message);
    let banc = Banc::pret();
    let vu = match banc.ok(json!({ "type": "metricool" })) { Reponse::Metricool(vu) => vu, _ => unreachable!() };
    assert!(!vu.possible);
    assert_eq!(code(banc.agir(json!({ "type": "connecter_metricool" }))), CodeErreur::ProgrammeAbsent);
}

#[test]
fn une_copie_illisible_se_met_de_cote() {
    let scene = Scene::neuve();
    scene.connecter().unwrap();
    scene.poser("ordi/metricool.json", "{ pas du json");
    assert!(!scene.voir().connecte);
    assert!(scene.lu("ordi/metricool.illisible.json").starts_with("{ pas"));
}
