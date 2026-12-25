//! La recherche du ménage : les doublons, les oubliés, ce qui est protégé, ce qui n'a pas été regardé.
use super::*;
use regie_formats::{BilanMenage, Doublon, EtatTravail, FichierTrouve, MenageVu, Role, Travail};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

pub(super) const MO: usize = 1_100_000;

/// Un contenu propre à `graine`, assez gros pour compter comme doublon.
pub(super) fn contenu(graine: u8) -> Vec<u8> {
    (0..MO).map(|i| (i % 251) as u8 ^ graine).collect()
}

pub(super) fn poser(banc: &Banc, relatif: &str, octets: &[u8]) -> PathBuf {
    let chemin = banc.chemin(relatif);
    fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    fs::write(&chemin, octets).unwrap();
    chemin
}

/// Un fichier creux : sa taille sans sa place sur le disque.
pub(super) fn creux(banc: &Banc, relatif: &str, octets: u64, jours: u64) {
    let fichier = fs::File::create(banc.chemin(relatif)).unwrap();
    fichier.set_len(octets).unwrap();
    fichier.set_modified(SystemTime::now() - Duration::from_secs(jours * 86_400 + 600)).unwrap();
}

impl Banc {
    pub(super) fn chercher(&self) -> Travail {
        let Reponse::ChercherMenage(t) = self.ok(json!({ "type": "chercher_menage" })) else { unreachable!() };
        t
    }

    pub(super) fn menage(&self) -> MenageVu {
        let Reponse::Menage(m) = self.ok(json!({ "type": "menage" })) else { unreachable!() };
        m
    }

    pub(super) fn bilan(&self) -> BilanMenage {
        let travail = self.chercher();
        assert_eq!(self.fin(&travail.id), EtatTravail::Fini { adresse: None });
        self.menage().bilan.unwrap()
    }

    /// Change une fiche telle que Régie l'a en mémoire.
    pub(super) fn citer(&self, id: &Id, changer: impl FnOnce(&mut Fiche)) {
        let mut etat = self.regie.etat().unwrap();
        let atelier = etat.atelier(&self.regie.lieux.donnees).unwrap();
        changer(atelier.fiches.par_id.get_mut(id).unwrap());
    }
}

/// Où est ce fichier, relativement à sa source.
pub(super) fn ou(fichier: &FichierTrouve) -> String {
    let regie_formats::Cible::Source { source, chemin } = &fichier.fichier else { unreachable!() };
    format!("{source}:{chemin}")
}

pub(super) fn exemplaires(doublon: &Doublon) -> Vec<String> {
    let mut lus: Vec<_> = doublon.exemplaires.iter().map(ou).collect();
    lus.sort();
    lus
}

pub(super) fn piece(chemin: &str) -> regie_formats::Piece {
    regie_formats::Piece { chemin: chemin.into(), repere: crate::reperes::inconnu(1), choisi: false }
}

/// Ligne 1.
#[test]
fn trois_copies_dans_deux_sources_font_un_groupe() {
    let banc = Banc::pret();
    banc.poser_source("d", "rushs");
    for relatif in ["videos/a.mp4", "videos/x/b.mp4", "rushs/Décembre/c.mp4"] {
        poser(&banc, relatif, &contenu(1));
    }
    let mut autre = contenu(1);
    autre[500_000] ^= 1;
    poser(&banc, "videos/milieu.mp4", &autre);
    for relatif in ["videos/petit.mp4", "videos/petit-2.mp4"] {
        poser(&banc, relatif, &[7; 999_999]);
    }
    let bilan = banc.bilan();
    assert_eq!(bilan.doublons.len(), 1);
    assert_eq!(bilan.doublons[0].octets, MO as u64);
    assert_eq!(exemplaires(&bilan.doublons[0]), ["d:Décembre/c.mp4", "s:a.mp4", "s:x/b.mp4"]);
    let c = bilan.doublons[0].exemplaires.iter().find(|f| f.nom == "c.mp4").unwrap();
    assert_eq!((c.place.as_str(), c.octets), ("rushs / Décembre", MO as u64));
    assert!(bilan.oublies.is_empty() && bilan.incompletes.is_empty() && !bilan.tronque);
}

/// Ligne 2.
#[test]
fn deux_noms_pour_un_meme_fichier_ne_sont_pas_un_doublon() {
    let banc = Banc::pret();
    let a = poser(&banc, "videos/a.mp4", &contenu(1));
    fs::hard_link(a, banc.chemin("videos/b.mp4")).unwrap();
    assert!(banc.bilan().doublons.is_empty());
}

/// Ligne 4.
#[test]
fn oublie_il_faut_etre_gros_vieux_et_cite_par_personne() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    creux(&banc, "videos/oui.mp4", 201_000_000, 91);
    creux(&banc, "videos/recent.mp4", 201_000_001, 89);
    creux(&banc, "videos/leger.mp4", 199_000_000, 91);
    creux(&banc, "videos/cite.mp4", 202_000_000, 91);
    creux(&banc, "videos/notes.txt", 203_000_000, 91);
    creux(&banc, "videos/gros.zip", 250_000_000, 91);
    banc.citer(&id, |f| drop(f.pieces.insert(Role::Regarder, piece("cite.mp4"))));
    let noms: Vec<_> = banc.bilan().oublies.iter().map(ou).collect();
    assert_eq!(noms, ["s:gros.zip", "s:oui.mp4"]);
}

/// La fiche le cite encore à son ancienne place : Régie n'a pas relu le dossier depuis.
#[test]
fn renomme_hors_de_regie_il_reste_protege() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    creux(&banc, "videos/renomme.mp4", 201_000_000, 91);
    banc.citer(&id, |f| drop(f.pieces.insert(Role::Finale, piece("ancien.mp4"))));
    assert_eq!(banc.bilan().oublies.len(), 1);
    let repere = crate::reperes::repere(&banc.chemin("videos/renomme.mp4")).unwrap();
    banc.citer(&id, |f| drop(f.pieces.insert(Role::Finale, regie_formats::Piece { repere, ..piece("ancien.mp4") })));
    assert!(banc.bilan().oublies.is_empty());
}

/// Ligne 5.
#[test]
fn ce_qui_n_a_pas_ete_regarde_est_dit() {
    let banc = Banc::pret();
    banc.poser_source("d", "disque");
    banc.poser_source("n", "nuage");
    fs::remove_dir(banc.chemin("disque")).unwrap();
    for relatif in ["videos/a.mp4", "videos/b.mp4", "nuage/c.mp4"] {
        poser(&banc, relatif, &contenu(1));
    }
    assert!(std::process::Command::new("/usr/bin/chflags").arg("nodump").arg(banc.chemin("nuage/c.mp4")).status().unwrap().success());
    let bilan = banc.bilan();
    assert_eq!(bilan.incompletes, ["disque", "nuage"]);
    assert_eq!(exemplaires(&bilan.doublons[0]), ["s:a.mp4", "s:b.mp4"]);
}

/// Retient le travail juste avant sa première lecture entière ; rend de quoi le savoir et de quoi le relâcher.
pub(super) fn retenir(banc: &Banc, geste: impl FnOnce() + Send + 'static) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (arrive, attendre) = (mpsc::channel(), mpsc::channel::<()>());
    let (dire, partir) = (arrive.0, attendre.1);
    *banc.regie.menage.pendant.lock().unwrap() = Some(Box::new(move || {
        geste();
        dire.send(()).unwrap();
        partir.recv().unwrap();
    }));
    (arrive.1, attendre.0)
}

/// Ligne 6.
#[test]
fn arrete_le_bilan_d_avant_reste_et_un_fichier_qui_change_est_ecarte() {
    let banc = Banc::pret();
    poser(&banc, "videos/a.mp4", &contenu(1));
    poser(&banc, "videos/b.mp4", &contenu(1));
    let avant = banc.bilan();
    poser(&banc, "videos/c.mp4", &contenu(2));
    poser(&banc, "videos/d.mp4", &contenu(2));
    let (arrive, partir) = retenir(&banc, || {});
    let travail = banc.chercher();
    arrive.recv_timeout(Duration::from_secs(10)).unwrap();
    banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    partir.send(()).unwrap();
    assert_eq!(banc.fin(&travail.id), EtatTravail::Arrete);
    assert_eq!(banc.menage().bilan.unwrap(), avant);

    // Récrit pendant que Régie le lit : ni doublon, ni oublié.
    for nom in ["c.mp4", "d.mp4"] {
        fs::remove_file(banc.chemin("videos").join(nom)).unwrap();
    }
    poser(&banc, "videos/e.mp4", &contenu(1));
    let change = banc.chemin("videos/e.mp4");
    let (arrive, partir) = retenir(&banc, move || {
        fs::write(&change, contenu(1)).unwrap();
        fs::File::options().write(true).open(&change).unwrap().set_modified(SystemTime::now() + Duration::from_secs(60)).unwrap();
    });
    let travail = banc.chercher();
    arrive.recv_timeout(Duration::from_secs(10)).unwrap();
    partir.send(()).unwrap();
    assert_eq!(banc.fin(&travail.id), EtatTravail::Fini { adresse: None });
    assert_eq!(exemplaires(&banc.menage().bilan.unwrap().doublons[0]), ["s:a.mp4", "s:b.mp4"]);
}
