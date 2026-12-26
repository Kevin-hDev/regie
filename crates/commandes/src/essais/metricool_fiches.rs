//! Ce qu'une lecture de Metricool change dans les fiches, et ce qu'elle demande plutôt que de deviner.
use super::historique::{basculer, nu};
use super::metricool::Scene;
use super::*;
use crate::horloge::{date, millis};
use regie_formats::{Auteur, CodeErreur, MetricoolLu, Reseau, Sortie};

const LEGENDE: &str = "Trois astuces pour ranger ton bureau 🧹\n\n#rangement #bureau";
const HEURE: u64 = 60 * 60 * 1000;
const JOUR: u64 = 24 * HEURE;

fn dans(ms: u64) -> String {
    date(millis() + ms)
}

fn il_y_a(ms: u64) -> String {
    date(millis() - ms)
}

/// Un billet comme Metricool les rend : l'heure sans dire qu'elle est en temps universel.
fn billet(numero: u64, le: &str, texte: &str, reseaux: &[(&str, &str, &str)]) -> Value {
    let reseaux: Vec<Value> = reseaux.iter().map(|(reseau, etat, lien)| json!({ "network": reseau, "status": etat, "publicUrl": lien })).collect();
    json!({ "id": numero, "publicationDate": { "dateTime": le.trim_end_matches('Z'), "timezone": "UTC" }, "text": texte, "providers": reseaux, "draft": false, "creatorUserMail": "quelqu-un" })
}

fn ligne(le: &str, lien: &str, texte: &str, vues: &str) -> Value {
    json!([le.replace(['-', ':', 'T', 'Z'], ""), lien, texte, vues, null])
}

/// Un tableau de chiffres : la date, le lien, le texte, les vues, puis une mesure que Metricool n'a pas.
fn tableau(prefixe: &str, colonnes: [&str; 5], lignes: &[Value]) -> Value {
    json!({ "headers": [{ "columns": colonnes.map(|c| format!("{prefixe}{c}")), "rowCount": lignes.len() }], "rows": lignes })
}

fn instagram(scene: &Scene, lignes: &[Value]) {
    scene.rendre("instagram", tableau("IGRE", ["02", "06", "03", "23", "10"], lignes));
}

struct Table {
    scene: Scene,
    videos: Vec<Id>,
}

impl Table {
    /// Metricool connecté, et des vidéos dont la première a sa légende.
    fn neuve(videos: usize) -> Self {
        let scene = Scene::neuve();
        scene.connecter().unwrap();
        let videos = scene.banc.poser_fiches(videos);
        for reseau in ["tiktok", "instagram"] {
            scene.banc.ok(json!({ "type": "ecrire_legende", "video": videos[0], "reseau": reseau, "texte": LEGENDE }));
        }
        Self { scene, videos }
    }

    fn lire(&self, billets: &[Value]) -> MetricoolLu {
        self.scene.rendre("publications", json!({ "data": billets }));
        self.scene.lire().unwrap()
    }

    fn sortie(&self, video: usize, reseau: Reseau) -> Option<Sortie> {
        self.scene.banc.fiche(&self.videos[video]).sorties.remove(&reseau)
    }

    fn prevue(&self, video: usize, reseau: Reseau) -> Option<String> {
        self.sortie(video, reseau)?.prevue_le
    }

    fn relier(&self, choix: Value) -> Result<MetricoolLu, Erreur> {
        match self.scene.banc.agir(json!({ "type": "relier_publications", "choix": choix }))? {
            Reponse::RelierPublications(lu) => Ok(lu),
            _ => unreachable!(),
        }
    }
}

const DEUX: [(&str, &str, &str); 2] = [("tiktok", "PENDING", ""), ("instagram", "PENDING", "")];

#[test]
fn ce_qui_est_programme_arrive_dans_le_calendrier() {
    let table = Table::neuve(2);
    let le = dans(30 * HEURE);
    // Metricool range les retours à la ligne et les emojis à sa façon.
    let lu = table.lire(&[billet(1, &le, "Trois astuces pour ranger ton bureau\n#rangement   #bureau", &DEUX)]);
    assert_eq!((lu.videos, lu.metricool.a_relier.len()), (1, 0));
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.prevue(0, Reseau::Instagram)), (Some(le.clone()), Some(le.clone())));
    // Rien n'a bougé : rien ne s'écrit, et l'historique ne se remplit pas.
    assert_eq!(table.lire(&[billet(1, &le, LEGENDE, &DEUX)]).action, None);
    // Avancée chez Metricool, puis retirée d'un réseau, puis de tout.
    let avant = dans(20 * HEURE);
    table.lire(&[billet(1, &avant, LEGENDE, &DEUX)]);
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(avant.clone()));
    table.lire(&[billet(1, &avant, LEGENDE, &DEUX[..1])]);
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.sortie(0, Reseau::Instagram)), (Some(avant), None));
    table.lire(&[]);
    assert_eq!(table.sortie(0, Reseau::Tiktok), None);
}

#[test]
fn la_date_corrigee_dans_regie_reste_tant_que_metricool_ne_bouge_pas() {
    let table = Table::neuve(1);
    let (le, autre) = (dans(30 * HEURE), dans(50 * HEURE));
    table.lire(&[billet(1, &le, LEGENDE, &DEUX)]);
    table.scene.banc.ok(json!({ "type": "planifier", "video": table.videos[0], "reseaux": ["tiktok"], "le": autre }));
    assert_eq!(table.lire(&[billet(1, &le, LEGENDE, &DEUX)]).action, None);
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(autre.clone()));
    table.lire(&[]);
    assert_eq!((table.prevue(0, Reseau::Tiktok), table.sortie(0, Reseau::Instagram)), (Some(autre), None));
}

#[test]
fn ce_qui_est_en_ligne_prend_son_lien_ses_chiffres_et_sa_place() {
    let table = Table::neuve(1);
    let le = il_y_a(3 * JOUR);
    table.lire(&[billet(1, &dans(HEURE), LEGENDE, &DEUX)]);
    instagram(&table.scene, &[ligne(&le, "https://www.instagram.com/reel/AbC_1/", LEGENDE, "1432")]);
    let reseaux = [("tiktok", "PUBLISHED", "https://www.tiktok.com/@compte/video/77?utm_source=x"), ("instagram", "PUBLISHED", "https://www.instagram.com/reel/AbC_1/")];
    let lu = table.lire(&[billet(1, &le, LEGENDE, &reseaux)]);
    assert_eq!(lu.metricool.a_relier, []);
    let (tiktok, insta) = (table.sortie(0, Reseau::Tiktok).unwrap(), table.sortie(0, Reseau::Instagram).unwrap());
    assert_eq!((tiktok.lien.as_str(), tiktok.sortie_le.as_deref(), tiktok.releves.len()), ("https://www.tiktok.com/@compte/video/77", Some(le.as_str()), 0));
    let [releve] = &insta.releves[..] else { unreachable!("{insta:?}") };
    // La mesure que Metricool n'a pas reste « pas notée », jamais zéro.
    assert_eq!((releve.par, releve.chiffres.vues, releve.chiffres.jaime), (Auteur::Metricool, Some(1432), None));
    assert_eq!(table.scene.banc.fiche(&table.videos[0]).etape, Etape::Publiee);
    // Une seconde lecture le même jour corrige la première.
    instagram(&table.scene, &[ligne(&le, "https://www.instagram.com/reel/AbC_1/?x=1", LEGENDE, "1500")]);
    table.lire(&[billet(1, &le, LEGENDE, &reseaux)]);
    let releves = table.sortie(0, Reseau::Instagram).unwrap().releves;
    assert_eq!(releves.iter().map(|r| r.chiffres.vues).collect::<Vec<_>>(), [Some(1500)]);
}

#[test]
fn une_sortie_faite_sans_metricool_se_reconnait_a_son_titre_ou_a_son_lien() {
    let table = Table::neuve(2);
    let le = il_y_a(2 * JOUR);
    table.scene.rendre("marques", json!({ "data": [{ "id": "41", "networksData": { "instagramData": {}, "youtubeData": {} } }] }));
    table.scene.banc.ok(json!({ "type": "constater", "video": table.videos[1], "le": le, "liens": { "instagram": "https://instagram.com/p/ZZ9" } }));
    instagram(&table.scene, &[ligne(&le, "https://www.instagram.com/reel/ZZ9/", "Un tout autre texte", "12")]);
    table.scene.rendre("youtube", tableau("YTVV", ["02", "05", "17", "06", "09"], &[ligne(&le, "https://www.youtube.com/watch?v=abcdef", "Vidéo 0", "8"), ligne(&le, "https://www.youtube.com/shorts/inconnue", "Mes vacances", "3")]));
    let lu = table.lire(&[]);
    assert_eq!(table.sortie(1, Reseau::Instagram).unwrap().releves[0].chiffres.vues, Some(12));
    assert_eq!(table.sortie(0, Reseau::Youtube).unwrap().lien, "https://www.youtube.com/watch?v=abcdef");
    let [inconnue] = &lu.metricool.a_relier[..] else { unreachable!("{:?}", lu.metricool.a_relier) };
    assert_eq!((inconnue.texte.as_str(), &inconnue.video), ("Mes vacances", &None));
    // Mise de côté, elle ne revient pas à la lecture suivante ; « Revoir » la ramène.
    table.relier(json!({ (inconnue.publication.clone()): null })).unwrap();
    let vu = table.lire(&[]).metricool;
    assert_eq!((vu.a_relier.len(), vu.ecartees), (0, 1));
    table.scene.banc.ok(json!({ "type": "revoir_publications" }));
    assert_eq!((table.scene.voir().a_relier.len(), table.scene.voir().ecartees), (1, 0));
}

#[test]
fn dans_le_doute_regie_demande() {
    let table = Table::neuve(2);
    let (un, deux) = (il_y_a(9 * JOUR), dans(30 * HEURE));
    let billets = [billet(1, &un, LEGENDE, &[("tiktok", "PUBLISHED", "https://www.tiktok.com/@compte/video/1")]), billet(2, &deux, LEGENDE, &[("tiktok", "PENDING", "")])];
    let lu = table.lire(&billets);
    // Le même texte deux fois sur le même réseau : elle propose, et n'écrit rien.
    assert_eq!((lu.action, lu.videos), (None, 0));
    let propose: Vec<_> = lu.metricool.a_relier.iter().map(|p| (p.publication.as_str(), p.video.as_ref())).collect();
    assert_eq!(propose, [("2", Some(&table.videos[0])), ("1", Some(&table.videos[0]))]);
    let lu = table.relier(json!({ "1": table.videos[0], "2": table.videos[1] })).unwrap();
    assert_eq!((lu.videos, lu.metricool.a_relier.len()), (2, 0));
    assert_eq!(table.prevue(1, Reseau::Tiktok), Some(deux));
    // Une vidéo n'a qu'une place par réseau.
    let encore = billet(3, &un, "Autre chose", &[("tiktok", "PUBLISHED", "https://www.tiktok.com/@compte/video/3")]);
    table.lire(&[billets[0].clone(), billets[1].clone(), encore]);
    let refus = table.relier(json!({ "3": table.videos[0] })).unwrap_err();
    assert!(refus.code == CodeErreur::DemandeInvalide && refus.message.contains("un autre lien"), "{}", refus.message);
    assert_eq!(table.relier(json!({ "99": null })).unwrap_err().code, CodeErreur::Introuvable);
    assert_eq!(table.relier(json!({})).unwrap_err().code, CodeErreur::DemandeInvalide);
}

#[test]
fn reliee_par_erreur_elle_change_de_video() {
    let table = Table::neuve(2);
    let le = il_y_a(2 * JOUR);
    instagram(&table.scene, &[ligne(&le, "https://www.instagram.com/reel/AbC/", LEGENDE, "10")]);
    table.lire(&[billet(1, &le, LEGENDE, &[("instagram", "PUBLISHED", "https://www.instagram.com/reel/AbC/")])]);
    table.relier(json!({ "1": table.videos[1] })).unwrap();
    assert_eq!(table.sortie(0, Reseau::Instagram), None);
    assert_eq!(table.sortie(1, Reseau::Instagram).unwrap().releves.len(), 1);
}

#[test]
fn annuler_une_lecture_ne_la_laisse_pas_recommencer_toute_seule() {
    let table = Table::neuve(1);
    let avant = nu(&table.scene.banc, &table.videos[0]);
    let billets = [billet(1, &dans(30 * HEURE), LEGENDE, &DEUX)];
    assert!(table.lire(&billets).action.is_some());
    basculer(&table.scene.banc, "annuler");
    assert_eq!(nu(&table.scene.banc, &table.videos[0]), avant);
    let vu = table.lire(&billets).metricool;
    assert_eq!((nu(&table.scene.banc, &table.videos[0]), vu.a_relier.len()), (avant, 1));
    assert_eq!(vu.a_relier[0].video.as_ref(), Some(&table.videos[0]));
}

#[test]
fn ce_qui_n_est_pas_parti_se_dit_et_ne_s_ecrit_pas() {
    let table = Table::neuve(1);
    let lu = table.lire(&[billet(1, &il_y_a(HEURE), LEGENDE, &[("tiktok", "ERROR", "")]), billet(2, &il_y_a(60 * JOUR), "Vieille", &[("tiktok", "ERROR", "")])]);
    assert_eq!((lu.action, lu.metricool.a_relier.len(), lu.metricool.pas_parties.len()), (None, 0, 1));
    assert!(lu.metricool.pas_parties[0].texte.starts_with("Trois astuces"));
}

#[test]
fn une_reponse_incomplete_ne_change_rien() {
    let table = Table::neuve(1);
    let le = dans(30 * HEURE);
    table.lire(&[billet(1, &le, LEGENDE, &DEUX)]);
    // Sans ses tableaux, tout passerait pour retiré.
    table.scene.rendre("tiktok", json!({ "erreur": "trop de demandes" }));
    table.scene.rendre("publications", json!({ "data": [] }));
    assert!(table.scene.lire().unwrap_err().message.contains("Rien n'a changé"));
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(le.clone()));
    // Reconnecté à un autre compte, vide : rien ne disparaît du calendrier.
    table.scene.rendre("tiktok", json!({ "headers": [], "rows": [] }));
    table.scene.connecter().unwrap();
    assert_eq!(table.lire(&[]).action, None);
    assert_eq!(table.prevue(0, Reseau::Tiktok), Some(le));
}
