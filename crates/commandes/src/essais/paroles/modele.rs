//! Le modèle : téléchargé, repris, refusé, choisi, effacé. `curl` est toujours un faux ; aucun essai ne touche au réseau.
use super::*;
use crate::essais::plateau::vivant;
use crate::pose::{place::MARGE, place_libre};
use regie_formats::{CodeErreur, EtatModele, Evenement, GenreTravail};

const COUPE: &str = "Le téléchargement s'est arrêté. Vérifie ta connexion, puis relance-le.";
const MAL_RECU: &str = "Le fichier reçu n'est pas le bon, Régie l'a effacé. Relance le téléchargement.";
const PAS_LE_BON: &str = "Ce fichier n'est pas le modèle attendu. Choisis ggml-large-v3-turbo.bin, ou télécharge-le.";
const OCCUPE: &str = "Une écoute ou un téléchargement est en cours. Arrête-le, puis efface le modèle.";
const FINI: EtatTravail = EtatTravail::Fini { adresse: None };

impl Scene {
    fn telecharger(&self) -> Result<Travail, Erreur> {
        self.travail(json!({ "type": "telecharger_modele" }))
    }

    fn choisir(&self, relatif: &str) -> Result<Travail, Erreur> {
        self.travail(json!({ "type": "choisir_modele", "lieu": self.banc.autoriser(relatif) }))
    }

    fn etat(&self) -> EtatModele {
        self.outil().modele.etat
    }

    fn effacer(&self) -> Result<Reponse, Erreur> {
        self.banc.agir(json!({ "type": "effacer_modele" }))
    }

    fn appels(&self) -> usize {
        fs::read_to_string(self.faux("appels")).unwrap_or_default().lines().count()
    }

    fn en_place(&self) {
        assert_eq!((self.etat(), self.rangement(), fs::read(self.modele("")).unwrap() == contenu_du_modele()), (EtatModele::Pret, vec![NOM.to_owned()], true));
    }
}

fn annonce(recu: &std::sync::mpsc::Receiver<Evenement>) -> bool {
    recu.try_iter().any(|e| matches!(e, Evenement::OutilEcoute))
}

#[test]
fn telecharge_verifie_puis_pret() {
    let scene = Scene::sans_modele();
    let outil = scene.outil();
    assert!(outil.programme && outil.telechargeable && outil.modele.etat == EtatModele::Absent);
    assert_eq!((outil.modele.nom.as_str(), outil.modele.octets, outil.modele.licence.as_str()), (NOM, 5_000, "MIT"));
    let recu = scene.banc.ecouter();
    let travail = scene.telecharger().unwrap();
    assert_eq!((travail.genre, &travail.video), (GenreTravail::Telechargement, &None));
    assert_eq!(scene.fin(Ok(travail)), FINI);
    assert!(annonce(&recu));
    scene.en_place();
    // Déjà là : rien n'est redemandé.
    assert_eq!((scene.fin(scene.telecharger()), scene.appels()), (FINI, 1));
    scene.reecouter();
}

/// Rien d'autre que `https`, même après un renvoi ; ni `.curlrc`, ni plus d'octets que prévu, ni connexion endormie.
#[test]
fn ce_que_curl_recoit() {
    let scene = Scene::sans_modele();
    scene.fin(scene.telecharger());
    let appel = fs::read_to_string(scene.faux("appels")).unwrap();
    let voulu = format!("--disable --proto =https --proto-redir =https --location --continue-at - --fail --silent --show-error --connect-timeout 30 --speed-limit 1000 --speed-time 60 --max-filesize 5000 --output {NOM}.partiel --url https://exemple.invalid/modele.bin");
    assert_eq!(appel.trim(), voulu);
}

#[test]
fn coupe_il_se_reprend_ou_il_en_etait() {
    let scene = Scene::sans_modele();
    scene.regler("coupe");
    assert_eq!(scene.fin(scene.telecharger()), echec(COUPE));
    assert_eq!((scene.etat(), scene.rangement()), (EtatModele::Commence { octets: 100 }, vec![format!("{NOM}.partiel")]));
    assert_eq!(scene.fin(scene.telecharger()), echec(COUPE));
    assert_eq!(scene.etat(), EtatModele::Commence { octets: 200 });
    scene.deregler("coupe");
    assert_eq!(scene.fin(scene.telecharger()), FINI);
    scene.en_place();
}

/// Régie coupée entre la fin du téléchargement et la vérification : le serveur refuserait d'envoyer la suite d'un fichier complet.
#[test]
fn deja_complet_curl_n_est_pas_rappele() {
    let scene = Scene::avec(|p| p.curl = None);
    fs::create_dir_all(scene.banc.chemin("ordi/modeles")).unwrap();
    fs::write(scene.modele(".partiel"), contenu_du_modele()).unwrap();
    // Et le reste d'une copie coupée elle aussi : il ne pèse pas sur le disque pour toujours.
    fs::write(scene.modele(".copie"), "reste").unwrap();
    assert_eq!(scene.fin(scene.telecharger()), FINI);
    scene.en_place();
}

#[test]
fn un_mauvais_fichier_s_efface_et_se_dit() {
    for serveur in [vec![7; 5_000], vec![7; 9_000]] {
        let scene = Scene::sans_modele();
        fs::write(scene.faux("serveur"), serveur).unwrap();
        assert_eq!(scene.fin(scene.telecharger()), echec(MAL_RECU));
        assert_eq!((scene.etat(), scene.rangement()), (EtatModele::Absent, vec![]));
    }
    // Un partiel plus gros que le modèle ne se complète pas : on repart de rien.
    let scene = Scene::sans_modele();
    fs::create_dir_all(scene.banc.chemin("ordi/modeles")).unwrap();
    fs::write(scene.modele(".partiel"), vec![7; 6_000]).unwrap();
    assert_eq!((scene.etat(), scene.fin(scene.telecharger())), (EtatModele::Absent, FINI));
    scene.en_place();
}

#[test]
fn arrete_il_garde_ce_qui_est_la_et_tout_s_annonce() {
    let scene = Scene::sans_modele();
    scene.regler("bloque");
    let recu = scene.banc.ecouter();
    let travail = scene.telecharger().unwrap();
    attendre("les premiers octets", || (scene.etat() == EtatModele::Commence { octets: 100 }).then_some(()));
    attendre("leur annonce", || annonce(&recu).then_some(()));
    attendre("l'avancée", || scene.banc.travaux().into_iter().find(|t| t.id == travail.id).filter(|t| matches!(t.etat, EtatTravail::EnCours { part } if (part - 0.02).abs() < 1e-6)));
    // Un seul à la fois : redemandé, ou choisi parmi les fichiers, c'est celui en cours.
    scene.banc.poser("bureau/modele.bin", contenu_du_modele(), 1);
    assert_eq!((scene.telecharger().unwrap().id, scene.choisir("bureau/modele.bin").unwrap().id), (travail.id.clone(), travail.id.clone()));
    assert_eq!(refuse(scene.effacer(), OCCUPE), CodeErreur::Occupe);
    recu.try_iter().for_each(drop);
    scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    assert_eq!(scene.fin(Ok(travail)), EtatTravail::Arrete);
    attendre("l'annonce de l'arrêt", || annonce(&recu).then_some(()));
    assert!(!vivant(&scene.faux("numero")));
    assert_eq!(scene.etat(), EtatModele::Commence { octets: 100 });
    scene.deregler("bloque");
    assert_eq!(scene.fin(scene.telecharger()), FINI);
    scene.en_place();
}

#[test]
fn sans_curl_ou_sans_place_rien_ne_part() {
    let scene = Scene::avec(|p| p.curl = None);
    assert!(!scene.outil().telechargeable);
    assert_eq!(scene.telecharger().unwrap_err().code, CodeErreur::ProgrammeAbsent);
    let scene = Scene::sans_modele();
    place_libre(Some(1_000));
    let refus = scene.telecharger().unwrap_err();
    place_libre(None);
    assert_eq!((refus.code, scene.appels(), scene.banc.travaux().iter().any(|t| t.genre == GenreTravail::Telechargement)), (CodeErreur::Disque, 0, false));
}

/// Le reste d'une copie coupée par un arrêt brutal s'efface : sa place est à compter comme libre.
#[test]
fn le_reste_d_une_copie_ne_prend_la_place_de_personne() {
    for choisi in [true, false] {
        let scene = Scene::sans_modele();
        scene.banc.poser("bureau/modele.bin", contenu_du_modele(), 1);
        fs::create_dir_all(scene.banc.chemin("ordi/modeles")).unwrap();
        fs::write(scene.modele(".copie"), vec![7; 4_900]).unwrap();
        place_libre(Some(MARGE + 100));
        let travail = if choisi { scene.choisir("bureau/modele.bin") } else { scene.telecharger() };
        place_libre(None);
        assert_eq!(scene.fin(travail), FINI);
        scene.en_place();
    }
}

#[test]
fn choisi_parmi_ses_fichiers_il_est_copie_verifie_et_l_original_reste() {
    let scene = Scene::sans_modele();
    scene.regler("coupe");
    scene.fin(scene.telecharger());
    scene.banc.poser("bureau/modele.bin", contenu_du_modele(), 1);
    let (avant, recu) = (scene.banc.photo("bureau"), scene.banc.ecouter());
    assert_eq!(scene.fin(scene.choisir("bureau/modele.bin")), FINI);
    assert!(annonce(&recu));
    // Le téléchargement commencé n'a plus d'objet.
    scene.en_place();
    assert_eq!(scene.banc.photo("bureau"), avant);
}

#[test]
fn un_autre_fichier_choisi_est_refuse_sans_rien_perdre() {
    let scene = Scene::sans_modele();
    scene.regler("coupe");
    scene.fin(scene.telecharger());
    scene.banc.poser("bureau/petit.bin", "petit", 1);
    scene.banc.poser("bureau/faux.bin", vec![7; 5_000], 1);
    fs::create_dir(scene.banc.chemin("bureau/dossier")).unwrap();
    let avant = scene.banc.photo("bureau");
    for refuse_d_avance in ["bureau/petit.bin", "bureau/dossier"] {
        assert_eq!(refuse(scene.choisir(refuse_d_avance), PAS_LE_BON), CodeErreur::DemandeInvalide);
    }
    // De la bonne taille : c'est l'empreinte qui le dit.
    assert_eq!(scene.fin(scene.choisir("bureau/faux.bin")), echec(PAS_LE_BON));
    assert_eq!((scene.etat(), scene.rangement()), (EtatModele::Commence { octets: 100 }, vec![format!("{NOM}.partiel")]));
    assert_eq!(scene.banc.photo("bureau"), avant);
    assert_eq!(code(scene.banc.agir(json!({ "type": "choisir_modele", "lieu": "/jamais/montre.bin" }))), CodeErreur::HorsLimites);
}

#[test]
fn d_une_autre_taille_il_compte_pour_absent() {
    let scene = Scene::prete();
    scene.en_place();
    fs::File::options().write(true).open(scene.modele("")).unwrap().set_len(4_999).unwrap();
    assert_eq!(scene.etat(), EtatModele::Absent);
    assert!(scene.ecouter().is_err());
    assert_eq!(scene.fin(scene.telecharger()), FINI);
    scene.en_place();
}

#[test]
fn efface_il_part_avec_ses_restes_mais_pas_pendant_une_ecoute() {
    let scene = Scene::prete();
    for reste in [".partiel", ".copie"] {
        fs::write(scene.modele(reste), "reste").unwrap();
    }
    scene.regler("bloque");
    let ecoute = scene.ecouter().unwrap();
    assert_eq!(refuse(scene.effacer(), OCCUPE), CodeErreur::Occupe);
    scene.deregler("bloque");
    assert_eq!(scene.fin(Ok(ecoute)), FINI);
    let recu = scene.banc.ecouter();
    let Reponse::EffacerModele(fait) = scene.effacer().unwrap() else { unreachable!() };
    assert_eq!((fait.action, scene.etat(), scene.rangement()), (None, EtatModele::Absent, vec![]));
    assert!(annonce(&recu));
    // Déjà parti, ce n'est pas une panne ; et les paroles, elles, restent.
    scene.effacer().unwrap();
    assert_eq!(scene.textes().len(), 2);
}
