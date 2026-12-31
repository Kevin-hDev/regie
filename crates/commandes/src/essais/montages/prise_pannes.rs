//! Une prise de voix qui n'arrive pas au bout : illisible, arrêtée, sans place ou coupée.
use super::preparer::Atelier;
use super::prise::MICRO;
use super::*;
use crate::ecriture::coupure;
#[cfg(unix)]
use crate::essais::{fabrique::attendre, plateau::ffmpeg_retenu};
use crate::essais::plateau::programmes;
use crate::montages::prise::{finir_sur_place, lancer, preparer};
use crate::pose::place_libre;
use regie_formats::{CodeErreur, EtatTravail};
#[cfg(unix)]
use std::fs;
use std::time::Instant;

#[test]
fn illisible_elle_attend_qu_on_la_recommence_ou_qu_on_l_abandonne() {
    let atelier = Atelier::neuf(programmes());
    let avant = atelier.scene.montage();
    let prise = atelier.enregistrer(b"ceci n'est pas un son");
    for _ in 0..2 {
        let EtatTravail::Echec { message } = atelier.scene.banc.fin(&atelier.finir_prise(&prise, 0.0, None).unwrap()) else { unreachable!() };
        assert_eq!(message, "Régie n'arrive pas à lire cette prise de voix. Recommence l'enregistrement.");
        assert_eq!((atelier.prises(), atelier.fichiers_de_voix()), (1, 0));
    }
    assert_eq!((atelier.scene.montage(), atelier.scene.banc.elements().len()), (avant, 0));
    atelier.abandonner(&prise).unwrap();
    assert_eq!(atelier.prises(), 0);
}

/// L'utilisateur ne redira pas ce qu'il a dit : arrêter le rangement ne jette pas la prise.
#[cfg(unix)]
#[test]
fn arretee_en_route_elle_se_range_a_la_demande_suivante() {
    let outils = tempfile::tempdir().unwrap();
    let (lents, bloque, numero) = ffmpeg_retenu(outils.path());
    let atelier = Atelier::neuf(lents);
    let avant = atelier.scene.montage();
    let prise = atelier.enregistrer(&atelier.micro(MICRO));
    fs::write(&bloque, "").unwrap();
    let travail = atelier.finir_prise(&prise, 0.48, None).unwrap();
    attendre("FFmpeg", || numero.exists().then_some(()));
    // Pendant qu'elle se range, elle n'est plus à personne d'autre.
    assert_eq!(atelier.morceau(prise.as_str(), 0, b"x"), 404);
    atelier.scene.banc.ok(json!({ "type": "arreter_travail", "travail": travail }));
    assert!(matches!(atelier.scene.banc.fin(&travail), EtatTravail::Arrete));
    fs::remove_file(&bloque).unwrap();
    assert_eq!((atelier.prises(), atelier.scene.montage(), atelier.scene.banc.elements().len()), (1, avant, 0));
    assert!(matches!(atelier.scene.banc.fin(&atelier.finir_prise(&prise, 0.48, None).unwrap()), EtatTravail::Fini { .. }));
    assert_eq!((atelier.prises(), atelier.voix().len()), (0, 1));
}

/// Arrêtée avant son tour, derrière une autre qui se range : rien d'elle n'a encore été fait, et elle attend quand même.
#[cfg(unix)]
#[test]
fn arretee_avant_son_tour_elle_se_range_a_la_demande_suivante() {
    let outils = tempfile::tempdir().unwrap();
    let (lents, bloque, numero) = ffmpeg_retenu(outils.path());
    let atelier = Atelier::neuf(lents);
    let banc = &atelier.scene.banc;
    let micro = atelier.micro(MICRO);
    let premiere = atelier.enregistrer(&micro);
    fs::write(&bloque, "").unwrap();
    let devant = atelier.finir_prise(&premiere, 0.0, None).unwrap();
    attendre("FFmpeg", || numero.exists().then_some(()));
    let seconde = atelier.enregistrer(&micro);
    let derriere = atelier.finir_prise(&seconde, 0.48, None).unwrap();
    banc.ok(json!({ "type": "arreter_travail", "travail": derriere }));
    assert!(matches!(banc.fin(&derriere), EtatTravail::Arrete));
    fs::remove_file(&bloque).unwrap();
    assert!(matches!(banc.fin(&devant), EtatTravail::Fini { .. }));
    assert_eq!((atelier.prises(), atelier.voix().len()), (1, 1));
    assert!(matches!(banc.fin(&atelier.finir_prise(&seconde, 0.48, None).unwrap()), EtatTravail::Fini { .. }));
    assert_eq!((atelier.prises(), atelier.voix().len()), (0, 2));
}

/// Régie n'a plus de place pour ce travail, ou se ferme, une fois la prise déjà sortie.
#[test]
fn son_rangement_refuse_elle_attend_encore() {
    let atelier = Atelier::neuf(programmes());
    let regie = &atelier.scene.banc.regie;
    let prise = atelier.enregistrer(&atelier.micro(MICRO));
    let prete = preparer(regie, &prise, atelier.scene.id.clone(), 0.0, None).unwrap();
    regie.travaux.fermer(Instant::now());
    lancer(regie, prete).unwrap_err();
    assert_eq!(atelier.prises(), 1);
    atelier.abandonner(&prise).unwrap();
}

#[test]
fn sans_place_le_micro_ne_s_ouvre_pas() {
    let atelier = Atelier::neuf(programmes());
    place_libre(Some(1 << 20));
    let refus = atelier.commencer_prise().unwrap_err();
    place_libre(None);
    assert_eq!((refus.code, atelier.prises()), (CodeErreur::Disque, 0));
}

impl Atelier {
    /// Coupe à chaque pas durable, puis rouvre Régie : `lire` rend le nombre de sons posés, de fiches et de fichiers, toujours égaux.
    pub(super) fn couper_partout<T>(&mut self, preparer: impl Fn(&Self) -> T, faire: impl Fn(&Self, T) -> Result<(), Erreur>, lire: impl Fn(&Self) -> [usize; 3]) {
        let avant = self.scene.montage();
        let pas = (0..60).find(|&pas| {
            let pret = preparer(self);
            coupure::apres(Some(pas));
            let rendu = faire(self, pret);
            coupure::apres(None);
            let banc = &mut self.scene.banc;
            banc.regie.fermer();
            banc.regie = ouvrir_avec(banc.dossier.path(), "ordi", programmes());
            banc.ok(json!({ "type": "demarrage" }));
            let [poses, fiches, fichiers] = lire(self);
            assert_eq!([fiches, fichiers], [poses, poses], "au pas {pas}");
            if poses == 0 {
                assert_eq!(self.scene.montage(), avant, "au pas {pas}");
                assert!(rendu.is_err(), "au pas {pas}");
            }
            poses == 1
        });
        assert!(pas.is_some_and(|pas| pas > 3), "{pas:?}");
    }
}

/// La voix est posée avec son fichier, ou rien n'a bougé ; la prise, elle, ne reste jamais.
#[test]
fn coupee_a_chaque_pas_rien_n_est_a_moitie_fait() {
    let mut atelier = Atelier::neuf(programmes());
    let micro = atelier.micro(MICRO);
    let finir = |atelier: &Atelier, prise: Id| finir_sur_place(&atelier.scene.banc.regie, &prise, &atelier.scene.id, 0.5);
    atelier.couper_partout(|atelier| atelier.enregistrer(&micro), finir, |atelier| {
        assert_eq!(atelier.prises(), 0);
        [atelier.voix().len(), atelier.scene.banc.elements().len(), atelier.fichiers_de_voix()]
    });
}
