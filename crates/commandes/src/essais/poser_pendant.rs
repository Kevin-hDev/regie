//! Critère 3 : ce qui change, se ferme ou se coupe pendant une pose. Ni fichier sans fiche, ni fiche fausse, ni version abîmée.
#[cfg(unix)]
use super::fabrique::attendre;
use super::historique::actions;
#[cfg(unix)]
use super::historique::basculer;
#[cfg(unix)]
use super::plateau::{ffmpeg_retenu, vivant};
use super::poser::{a, regle, DEPART, FINALE};
use super::*;
use crate::ecriture::coupure;
use crate::pose::Pose;
use regie_formats::{CodeErreur, EtatPose, Role};
#[cfg(unix)]
use regie_formats::{EtatTravail, Travail};

/// Une pose arrêtée au milieu de son travail, prête à repartir quand `bloque` s'en va.
#[cfg(unix)]
struct EnRoute {
    banc: Banc,
    id: Id,
    travail: Travail,
    bloque: PathBuf,
    numero: PathBuf,
    _faux: TempDir,
}

#[cfg(unix)]
impl EnRoute {
    fn partie() -> Self {
        let faux = tempfile::tempdir().unwrap();
        let (programmes, bloque, numero) = ffmpeg_retenu(faux.path());
        let (banc, id) = regle(programmes);
        banc.au_calme();
        fs::write(&bloque, "").unwrap();
        drop(fs::remove_file(&numero));
        let travail = banc.lancer_la_pose(&id).unwrap();
        attendre("ffmpeg", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
        Self { banc, id, travail, bloque, numero, _faux: faux }
    }

    fn finir(&self) -> EtatTravail {
        fs::remove_file(&self.bloque).unwrap();
        self.banc.fin(&self.travail.id)
    }

    fn echoue(&self, phrase: &str) {
        assert_eq!(self.finir(), EtatTravail::Echec { message: phrase.into() });
        self.rien_de_pose();
    }

    /// Rien à côté de la vidéo, pas même caché.
    fn rien_de_pose(&self) {
        let noms: Vec<_> = fs::read_dir(self.banc.chemin("videos/film")).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(noms, ["film.mp4"]);
    }
}

#[cfg(unix)]
#[test]
fn la_fiche_change_pendant_la_pose() {
    let route = EnRoute::partie();
    let EnRoute { banc, id, .. } = &route;
    // Redemandée, elle n'est pas faite deux fois.
    assert_eq!(banc.lancer_la_pose(id).unwrap().id, route.travail.id);
    banc.regler(id, "volume", a(-12.0)).unwrap();
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "film" }));
    let recu = banc.ecouter();
    let historique = banc.historique();
    assert_eq!(route.finir(), EtatTravail::Fini { adresse: None });
    // Faite avec les réglages de son départ : dépassée, pas perdue. Rien de ce que l'utilisateur a changé n'est défait.
    assert_eq!((banc.pose(), banc.historique()), (EtatPose::Depassee, historique));
    assert_eq!(serde_json::to_value(&banc.fiche(id).musique.pistes).unwrap()[0]["parties"][0]["volume"], json!(-12.0));
    assert!(recu.try_iter().any(|e| matches!(e, regie_formats::Evenement::Videos { videos: Some(v) } if v == [id.clone()])));
    basculer(banc, "annuler");
    assert_eq!(banc.pose(), EtatPose::AJour);
}

#[cfg(unix)]
#[test]
fn la_video_change_pendant_la_pose() {
    let route = EnRoute::partie();
    let mut autre = super::plateau::media("film.mp4");
    autre.extend([0; 64]);
    fs::write(route.banc.chemin(DEPART), autre).unwrap();
    route.echoue("Cette vidéo a changé pendant la pose de la musique. Recommence quand elle est finie.");
    assert!(route.banc.fiche(&route.id).fabriques.is_empty());
}

/// Hors de ce que la fabrication surveille elle-même : avant qu'elle commence, ou après qu'elle a fini.
#[test]
fn la_video_change_juste_avant_l_ecriture() {
    let (banc, id) = regle(Programmes::default());
    let changer = || fs::write(banc.chemin(DEPART), "remontée entre-temps").unwrap();
    let echec = Pose::de(&banc.regie, id.clone()).finir_apres("neuve", changer).unwrap_err();
    assert_eq!((echec.code, banc.chemin(FINALE).exists()), (CodeErreur::ChangeAilleurs, false));
    assert!(banc.fiche(&id).fabriques.is_empty());
}

#[cfg(unix)]
#[test]
fn la_video_s_en_va_pendant_la_pose() {
    let route = EnRoute::partie();
    route.banc.ok(json!({ "type": "retirer_videos", "videos": [route.id] }));
    route.echoue("Cette vidéo n'est plus là. Reviens à la liste.");
}

#[cfg(unix)]
#[test]
fn l_atelier_change_pendant_la_pose() {
    let route = EnRoute::partie();
    fs::create_dir(route.banc.chemin("autre")).unwrap();
    let lieu = route.banc.autoriser("autre");
    route.banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    route.echoue("Un dossier de Régie a changé pendant ce travail. Reviens à cette vidéo, puis recommence.");
    let lieu = route.banc.autoriser("Regie");
    route.banc.ok(json!({ "type": "retrouver_atelier", "lieu": lieu }));
    assert!(route.banc.fiche(&route.id).fabriques.is_empty());
}

#[cfg(unix)]
#[test]
fn regie_se_ferme_pendant_la_pose() {
    let mut route = EnRoute::partie();
    let debut = std::time::Instant::now();
    route.banc.regie.fermer();
    assert!(debut.elapsed() < std::time::Duration::from_secs(2) && !vivant(&route.numero));
    route.rien_de_pose();
    route.banc.relancer();
    assert!(route.banc.fiche(&route.id).fabriques.is_empty());
}

/// Coupée à chaque écriture, puis Régie rouverte. `avant` : ce qui était déjà là.
fn coupee_partout(avant: impl Fn(&Banc, &Id)) {
    for pas in 0.. {
        let (mut banc, id) = regle(Programmes::default());
        avant(&banc, &id);
        let (choisie, historique) = (banc.fiche(&id).pieces.remove(&Role::Finale).filter(|p| p.choisi), actions(&banc, None).len());
        let ancienne = fs::read_to_string(banc.chemin(FINALE)).ok();
        let pose = Pose::de(&banc.regie, id.clone());
        coupure::apres(Some(pas));
        let finie = pose.finir_avec("neuve");
        coupure::apres(None);
        drop(pose);
        banc.relancer();

        let contenu = fs::read_to_string(banc.chemin(FINALE)).ok();
        assert!(contenu.as_deref() == Some("neuve") || contenu == ancienne, "pas {pas}");
        let (fiche, etat) = (banc.fiche(&id), banc.pose());
        assert_eq!(etat == EtatPose::AJour, contenu.as_deref() == Some("neuve"), "pas {pas} : {etat:?}");
        // La fiche ne parle d'un fichier fabriqué que si elle le connaît, et le disque n'en porte aucun qu'elle ignore.
        let noms = fs::read_dir(banc.chemin("videos/film")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
        let inconnus: Vec<String> = noms.filter(|n| !["film.mp4", "la mienne.mp4"].contains(&n.as_str()) && !fiche.fabriques.values().any(|f| f.chemin.ends_with(n))).collect();
        assert_eq!(inconnus, Vec::<String>::new(), "pas {pas}");
        // Le choix de l'utilisateur est toujours là, ou son action permet de le rendre.
        if let Some(choisie) = choisie {
            assert!(fiche.pieces.get(&Role::Finale) == Some(&choisie) || actions(&banc, None).len() == historique + 1, "pas {pas}");
        }
        if finie.is_ok() {
            assert!(pas > 4, "{pas} pas");
            return;
        }
        if etat != EtatPose::AJour {
            Pose::de(&banc.regie, id.clone()).finir_avec("refaite").unwrap();
        }
        assert_eq!((banc.pose(), banc.photo("videos").len()), (EtatPose::AJour, 2 + usize::from(banc.chemin("videos/film/la mienne.mp4").exists())), "pas {pas}");
    }
}

#[test]
fn une_premiere_pose_coupee_a_chaque_ecriture() {
    coupee_partout(|_, _| {});
}

#[test]
fn une_pose_suivante_coupee_a_chaque_ecriture() {
    coupee_partout(|banc, id| {
        Pose::de(&banc.regie, id.clone()).finir_avec("ancienne").unwrap();
        banc.poser("videos/film/la mienne.mp4", "à moi", 0);
        banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "film/la mienne.mp4" }));
        banc.regler(id, "volume", a(-12.0)).unwrap();
    });
}
