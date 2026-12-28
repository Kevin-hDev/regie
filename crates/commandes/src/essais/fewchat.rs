//! Fewchat connecté. Le Fewchat, `curl` et le trousseau sont toujours faux : aucun essai ne touche les vrais.
use super::automations::{contenu, liste};
use super::plateau::script;
use super::*;
use crate::{Coffre, PanneCoffre, Secret};
use regie_formats::{AutomationsVues, CodeErreur, ConnexionFewchat, ContenuAutomation, EtatAutomation, GenreDeclencheur, OrigineAutomation};
use std::sync::{Arc, Mutex};

const SECRET: &str = r#"mot "de" passe\ secret"#;

/// Rend le fichier au nom de la page demandée. `code` : il répond toujours cela. `muet` : il échoue comme sans réseau.
const CURL: &str = r#"[ "$1" = --disable ] || exit 2
for adresse; do :; done
printf '%s\n' "$*" >> '{faux}/appels'
cat > '{faux}/entree'
[ -e '{faux}/muet' ] && exit 6
[ -e '{faux}/lent' ] && exec sleep 20
[ -e '{faux}/code' ] && { printf '<html>non</html>\n%s' "$(cat '{faux}/code')"; exit 0; }
page=$(printf '%s' "${adresse#https://*/}" | tr '/?=' '___')
[ -e "{faux}/$page" ] && { cat "{faux}/$page"; printf '\n200'; exit 0; }
printf 'not found\n404'"#;

#[derive(Clone, Default)]
pub(super) struct FauxCoffre(pub Arc<Mutex<Option<String>>>, pub Arc<Mutex<bool>>);

impl Coffre for FauxCoffre {
    fn garder(&self, _: Secret, secret: &str) -> Result<(), PanneCoffre> {
        if *self.1.lock().unwrap() { return Err(PanneCoffre) }
        *self.0.lock().unwrap() = Some(secret.into());
        Ok(())
    }
    fn lire(&self, _: Secret) -> Result<Option<String>, PanneCoffre> {
        if *self.1.lock().unwrap() { Err(PanneCoffre) } else { Ok(self.0.lock().unwrap().clone()) }
    }
    fn oublier(&self, _: Secret) -> Result<(), PanneCoffre> {
        if *self.1.lock().unwrap() { return Err(PanneCoffre) }
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

/// La page d'une automation, comme Fewchat l'écrit.
pub(super) fn page(numero: u64, nom: &str, etat: &str, graphe: Value, toutes: &[u64]) -> String {
    let toutes: Vec<Value> = toutes.iter().map(|n| json!({ "id": n, "name": "x" })).collect();
    let donnees = json!({ "id": numero, "name": nom, "status": etat, "graph": graphe, "published": null, "metrics": { "sends": 40, "contacts": 38, "opened": 30, "clicked": 12 },
        "media": [{ "id": "m1", "label": "La vidéo du guide" }], "automations": toutes });
    format!("<html><a href=\"/admin/automations\">x</a><script type=\"application/json\" id=\"fe-data\">{}</script><script>fe()</script></html>", donnees.to_string().replace('<', "\\u003c"))
}

pub(super) fn graphe() -> Value {
    json!({
        "trigger": { "source": "comment", "keyword": "guide, le guide", "media_id": "m1", "public_reply": "Regarde tes messages\nC'est envoyé" },
        "more": [{ "id": "t2", "source": "dm", "keyword": "guide", "media_id": null, "public_reply": null }],
        "nodes": [
            { "id": "trigger", "kind": "trigger", "data": {} },
            { "id": "a", "kind": "message", "data": { "bubbles": [{ "text": "Tu veux <b>le lien</b> ?", "buttons": [{ "id": "b1", "title": "Je le veux" }] }], "quick_replies": [] } },
            { "id": "c", "kind": "condition", "data": { "match": "all", "rules": [{ "field": "follows", "op": "is", "value": "" }] } },
            { "id": "m", "kind": "message", "data": { "bubbles": [{ "text": "Le voici", "buttons": [{ "id": "b2", "title": "Ouvrir", "url": "https://exemple.test/guide" }] }], "quick_replies": [] } },
            { "id": "n", "kind": "message", "data": { "bubbles": [{ "text": "Abonne-toi d'abord", "buttons": [] }], "quick_replies": [{ "id": "q1", "title": "C'est fait" }] } }
        ],
        "edges": [{ "from": "trigger", "port": "next", "to": "a" }, { "from": "a", "port": "b1", "to": "c" }, { "from": "c", "port": "yes", "to": "m" }, { "from": "c", "port": "no", "to": "n" }, { "from": "n", "port": "q1", "to": "c" }]
    })
}

struct Scene {
    banc: Banc,
    coffre: FauxCoffre,
}

impl Scene {
    fn neuve() -> Self {
        let Banc { dossier, regie } = Banc::pret();
        regie.fermer();
        let coffre = FauxCoffre::default();
        let regie = Self::ouvrir(dossier.path(), &coffre);
        let scene = Self { banc: Banc { dossier, regie }, coffre };
        scene.poser("admin_automations", "<a href=\"/admin/automations\">x</a><a class=\"nm\" href=\"/admin/flows/menu\">x</a><a class=\"nm\" href=\"/admin/flows/7\">x</a>");
        scene.poser("admin_flows_7", &page(7, "Le guide", "live", graphe(), &[7, 9]));
        scene.poser("admin_flows_9", &page(9, "L'ancienne", "off", graphe(), &[7, 9]));
        scene
    }

    fn ouvrir(dossier: &Path, coffre: &FauxCoffre) -> Regie {
        let curl = script(&dossier.join("curl"), &CURL.replace("{faux}", dossier.to_str().unwrap()));
        ouvrir_avec(dossier, "ordi", Programmes { curl: Some(curl), ..Default::default() }).avec_coffre(Box::new(coffre.clone()))
    }

    fn poser(&self, nom: &str, texte: &str) {
        fs::write(self.banc.dossier.path().join(nom), texte).unwrap();
    }

    fn lu(&self, nom: &str) -> String {
        fs::read_to_string(self.banc.dossier.path().join(nom)).unwrap_or_default()
    }

    fn connecter(&self, adresse: &str) -> Result<AutomationsVues, Erreur> {
        match self.banc.agir(json!({ "type": "connecter_fewchat", "adresse": adresse, "cle": { "type": "mot_de_passe", "secret": SECRET } }))? {
            Reponse::ConnecterFewchat(vues) => Ok(vues),
            _ => unreachable!(),
        }
    }

    fn par_instagram(&self, session: &str) -> Result<AutomationsVues, Erreur> {
        match self.banc.agir(json!({ "type": "connecter_fewchat", "adresse": "mon-fewchat.exemple.test", "cle": { "type": "session", "secret": session } }))? {
            Reponse::ConnecterFewchat(vues) => Ok(vues),
            _ => unreachable!(),
        }
    }

    fn relire(&self) -> Result<Reponse, Erreur> {
        self.banc.agir(json!({ "type": "lire_fewchat" }))
    }
}

#[test]
fn fewchat_connecte_montre_ses_automations() {
    let scene = Scene::neuve();
    let vues = scene.connecter("https://Mon-Fewchat.exemple.test/admin/automations?tab=all").unwrap();
    assert_eq!(vues.fewchat.adresse.as_deref(), Some("https://mon-fewchat.exemple.test"));
    let [guide, ancienne] = &vues.liste[..] else { unreachable!("{:?}", vues.liste) };
    assert_eq!((ancienne.contenu.nom.as_str(), ancienne.contenu.etat), ("L'ancienne", EtatAutomation::Coupee));
    assert!(matches!(&guide.origine, OrigineAutomation::Fewchat { page, .. } if page == "https://mon-fewchat.exemple.test/admin/flows/7"));
    let c = &guide.contenu;
    assert_eq!((c.nom.as_str(), c.etat, c.outil.as_str(), c.publication.as_str()), ("Le guide", EtatAutomation::EnService, "Fewchat", "La vidéo du guide"));
    assert_eq!((c.envoyes, c.clics, c.abonnes_seulement), (Some(40), Some(12), Some(true)));
    assert_eq!(c.declencheurs.iter().map(|d| (d.genre, d.mots.join("|"))).collect::<Vec<_>>(), [(GenreDeclencheur::Commentaire, "guide|le guide".into()), (GenreDeclencheur::MessagePrive, "guide".into())]);
    assert_eq!(c.reponses, ["Regarde tes messages", "C'est envoyé"]);
    let messages: Vec<_> = c.messages.iter().map(|m| (m.quand.as_str(), m.texte.as_str(), m.boutons.iter().map(|b| format!("{}>{}", b.texte, b.lien)).collect::<String>())).collect();
    assert_eq!(messages, [
        ("", "Tu veux <b>le lien</b> ?", "Je le veux>".to_owned()),
        ("Si la personne est abonnée", "Le voici", "Ouvrir>https://exemple.test/guide".to_owned()),
        ("Si la personne n'est pas abonnée", "Abonne-toi d'abord", "C'est fait>".to_owned()),
    ]);
}

#[test]
fn le_mot_de_passe_ne_va_qu_au_trousseau_et_a_curl() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    assert_eq!(scene.coffre.0.lock().unwrap().as_deref(), Some(SECRET));
    assert_eq!(scene.lu("entree"), "user = \"cli:mot \\\"de\\\" passe\\\\ secret\"\n");
    // Une demande de lecture, chiffrée, qui ne suit aucun renvoi.
    let appels = scene.lu("appels");
    assert!(appels.lines().all(|a| a.contains("--proto =https") && !a.contains("--location") && !a.contains("--request") && !a.contains("--data")), "{appels}");
    scene.banc.regie.fermer();
    let mut vus = 0;
    let mut dossiers = vec![scene.banc.dossier.path().to_owned()];
    while let Some(dossier) = dossiers.pop() {
        for entree in fs::read_dir(dossier).unwrap().map(|e| e.unwrap().path()) {
            if entree.is_dir() { dossiers.push(entree); continue }
            if entree.ends_with("entree") { continue }
            vus += 1;
            assert!(!String::from_utf8_lossy(&fs::read(&entree).unwrap()).contains("passe\\ secret"), "{entree:?}");
        }
    }
    assert!(vus > 5);
}

#[test]
fn par_instagram_la_connexion_de_fewchat_remplace_le_mot_de_passe() {
    let scene = Scene::neuve();
    let session = format!("32503680000.{}", "a1".repeat(32));
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    let vues = scene.par_instagram(&session).unwrap();
    assert_eq!((vues.liste.len(), vues.fewchat.connexion), (2, Some(ConnexionFewchat::Instagram { jusqu_au: Some("3000-01-01T00:00:00Z".into()) })));
    let envoyee = format!("cookie = \"dms_session={session}\"\n");
    assert_eq!(scene.lu("entree"), envoyee);
    assert!(!scene.lu("appels").contains(&session) && !scene.lu("ordi/fewchat.json").contains(&session));
    // Relue plus tard, elle se présente toujours comme une connexion, pas comme un mot de passe.
    scene.relire().unwrap();
    assert_eq!(scene.lu("entree"), envoyee);
    for code in ["302", "401"] {
        scene.poser("code", code);
        assert!(scene.relire().unwrap_err().message.contains("terminée"), "{code}");
    }
    fs::remove_file(scene.banc.chemin("code")).unwrap();
    assert_eq!(scene.connecter("mon-fewchat.exemple.test").unwrap().fewchat.connexion, Some(ConnexionFewchat::MotDePasse));
}

#[test]
fn une_connexion_mal_formee_ne_part_pas_et_une_fin_inconnue_ne_s_invente_pas() {
    let scene = Scene::neuve();
    for session in ["", "a;b", "a\"b", "a b", "a\nuser = x", "é"] {
        assert_eq!(scene.par_instagram(session).unwrap_err().code, CodeErreur::DemandeInvalide, "{session:?}");
    }
    assert_eq!(scene.lu("appels"), "");
    // Une version de Fewchat qui l'écrirait autrement : connecté, sans date.
    for session in ["autrement", "18446744073709551615.ab", "1.ab"] {
        assert_eq!(scene.par_instagram(session).unwrap().fewchat.connexion, Some(ConnexionFewchat::Instagram { jusqu_au: None }), "{session}");
    }
}

#[test]
fn une_copie_d_avant_instagram_reste_connectee_par_mot_de_passe() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    let mut copie: Value = serde_json::from_str(&scene.lu("ordi/fewchat.json")).unwrap();
    copie.as_object_mut().unwrap().remove("connexion").unwrap();
    scene.poser("ordi/fewchat.json", &copie.to_string());
    scene.relire().unwrap();
    assert!(scene.lu("entree").starts_with("user = "));
}

#[test]
fn rouverte_regie_relit_avec_le_mot_de_passe_garde() {
    let mut scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    scene.banc.regie.fermer();
    scene.banc.regie = Scene::ouvrir(scene.banc.dossier.path(), &scene.coffre);
    assert_eq!(liste(&scene.banc).len(), 2);
    scene.poser("admin_flows_9", &page(9, "Rallumée", "live", graphe(), &[7, 9]));
    scene.relire().unwrap();
    assert!(liste(&scene.banc).iter().any(|v| v.contenu.nom == "Rallumée" && v.contenu.etat == EtatAutomation::EnService));
}

#[test]
fn un_refus_ou_une_panne_garde_la_derniere_lecture() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    for (code, attendu) in [("401", CodeErreur::DemandeInvalide), ("503", CodeErreur::Occupe), ("302", CodeErreur::DemandeInvalide)] {
        scene.poser("code", code);
        assert_eq!(scene.relire().unwrap_err().code, attendu, "{code}");
    }
    scene.poser("muet", "");
    assert_eq!(scene.relire().unwrap_err().code, CodeErreur::Occupe);
    assert_eq!(liste(&scene.banc).len(), 2);
}

#[test]
fn refuse_des_la_premiere_fois_rien_n_est_garde() {
    let scene = Scene::neuve();
    scene.poser("code", "401");
    assert!(scene.connecter("mon-fewchat.exemple.test").unwrap_err().message.contains("mot de passe"));
    for adresse in ["http://mon-fewchat.exemple.test", "https://", "https://moi@exemple.com", "-o fichier", "a b.test", "hote:0", "https://hote:99999"] {
        assert_eq!(scene.connecter(adresse).unwrap_err().code, CodeErreur::DemandeInvalide, "{adresse}");
    }
    assert_eq!(scene.lu("appels").lines().count(), 1);
    assert!(scene.coffre.0.lock().unwrap().is_none() && !scene.banc.chemin("ordi/fewchat.json").exists());
    // Un trousseau qui refuse : pas connecté non plus.
    fs::remove_file(scene.banc.chemin("code")).unwrap();
    *scene.coffre.1.lock().unwrap() = true;
    assert!(scene.connecter("mon-fewchat.exemple.test").unwrap_err().message.contains("trousseau"));
    assert!(!scene.banc.chemin("ordi/fewchat.json").exists());
}

#[test]
fn deconnecte_il_ne_reste_ni_mot_de_passe_ni_copie() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    let Reponse::OublierFewchat(vues) = scene.banc.ok(json!({ "type": "oublier_fewchat" })) else { unreachable!() };
    assert!(vues.liste.is_empty() && vues.fewchat.adresse.is_none());
    assert!(scene.coffre.0.lock().unwrap().is_none() && !scene.banc.chemin("ordi/fewchat.json").exists());
    assert_eq!(scene.relire().unwrap_err().code, CodeErreur::Introuvable);
}

#[test]
fn notee_et_lue_la_meme_ne_se_montre_qu_une_fois() {
    let scene = Scene::neuve();
    let mut note = contenu("le guide");
    note["outil"] = json!("fewchat");
    note["compte"] = json!("@mon.compte");
    note["etat"] = json!("coupee");
    scene.banc.ok(json!({ "type": "noter_automation", "automation": null, "contenu": note }));
    let vues = scene.connecter("mon-fewchat.exemple.test").unwrap();
    assert_eq!(vues.liste.len(), 2);
    let guide = &vues.liste[0].contenu;
    assert_eq!((guide.nom.as_str(), guide.etat, guide.compte.as_str()), ("Le guide", EtatAutomation::EnService, "@mon.compte"));
}

#[test]
fn tout_dans_des_dossiers_se_trouve_quand_meme() {
    let scene = Scene::neuve();
    scene.poser("admin_automations", "<a href=\"/admin/automations\">x</a><a href=\"/admin/automations?folder=Mes%20guides&amp;sort=name\">x</a><div class=\"au-empty\">No automations yet.</div>");
    scene.poser("admin_automations_folder_Mes%20guides", "<a href=\"/admin/automations\">x</a><a href=\"/admin/flows/9\">x</a>");
    assert_eq!(scene.connecter("mon-fewchat.exemple.test").unwrap().liste.len(), 2);
    // Une page qui ne montre plus rien sans le dire a changé de forme : la dernière lecture reste.
    scene.poser("admin_automations", "<style>.au-empty{}</style><a href=\"/admin/automations\">x</a>");
    assert!(scene.relire().is_err());
    assert_eq!(liste(&scene.banc).len(), 2);
    // Aucune automation du tout : connecté, et vide.
    scene.poser("admin_automations", "<a href=\"/admin/automations\">x</a><div class=\"au-empty\">No automations yet.</div>");
    assert!(scene.connecter("mon-fewchat.exemple.test").unwrap().liste.is_empty());
}

#[test]
fn une_liste_incomplete_ne_remplace_pas_la_bonne() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    // Elle ne se nomme pas parmi les autres.
    scene.poser("admin_flows_7", &page(7, "Le guide", "live", graphe(), &[]));
    assert!(scene.relire().is_err());
    // La seule montrée est partie entre les deux pages.
    fs::remove_file(scene.banc.chemin("admin_flows_7")).unwrap();
    assert_eq!(scene.relire().unwrap_err().code, CodeErreur::Occupe);
    assert_eq!(liste(&scene.banc).len(), 2);
}

/// Le contenu de l'automation 7, une fois sa page retouchée.
fn retouchee(etat: &str, graphe: Value, retouches: &[(&str, String)]) -> ContenuAutomation {
    let scene = Scene::neuve();
    let html = retouches.iter().fold(page(7, "Le guide", etat, graphe, &[7]), |html, (avant, apres)| {
        assert!(html.contains(avant), "{avant}");
        html.replace(avant, apres)
    });
    scene.poser("admin_flows_7", &html);
    scene.connecter("mon-fewchat.exemple.test").unwrap().liste.remove(0).contenu
}

#[test]
fn en_lecture_seule_les_chiffres_de_fewchat_ne_sont_pas_montres() {
    let c = retouchee("live", graphe(), &[("\"published\":null", "\"published\":null,\"ro\":true".into())]);
    assert_eq!((c.envoyes, c.clics), (None, None));
}

#[test]
fn un_brouillon_jamais_publie_montre_ce_qui_est_ecrit() {
    let modele = json!({ "trigger": { "source": "comment", "keyword": "modele" }, "nodes": [], "edges": [] });
    let publiee = [("\"published\":null", format!("\"published\":{modele}"))];
    let c = retouchee("draft", graphe(), &publiee);
    assert_eq!((c.declencheurs[0].mots.join("|").as_str(), c.messages.len()), ("guide|le guide", 3));
    // En service, avec un brouillon à côté : ce que les gens reçoivent.
    assert_eq!(retouchee("live", graphe(), &publiee).declencheurs[0].mots, ["modele"]);
}

#[test]
fn l_etoile_n_est_pas_un_mot_et_le_lien_principal_est_le_vrai() {
    let graphe = json!({
        "trigger": { "source": "welcome", "keyword": "*" },
        "nodes": [{ "id": "a", "kind": "message", "data": { "bubbles": [{ "text": "Va sur {{SKOOL_LINK}}", "buttons": [{ "id": "b", "title": "Ouvrir", "url": "{{SKOOL_LINK}}" }] }] } }],
        "edges": [{ "from": "trigger", "port": "next", "to": "a" }]
    });
    let c = retouchee("live", graphe, &[("\"published\":null", "\"published\":null,\"link\":\"exemple.test/groupe\"".into())]);
    assert_eq!((c.declencheurs[0].genre, c.declencheurs[0].mots.len()), (GenreDeclencheur::Bienvenue, 0));
    assert_eq!((c.messages[0].texte.as_str(), c.messages[0].boutons[0].lien.as_str()), ("Va sur https://exemple.test/groupe", "https://exemple.test/groupe"));
}

#[test]
fn une_connexion_ratee_ne_melange_pas_adresse_et_mot_de_passe() {
    use std::os::unix::fs::PermissionsExt;
    let scene = Scene::neuve();
    let ordi = scene.banc.chemin("ordi");
    let droits = |mode| fs::set_permissions(&ordi, fs::Permissions::from_mode(mode)).unwrap();
    droits(0o555);
    assert!(scene.connecter("mon-fewchat.exemple.test").is_err());
    assert!(scene.coffre.0.lock().unwrap().is_none());
    droits(0o755);
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    // Le trousseau refuse la nouvelle clé et garde l'ancienne : l'ancienne connexion reste entière.
    let avant = scene.lu("ordi/fewchat.json");
    *scene.coffre.1.lock().unwrap() = true;
    assert!(scene.connecter("autre-fewchat.exemple.test").is_err() && scene.par_instagram(&format!("4102444800.{}", "a".repeat(64))).is_err());
    let copies = [avant, scene.lu("ordi/fewchat.json")].map(|copie| serde_json::from_str::<Value>(&copie).unwrap());
    assert_eq!(copies[0], copies[1]);
}

#[test]
fn avant_d_ouvrir_une_fenetre_regie_verifie_que_l_adresse_est_celle_d_un_fewchat() {
    let scene = Scene::neuve();
    let repond = || scene.banc.regie.fewchat_repond(" mon-fewchat.exemple.test/admin ");
    assert_eq!(repond().unwrap_err().code, CodeErreur::DemandeInvalide);
    scene.poser("login", "<h1>Un autre site</h1>");
    assert!(repond().unwrap_err().message.contains("ne répond pas comme un Fewchat"));
    scene.poser("login", "<a class=\"btn\" href=\"/auth/login\">Log in with Instagram</a>");
    assert_eq!(repond().unwrap(), "https://mon-fewchat.exemple.test");
    assert_eq!(scene.lu("entree"), "", "aucune clé ne part vers cette page");
    scene.poser("muet", "");
    assert_eq!(repond().unwrap_err().code, CodeErreur::Occupe);
}

#[test]
fn deconnecter_arrete_la_lecture_en_route() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    let avant = scene.lu("appels").lines().count();
    scene.poser("lent", "");
    let depart = std::time::Instant::now();
    std::thread::scope(|fils| {
        let lecture = fils.spawn(|| scene.relire());
        while scene.lu("appels").lines().count() == avant { std::thread::sleep(std::time::Duration::from_millis(10)) }
        scene.banc.ok(json!({ "type": "oublier_fewchat" }));
        assert_eq!(lecture.join().unwrap().unwrap_err().code, CodeErreur::Arrete);
    });
    assert!(depart.elapsed().as_secs() < 10);
}

#[test]
fn notee_puis_renommee_dans_fewchat_elle_ne_passe_plus_pour_en_service() {
    let scene = Scene::neuve();
    let mut note = contenu("Son ancien nom");
    note["outil"] = json!("Fewchat");
    note["etat"] = json!("en_service");
    scene.banc.ok(json!({ "type": "noter_automation", "automation": null, "contenu": note }));
    scene.banc.ok(json!({ "type": "noter_automation", "automation": null, "contenu": contenu("Ailleurs") }));
    let perdues = |vues: &[regie_formats::AutomationVue]| vues.iter().map(|v| (v.contenu.nom.clone(), matches!(v.origine, OrigineAutomation::Notee { disparue: true, .. }))).collect::<Vec<_>>();
    assert!(perdues(&liste(&scene.banc)).iter().all(|(_, disparue)| !disparue));
    let vues = scene.connecter("mon-fewchat.exemple.test").unwrap();
    let perdues = perdues(&vues.liste);
    assert_eq!(perdues.last(), Some(&("Son ancien nom".to_owned(), true)));
    assert_eq!(perdues.iter().filter(|(_, disparue)| *disparue).count(), 1);
}

#[test]
fn une_page_forgee_ne_deborde_pas() {
    let scene = Scene::neuve();
    let bulles: Vec<Value> = (0..30).map(|_| json!({ "text": "é".repeat(2_500), "buttons": vec![json!({ "title": "b".repeat(900), "url": "x".repeat(3_000) }); 20] })).collect();
    let graphe = json!({ "trigger": { "source": "?", "keyword": "a,".repeat(900), "public_reply": "r\n".repeat(900) }, "more": "non", "nodes": [{ "id": "a", "kind": "message", "data": { "bubbles": bulles, "quick_replies": 3 } }],
        "edges": [{ "from": "trigger", "to": "a" }, { "from": "a", "port": "next", "to": "a" }] });
    scene.poser("admin_flows_7", &page(7, "\u{0}\n", "autre", graphe, &[7]));
    let vues = scene.connecter("mon-fewchat.exemple.test").unwrap();
    let c = &vues.liste[0].contenu;
    assert_eq!((c.nom.as_str(), c.messages.len(), c.messages[0].texte.chars().count(), c.messages[0].boutons.len(), c.reponses.len()), ("Sans nom", 20, 2_000, 13, 1));
    // Plus de 4 Mo : refusée, sans tout garder en mémoire.
    scene.poser("admin_flows_7", &"x".repeat(5 * 1024 * 1024));
    assert!(scene.relire().is_err());
}

#[test]
fn une_copie_illisible_part_de_cote_et_sans_trousseau_rien_n_est_propose() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    fs::write(scene.banc.chemin("ordi/fewchat.json"), "{").unwrap();
    assert!(liste(&scene.banc).is_empty());
    assert!(scene.banc.chemin("ordi/fewchat.illisible.json").exists());
    let nu = Banc::pret();
    let Reponse::Automations(vues) = nu.ok(json!({ "type": "automations" })) else { unreachable!() };
    assert!(!vues.fewchat.possible);
    assert_eq!(nu.agir(json!({ "type": "connecter_fewchat", "adresse": "a.test", "cle": { "type": "mot_de_passe", "secret": "x" } })).unwrap_err().code, CodeErreur::ProgrammeAbsent);
}

/// Le vrai curl, contre un Fewchat joué ici : son https devient http, vers cet ordinateur seulement.
#[test]
fn le_vrai_curl_se_presente_comme_fewchat_l_attend() {
    use std::io::{BufRead, BufReader, Write};
    let porte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = porte.local_addr().unwrap().port();
    let recues = Arc::new(Mutex::new(Vec::new()));
    let notes = recues.clone();
    std::thread::spawn(move || {
        for flux in porte.incoming().flatten() {
            let lignes: Vec<String> = BufReader::new(&flux).lines().map_while(Result::ok).take_while(|l| !l.is_empty()).collect();
            let demande = lignes[0].clone();
            let entre = lignes.iter().any(|l| l == "Authorization: Basic Y2xpOm1vdCAiZGUiIHBhc3NlXCBzZWNyZXQ=");
            let (code, corps) = match demande.split(' ').nth(1).unwrap() {
                _ if !entre => ("401 Unauthorized", String::new()),
                "/admin/automations" => ("200 OK", "<a href=\"/admin/automations\">x</a><a href=\"/admin/flows/7\">x</a>".into()),
                "/admin/flows/7" => ("200 OK", page(7, "Été « à toi »", "live", graphe(), &[7, 8])),
                // Un renvoi ailleurs : le mot de passe n'y va pas.
                _ => ("302 Found\r\nLocation: http://127.0.0.1:1/vol", String::new()),
            };
            notes.lock().unwrap().push(demande);
            (&flux).write_all(format!("HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}", corps.len()).as_bytes()).unwrap();
        }
    });
    let banc = Banc::pret();
    banc.regie.fermer();
    let curl = script(&banc.dossier.path().join("curl"), r#"n=$#
while [ $n -gt 0 ]; do a=$1; shift; n=$((n-1)); case $a in =https) a==http;; https://*) a=http://${a#https://};; esac; set -- "$@" "$a"; done
exec /usr/bin/curl "$@""#);
    let regie = ouvrir_avec(banc.dossier.path(), "ordi", Programmes { curl: Some(curl), ..Default::default() }).avec_coffre(Box::new(FauxCoffre::default()));
    let connecter = |secret: &str| regie.agir(action(json!({ "type": "connecter_fewchat", "adresse": format!("127.0.0.1:{port}"), "cle": { "type": "mot_de_passe", "secret": secret } })));
    assert!(connecter("faux").unwrap_err().message.contains("mot de passe"));
    // La huitième renvoie ailleurs : rien n'est cru à moitié.
    assert_eq!(connecter(SECRET).unwrap_err().code, CodeErreur::DemandeInvalide);
    assert_eq!(*recues.lock().unwrap(), ["GET /admin/automations HTTP/1.1", "GET /admin/automations HTTP/1.1", "GET /admin/flows/7 HTTP/1.1", "GET /admin/flows/8 HTTP/1.1"]);
}

/// Un trousseau qui note si un travail était déjà inscrit quand on lui a demandé la clé.
#[derive(Clone, Default)]
struct Guette(FauxCoffre, Arc<Mutex<Option<std::sync::mpsc::Receiver<regie_formats::Evenement>>>>, Arc<Mutex<Vec<bool>>>);

impl Coffre for Guette {
    fn garder(&self, quoi: Secret, secret: &str) -> Result<(), PanneCoffre> {
        self.0.garder(quoi, secret)
    }
    fn lire(&self, quoi: Secret) -> Result<Option<String>, PanneCoffre> {
        if let Some(recu) = &*self.1.lock().unwrap() {
            self.2.lock().unwrap().push(recu.try_iter().any(|e| matches!(e, regie_formats::Evenement::Travail { .. })));
        }
        self.0.lire(quoi)
    }
    fn oublier(&self, quoi: Secret) -> Result<(), PanneCoffre> {
        self.0.oublier(quoi)
    }
}

#[test]
fn la_cle_et_l_adresse_se_lisent_dans_le_meme_travail() {
    let Scene { banc: Banc { dossier, regie }, coffre } = Scene::neuve();
    regie.fermer();
    drop(regie);
    let guette = Guette(coffre.clone(), Arc::default(), Arc::default());
    let regie = Scene::ouvrir(dossier.path(), &coffre).avec_coffre(Box::new(guette.clone()));
    let scene = Scene { banc: Banc { dossier, regie }, coffre };
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    *guette.1.lock().unwrap() = Some(scene.banc.ecouter());
    scene.relire().unwrap();
    assert_eq!(*guette.2.lock().unwrap(), [true]);
}

/// Une autre fenêtre se connecte à une autre installation au même moment : rien ne part à l'ancienne avec la nouvelle clé.
#[test]
fn l_adresse_changee_pendant_que_la_lecture_commence_est_celle_qui_sert() {
    let scene = Scene::neuve();
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    let copie = scene.banc.chemin("ordi/fewchat.json");
    scene.banc.regie.ecouter(Box::new(move |evenement| {
        if matches!(evenement, regie_formats::Evenement::Travail { .. }) {
            let texte = fs::read_to_string(&copie).unwrap();
            fs::write(&copie, texte.replace("mon-fewchat.exemple", "un-autre.exemple")).unwrap();
        }
    }));
    let deja = scene.lu("appels").len();
    scene.relire().unwrap();
    let appels = scene.lu("appels").split_off(deja);
    assert!(appels.contains("un-autre.exemple") && !appels.contains("mon-fewchat.exemple"), "{appels}");
}

#[test]
fn des_listes_qui_nomment_sans_cesse_d_autres_automations_ne_font_pas_demander_sans_fin() {
    let scene = Scene::neuve();
    let des = |de: u64| (de..de + 600).chain([7, 1001]).collect::<Vec<_>>();
    scene.poser("admin_flows_7", &page(7, "Le guide", "live", graphe(), &des(1001)));
    scene.poser("admin_flows_1001", &page(1001, "Une autre", "live", graphe(), &des(2001)));
    scene.connecter("mon-fewchat.exemple.test").unwrap();
    assert_eq!(scene.lu("appels").matches("/admin/flows/").count(), 500);
}

#[test]
fn trop_de_texte_arrete_la_lecture_en_route() {
    let scene = Scene::neuve();
    let bouton = json!({ "id": "b", "title": "Ouvrir", "url": format!("https://exemple.test/{}", "a".repeat(1_900)) });
    let bulle = json!({ "text": "x", "buttons": vec![bouton; 13] });
    let mut long = graphe();
    long["nodes"][1]["data"]["bubbles"] = json!(vec![bulle; 20]);
    let toutes: Vec<u64> = (1..=200).collect();
    scene.poser("admin_automations", "<a href=\"/admin/automations\">x</a><a class=\"nm\" href=\"/admin/flows/1\">x</a>");
    scene.poser("admin_flows_1", &page(1, "Le guide", "live", long, &toutes));
    for numero in 2..=200 {
        let lien = scene.banc.dossier.path().join(format!("admin_flows_{numero}"));
        if lien.exists() {
            fs::remove_file(&lien).unwrap();
        }
        std::os::unix::fs::symlink("admin_flows_1", lien).unwrap();
    }
    let panne = scene.connecter("mon-fewchat.exemple.test").unwrap_err();
    assert_eq!(panne.message, "Tes automations contiennent trop de texte en tout pour Régie.");
    let demandes = scene.lu("appels").matches("/admin/flows/").count();
    assert!(demandes < 180, "{demandes}");
}
