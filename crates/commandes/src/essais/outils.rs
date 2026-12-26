//! La boîte à outils vue des écrans : ce qui est fabriqué, où, et ce qui ne bouge pas.
#[cfg(unix)]
use super::fabrique::attendre;
use super::plateau::{fabriquer, programmes};
#[cfg(unix)]
use super::plateau::{ffmpeg_retenu, ffmpeg_sans_fin, ffmpeg_sans_place, vivant};
use super::*;
use regie_formats::{CodeErreur, EtatTravail, GenreTravail, Rangement, Transformation, Travail};
use std::sync::atomic::AtomicBool;

/// Un film bruité, donc lourd : de quoi l'alléger vraiment.
pub(super) const BRUIT: &str = "-f lavfi -i testsrc2=s=320x180:r=25:d=2,noise=alls=40:allf=t -f lavfi -i sine=d=2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest";

pub(super) fn banc(programmes: Programmes) -> Banc {
    let banc = Banc::avec(programmes);
    banc.poser_source("s", "videos");
    banc
}

/// Un média dans la source `s`.
pub(super) fn media_source(banc: &Banc, nom: &str, arguments: &str) -> Value {
    let chemin = banc.chemin("videos").join(nom);
    fs::create_dir_all(chemin.parent().unwrap()).unwrap();
    fabriquer(&chemin, arguments);
    json!({ "type": "source", "source": "s", "chemin": nom })
}

pub(super) fn alleger(force: &str) -> Value {
    json!({ "type": "alleger", "comment": { "type": force } })
}

pub(super) fn convertir(vers: &str) -> Value {
    json!({ "type": "convertir", "vers": vers })
}

impl Banc {
    pub(super) fn transformer(&self, fichiers: Value, outil: Value) -> Result<Vec<Travail>, Erreur> {
        match self.agir(json!({ "type": "transformer", "fichiers": fichiers, "outil": outil }))? {
            Reponse::Transformer(t) => Ok(t),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn transformations(&self) -> Vec<Transformation> {
        let Reponse::Transformations(t) = self.ok(json!({ "type": "transformations" })) else { unreachable!() };
        t
    }

    pub(super) fn transformation(&self, travail: &Id) -> Transformation {
        self.transformations().into_iter().find(|t| t.travail.id == *travail).unwrap()
    }

    /// Un seul fichier, mené à sa fin.
    pub(super) fn fait(&self, fichier: &Value, outil: Value) -> Result<Transformation, String> {
        let travail = self.transformer(json!([fichier]), outil).map_err(|e| e.message)?.remove(0);
        match self.fin(&travail.id) {
            EtatTravail::Fini { .. } => Ok(self.transformation(&travail.id)),
            EtatTravail::Echec { message } => Err(message),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn ouvrage(&self, fait: &Transformation) -> PathBuf {
        self.regie.montrable(&regie_formats::Cible::Ouvrage { travail: fait.travail.id.clone() }).unwrap()
    }

    pub(super) fn empreinte_de(&self, chemin: &Path) -> String {
        crate::reperes::empreinte(&fs::read(chemin).unwrap())
    }
}

pub(super) fn mesures(chemin: &Path) -> regie_formats::Mesures {
    crate::medias::mesurer(&programmes(), chemin, &AtomicBool::new(false)).unwrap()
}

/// Tous les fichiers sous un dossier, cachés compris.
pub(super) fn noms(dossier: &Path) -> Vec<String> {
    let entrees = walkdir::WalkDir::new(dossier).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file());
    let mut noms: Vec<_> = entrees.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    noms.sort();
    noms
}

/// Ligne 2.
#[test]
fn a_cote_dans_une_source_dans_sorties_sinon() {
    let banc = banc(programmes());
    let dedans = media_source(&banc, "film.mp4", BRUIT);
    let fait = banc.fait(&dedans, alleger("fort")).unwrap();
    assert_eq!(fait.ouvrage.as_ref().unwrap().rangement, Rangement::ACote);
    assert_eq!(banc.ouvrage(&fait), banc.chemin("videos/film allégé.mp4"));

    fs::create_dir(banc.chemin("dehors")).unwrap();
    fabriquer(&banc.chemin("dehors/loin.mp4"), BRUIT);
    let lieu = banc.autoriser("dehors/loin.mp4");
    let fait = banc.fait(&json!({ "type": "lieu", "lieu": lieu }), alleger("fort")).unwrap();
    assert_eq!(fait.ouvrage.as_ref().unwrap().rangement, Rangement::Sorties);
    assert_eq!(banc.ouvrage(&fait), banc.chemin("Regie/Sorties/loin allégé.mp4"));
    assert_eq!(noms(&banc.chemin("dehors")), ["loin.mp4"]);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bloque = media_source(&banc, "fige/clos.mp4", BRUIT);
        let dossier = banc.chemin("videos/fige");
        fs::set_permissions(&dossier, fs::Permissions::from_mode(0o555)).unwrap();
        let fait = banc.fait(&bloque, alleger("fort"));
        fs::set_permissions(&dossier, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(fait.unwrap().ouvrage.unwrap().rangement, Rangement::Sorties);
        assert_eq!(noms(&dossier), ["clos.mp4"]);
    }
}

/// Ligne 3.
#[cfg(unix)]
#[test]
fn la_meme_demande_deux_fois_ne_refait_ni_n_ecrase() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, _) = ffmpeg_retenu(outils.path());
    let banc = banc(programmes);
    let film = media_source(&banc, "film.mp4", BRUIT);
    fs::write(&bloque, "").unwrap();
    let un = banc.transformer(json!([film]), alleger("fort")).unwrap().remove(0);
    let deux = banc.transformer(json!([film]), alleger("fort")).unwrap().remove(0);
    assert_eq!(un.id, deux.id);
    assert_eq!(banc.transformations().len(), 1);
    fs::remove_file(&bloque).unwrap();
    banc.fin(&un.id);
    let premier = banc.chemin("videos/film allégé.mp4");
    let avant = banc.empreinte_de(&premier);
    let fait = banc.fait(&film, alleger("fort")).unwrap();
    assert_eq!(fait.ouvrage.unwrap().nom, "film allégé 2.mp4");
    assert_eq!(banc.empreinte_de(&premier), avant);
    assert_eq!(banc.transformations().len(), 2);
    assert_eq!(banc.transformations()[1].travail.id, un.id);
}

/// Ligne 5.
#[cfg(unix)]
#[test]
fn un_arret_ne_laisse_ni_fichier_ni_programme() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = banc(programmes);
    let un = media_source(&banc, "un.mp4", BRUIT);
    let deux = media_source(&banc, "deux.mp4", BRUIT);
    let travaux = banc.transformer(json!([un, deux]), alleger("fort")).unwrap();
    attendre("le programme tourne", || numero.exists().then_some(()));
    assert_eq!(banc.transformation(&travaux[1].id).travail.etat, EtatTravail::EnAttente);
    for travail in travaux.iter().rev() {
        banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
        assert_eq!(banc.fin(&travail.id), EtatTravail::Arrete);
    }
    assert!(banc.transformations().iter().all(|t| t.travail.etat == EtatTravail::Arrete && t.ouvrage.is_none()));
    assert!(!vivant(&numero));
    assert_eq!(noms(&banc.chemin("videos")), ["deux.mp4", "un.mp4"]);
}

/// Ligne 6.
#[cfg(unix)]
#[test]
fn un_disque_plein_se_dit_et_ne_laisse_rien() {
    let outils = tempfile::tempdir().unwrap();
    let banc = banc(ffmpeg_sans_place(outils.path()).0);
    let film = media_source(&banc, "film.mp4", BRUIT);
    let plein = crate::erreurs::disque(std::io::ErrorKind::StorageFull.into()).message;
    assert_eq!(banc.fait(&film, alleger("fort")).unwrap_err(), plein);
    assert_eq!(noms(&banc.chemin("videos")), ["film.mp4"]);
}

/// Ligne 7.
#[cfg(unix)]
#[test]
fn un_original_qui_change_pendant_le_travail_fait_tout_refuser() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, bloque, numero) = ffmpeg_retenu(outils.path());
    let banc = banc(programmes);
    let film = media_source(&banc, "film.mp4", BRUIT);
    fs::write(&bloque, "").unwrap();
    let travail = banc.transformer(json!([film]), alleger("fort")).unwrap().remove(0);
    attendre("le programme tourne", || numero.exists().then_some(()));
    let original = banc.chemin("videos/film.mp4");
    let mut octets = fs::read(&original).unwrap();
    octets.extend_from_slice(b"encore");
    fs::write(&original, octets).unwrap();
    fs::remove_file(&bloque).unwrap();
    assert_eq!(banc.fin(&travail.id), EtatTravail::Echec { message: "Le fichier a changé pendant la préparation. Recommence quand il est fini.".into() });
    assert_eq!(noms(&banc.chemin("videos")), ["film.mp4"]);
}

/// Ligne 12.
#[test]
fn les_etats_restent_justes_apres_plus_de_cent_autres_travaux() {
    let banc = banc(programmes());
    let film = media_source(&banc, "film.mp4", BRUIT);
    let bon = banc.fait(&film, alleger("fort")).unwrap();
    fs::write(banc.chemin("videos/abime.mp4"), "pas une vidéo").unwrap();
    let abime = json!({ "type": "source", "source": "s", "chemin": "abime.mp4" });
    let phrase = banc.fait(&abime, alleger("fort")).unwrap_err();
    for _ in 0..101 {
        banc.regie.travaux.sur_place(GenreTravail::Copie, |_| Ok(())).unwrap();
    }
    assert!(banc.travaux().iter().all(|t| t.id != bon.travail.id));
    let apres = banc.transformations();
    assert_eq!(apres[0].travail.etat, EtatTravail::Echec { message: phrase });
    assert_eq!(apres[1].travail.etat, EtatTravail::Fini { adresse: None });
    assert_eq!(apres[1].ouvrage, bon.ouvrage);
    assert_eq!((apres[1].nom.as_str(), apres[1].octets), ("film.mp4", fs::metadata(banc.chemin("videos/film.mp4")).unwrap().len()));
    assert_eq!(code(banc.agir(json!({ "type": "transformer", "fichiers": [], "outil": alleger("fort") }))), CodeErreur::DemandeInvalide);
}
