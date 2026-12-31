//! Les notifications : ce qui se dit, ce qui se tait, et jamais deux fois. L'heure n'avance que pendant le regard : les identifiants datés
//! sont communs à tous les essais.
use super::*;
use crate::horloge::{date, maintenant, millis, AVANCE_MS};
use crate::{Nouvelle, Nouvelles};
use regie_formats::{EtatTravail, Evenement, GenreTravail, Travail};
use std::time::{Duration, Instant};

const MINUTE: u64 = 60_000;

struct Scene {
    banc: Banc,
    nouvelles: Nouvelles,
}

impl Scene {
    /// Un atelier ouvert et un premier regard : ce qui précède ne se dira pas.
    fn neuve() -> Self {
        let scene = Self { banc: Banc::pret(), nouvelles: Nouvelles::default() };
        assert_eq!(scene.dans(0), []);
        scene
    }

    fn regard(&self, avance_ms: u64, muette: bool) -> Vec<Nouvelle> {
        AVANCE_MS.set(avance_ms);
        let dites = self.nouvelles.prendre(&self.banc.regie, muette);
        AVANCE_MS.set(0);
        dites
    }

    fn dans(&self, avance_ms: u64) -> Vec<(String, String)> {
        self.regard(avance_ms, false).into_iter().map(|n| (n.titre, n.texte)).collect()
    }

    fn poser(&self, texte: &str, video: Option<&Id>) -> Id {
        self.banc.ok(json!({ "type": "poser_question", "texte": texte, "video": video, "choix": [] }));
        let etat = self.banc.regie.etat().unwrap();
        let posee = etat.atelier.as_ref().unwrap().questions.par_id.values().find(|q| q.texte == texte).unwrap().id.clone();
        posee
    }

    fn planifier(&self, video: &Id, reseaux: &[&str], dans_ms: u64) {
        self.banc.ok(json!({ "type": "planifier", "video": video, "reseaux": reseaux, "le": date(millis() + dans_ms) }));
    }

    fn preferer(&self, nom: &str, oui: bool) {
        self.banc.ok(json!({ "type": "changer_preference", "preference": { "nom": nom, "valeur": oui } }));
    }

    fn relancer(&mut self) {
        self.banc.relancer();
        self.nouvelles = Nouvelles::default();
    }

    /// Un travail qui dure `s` secondes, puis finit ainsi.
    fn travailler(&self, genre: GenreTravail, video: Option<&Id>, s: u64, fin: EtatTravail) {
        let (id, debut) = (nouvel_id(), Instant::now());
        let etats = [(0, EtatTravail::EnAttente), (0, EtatTravail::EnCours { part: 0.0 }), (s / 2, EtatTravail::EnCours { part: 0.5 }), (s, fin)];
        for (a, etat) in etats {
            let travail = Travail { id: id.clone(), genre, video: video.cloned(), etat, copie: None };
            self.nouvelles.entendre_a(&Evenement::Travail { travail }, debut + Duration::from_secs(a));
        }
    }
}

fn fini() -> EtatTravail {
    EtatTravail::Fini { adresse: None }
}

fn paire(titre: &str, texte: &str) -> (String, String) {
    (titre.into(), texte.into())
}

#[test]
fn une_question_se_dit_une_seule_fois_meme_apres_un_redemarrage() {
    let mut scene = Scene::neuve();
    let video = scene.banc.poser_fiches(1).remove(0);
    scene.poser("Quelle musique ?", Some(&video));
    assert_eq!(scene.dans(MINUTE), [paire("Une question pour toi", "« Vidéo 0 » : Quelle musique ?")]);
    assert_eq!(scene.dans(2 * MINUTE), []);
    scene.relancer();
    assert_eq!(scene.dans(3 * MINUTE), []);
}

#[test]
fn une_question_deja_repondue_ne_se_dit_pas() {
    let scene = Scene::neuve();
    let id = scene.poser("Laquelle ?", None);
    scene.banc.ok(json!({ "type": "repondre_question", "question": id, "reponse": "La première" }));
    assert_eq!(scene.dans(MINUTE), []);
}

/// Posée dans la seconde même du regard, elle attend le suivant : elle ne se perd pas entre les deux.
#[test]
fn une_question_posee_pendant_un_regard_se_dit_au_suivant() {
    // Une machine lente change de seconde entre les deux : on recommence jusqu'à tomber dans la même.
    let tombe_juste = (0..50).any(|_| {
        let (scene, seconde) = (Scene::neuve(), maintenant());
        scene.poser("Maintenant ?", None);
        let dites = scene.dans(0);
        let juste = maintenant() == seconde;
        if juste {
            assert_eq!(dites, []);
            assert_eq!(scene.dans(MINUTE), [paire("Une question pour toi", "Maintenant ?")]);
        }
        juste
    });
    assert!(tombe_juste);
}

#[test]
fn eteinte_ou_devant_la_fenetre_une_nouvelle_ne_se_dit_ni_alors_ni_plus_tard() {
    let scene = Scene::neuve();
    let video = scene.banc.poser_fiches(1).remove(0);
    let tout = || {
        scene.poser(&format!("Question {}", nouvel_id().as_str()), None);
        scene.planifier(&video, &["tiktok"], MINUTE / 2);
        scene.banc.regie.etat().unwrap().reglages.versions.lue = Some("0.2.0".into());
        scene.travailler(GenreTravail::Ecoute, Some(&video), 40, fini());
    };
    let toutes = ["notifier_questions", "notifier_travaux", "notifier_sorties", "notifier_version"];
    toutes.iter().for_each(|nom| scene.preferer(nom, false));
    tout();
    assert_eq!(scene.dans(MINUTE), []);
    toutes.iter().for_each(|nom| scene.preferer(nom, true));
    assert_eq!(scene.dans(MINUTE), []);

    let scene = Scene::neuve();
    let video = scene.banc.poser_fiches(1).remove(0);
    scene.poser("Vue ?", None);
    scene.planifier(&video, &["tiktok"], MINUTE / 2);
    scene.travailler(GenreTravail::Ecoute, Some(&video), 40, fini());
    assert_eq!(scene.regard(MINUTE, true), []);
    assert_eq!(scene.dans(2 * MINUTE), []);
}

#[test]
fn un_travail_se_dit_a_partir_de_trente_secondes() {
    let scene = Scene::neuve();
    let video = scene.banc.poser_fiches(1).remove(0);
    scene.travailler(GenreTravail::Ecoute, Some(&video), 29, fini());
    assert_eq!(scene.dans(0), []);
    scene.travailler(GenreTravail::Ecoute, Some(&video), 30, fini());
    scene.travailler(GenreTravail::Transformation, None, 30, EtatTravail::Echec { message: "/un/chemin interne".into() });
    let attendues = [paire("Écoute des paroles", "« Vidéo 0 » : c'est fini."), paire("Fabrication du fichier", "Ça n'a pas abouti. Ouvre Régie pour recommencer.")];
    assert_eq!(scene.dans(0), attendues);
    assert_eq!(scene.dans(0), []);
}

#[test]
fn un_travail_arrete_ou_que_regie_lance_seule_ne_se_dit_pas() {
    let scene = Scene::neuve();
    scene.travailler(GenreTravail::Ecoute, None, 90, EtatTravail::Arrete);
    for genre in [GenreTravail::Mesurer, GenreTravail::Metricool, GenreTravail::ConnexionMetricool, GenreTravail::Envoi] {
        scene.travailler(genre, None, 90, fini());
    }
    assert_eq!(scene.dans(0), []);
}

/// Mille travaux entendus sans un regard : la mémoire reste bornée, et le résumé tient en une fois.
#[test]
fn au_dela_de_trois_une_seule_les_resume() {
    let scene = Scene::neuve();
    (0..3).for_each(|_| scene.travailler(GenreTravail::Transformation, None, 40, fini()));
    assert_eq!(scene.dans(0).len(), 3);
    (0..3).for_each(|_| scene.travailler(GenreTravail::Transformation, None, 40, fini()));
    scene.poser("Alors ?", None);
    assert_eq!(scene.dans(MINUTE), [paire("4 nouvelles dans Régie", "Une question pour toi · Fabrication du fichier")]);
    (0..1000).for_each(|_| scene.travailler(GenreTravail::Transformation, None, 40, fini()));
    assert_eq!(scene.dans(MINUTE), [paire("100 nouvelles dans Régie", "Fabrication du fichier")]);
}

#[test]
fn une_heure_de_sortie_passee_pendant_que_regie_etait_fermee_se_dit_a_son_retour() {
    let mut scene = Scene::neuve();
    let videos = scene.banc.poser_fiches(3);
    scene.planifier(&videos[0], &["tiktok", "instagram", "autre"], 10 * MINUTE);
    scene.planifier(&videos[1], &["youtube"], 90 * MINUTE);
    scene.planifier(&videos[2], &["tiktok"], 10 * MINUTE);
    scene.banc.regie.etat().unwrap().atelier.as_mut().unwrap().fiches.par_id.get_mut(&videos[2]).unwrap().etape = Etape::Abandonnee;
    scene.relancer();
    scene.banc.regie.etat().unwrap().atelier.as_mut().unwrap().fiches.par_id.get_mut(&videos[2]).unwrap().etape = Etape::Abandonnee;
    assert_eq!(scene.dans(60 * MINUTE), [paire("L'heure de sortie est arrivée", "« Vidéo 0 » : TikTok, Instagram")]);
    scene.relancer();
    assert_eq!(scene.dans(61 * MINUTE), []);
    assert_eq!(scene.dans(91 * MINUTE), [paire("L'heure de sortie est arrivée", "« Vidéo 1 » : YouTube")]);
}

#[test]
fn une_video_deja_en_ligne_ne_se_rappelle_pas() {
    let scene = Scene::neuve();
    let video = scene.banc.poser_fiches(1).remove(0);
    scene.planifier(&video, &["tiktok", "instagram"], MINUTE);
    scene.banc.ok(json!({ "type": "constater", "video": video, "le": date(millis()), "liens": { "tiktok": "" } }));
    assert_eq!(scene.dans(2 * MINUTE), [paire("L'heure de sortie est arrivée", "« Vidéo 0 » : Instagram")]);
}

#[test]
fn une_version_se_dit_une_fois_par_numero() {
    let mut scene = Scene::neuve();
    let sortie = |scene: &Scene, numero: &str| scene.banc.regie.etat().unwrap().reglages.versions.lue = Some(numero.into());
    sortie(&scene, "0.2.0");
    assert_eq!(scene.dans(0), [paire("Nouvelle version de Régie", "La version 0.2.0 est sortie. Ouvre Régie pour la prendre.")]);
    assert_eq!(scene.dans(0), []);
    scene.relancer();
    assert_eq!(scene.dans(0), []);
    sortie(&scene, "0.3.0");
    assert_eq!(scene.dans(0).len(), 1);
}

/// Dites sans être notées, elles reviendraient à chaque lancement.
#[test]
fn quand_le_disque_refuse_une_question_attend_au_lieu_de_se_repeter() {
    let scene = Scene::neuve();
    scene.poser("Et là ?", None);
    let version = |numero| std::mem::replace(&mut scene.banc.regie.etat().unwrap().reglages.version, numero);
    let bonne = version(u32::MAX);
    scene.travailler(GenreTravail::Ecoute, None, 40, fini());
    assert_eq!(scene.dans(MINUTE), [paire("Écoute des paroles", "C'est fini.")]);
    version(bonne);
    assert_eq!(scene.dans(2 * MINUTE), [paire("Une question pour toi", "Et là ?")]);
    assert_eq!(scene.dans(3 * MINUTE), []);
}

/// Un fichier retouché à la main, une horloge remise à l'heure : on repart de maintenant, sans tout redire.
#[test]
fn un_regard_abime_ou_dans_le_futur_repart_de_maintenant() {
    for faux in ["n'importe quoi", "2999-01-01T00:00:00Z"] {
        let scene = Scene::neuve();
        scene.poser("Avant ?", None);
        scene.banc.regie.etat().unwrap().reglages.nouvelles.regard = Some(faux.into());
        assert_eq!(scene.dans(MINUTE), [], "{faux}");
        let regard = scene.banc.regie.etat().unwrap().reglages.nouvelles.regard.clone().unwrap();
        assert!(regard.as_str() < "2999", "{regard}");
    }
}

#[test]
fn sans_dossier_ouvert_ou_dans_l_exemple_le_regard_attend() {
    let scene = Scene { banc: Banc::nu(), nouvelles: Nouvelles::default() };
    assert_eq!(scene.dans(0), []);
    assert!(!scene.banc.chemin("ordi/reglages.json").exists());

    let scene = Scene::neuve();
    scene.poser("Pendant l'exemple ?", None);
    let avant = scene.banc.regie.etat().unwrap().reglages.nouvelles.clone();
    scene.banc.ok(json!({ "type": "essayer_exemple" }));
    assert_eq!(scene.dans(MINUTE), []);
    assert_eq!(scene.banc.regie.etat().unwrap().reglages.nouvelles, avant);
    scene.banc.ok(json!({ "type": "quitter_exemple" }));
    assert_eq!(scene.dans(MINUTE), [paire("Une question pour toi", "Pendant l'exemple ?")]);
}

#[test]
fn un_texte_long_ou_sur_plusieurs_lignes_se_coupe() {
    let scene = Scene::neuve();
    scene.poser(&format!("Une\nligne\t  puis {}", "é".repeat(400)), None);
    let texte = scene.dans(MINUTE).remove(0).1;
    assert!(texte.starts_with("Une ligne puis ééé") && texte.ends_with("é…"), "{texte}");
    assert_eq!(texte.chars().count(), 150);
}

/// Les écrans et les notifications nomment un travail par les mêmes mots.
#[test]
fn chaque_travail_porte_le_nom_que_montrent_les_ecrans() {
    use GenreTravail::*;
    let tous = [Mesurer, CopieDeLecture, PreparerMontage, AjouterAuMontage, Export, ImagesMontage, Copie, PoserMusique, Couverture, Analyser, Onde, Planche, Ecoute, SousTitres, Telechargement, Transformation, Menage, Jeter, Envoi, ClaudeCode, Automations, ConnexionFewchat, ConnexionMetricool, Metricool, MiseAJour];
    let ecrans = include_str!("../../../../ecrans/textes/coquille.ts");
    let ligne = ecrans.lines().find(|l| l.starts_with("export const GENRES")).unwrap();
    assert_eq!(ligne.matches("dit('").count(), tous.len());
    for genre in tous {
        let attendu = format!(" {}: dit('{}')", serde_json::to_value(genre).unwrap().as_str().unwrap(), crate::nouvelles::libelle(genre));
        assert!(ligne.contains(&attendu), "{attendu}");
    }
}
