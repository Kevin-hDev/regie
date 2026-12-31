//! La page d'un export, jouée par l'essai : elle attend son tour, envoie une vraie vidéo par morceaux, puis dit qu'elle a fini.
use super::preparer::Atelier;
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::plateau::fabriquer;
use crate::essais::poser::ranger;
use crate::Programmes;
use regie_formats::{CodeErreur, EtatTravail, ExportEnCours, Role, Travail};
use std::sync::OnceLock;

/// Ce que `TailleExport::P720` donne du film des essais, couché.
pub(super) const COTES: (u32, u32) = (1280, 720);
/// Bien moins que ce qui est permis : plusieurs morceaux, même pour un petit fichier.
const MORCEAU: usize = 64 << 10;
/// Ce que la page réécrit une fois tout le reste envoyé : la taille du fichier n'est connue qu'à la fin.
const DEBUT: usize = 48;

/// Un MP4 sans son de tant d'images à 30 par seconde, tel que la page l'écrit : les couleurs n'y sont pas dites. Les essais se le partagent.
pub(super) fn dessin(images: u32) -> Vec<u8> {
    static DESSINS: OnceLock<std::sync::Mutex<std::collections::BTreeMap<u32, Vec<u8>>>> = OnceLock::new();
    let mut dessins = DESSINS.get_or_init(Default::default).lock().unwrap();
    dessins.entry(images).or_insert_with(|| {
        let dossier = tempfile::tempdir().unwrap();
        let sortie = dossier.path().join("dessin.mp4");
        fabriquer(&sortie, &format!("-f lavfi -i testsrc2=s={}x{}:r=30 -frames:v {images} -c:v libx264 -preset ultrafast -pix_fmt yuv420p", COTES.0, COTES.1));
        fs::read(sortie).unwrap()
    }).clone()
}

impl Atelier {
    /// Trois secondes : deux plans du même film, dont on entend le son, et une musique de la bibliothèque qui baisse sous lui.
    pub(super) fn a_exporter(programmes: Programmes) -> Self {
        let atelier = Self::neuf(programmes);
        ranger(&atelier.scene.banc, "calme");
        changer_l_element(&atelier.scene.banc, "calme", |e| e.mesures = Some(mesures(1.0))).unwrap();
        let film = atelier.scene.montage().medias[0].id.clone();
        let suite = avec(plan("suite", 0.5, 1.0), json!({ "media": film }));
        let musique = avec(partie("m", "calme"), json!({ "debut_s": 1.5, "volume": -19.0, "baisse_db": 10.0 }));
        atelier.scene.changer("ajouter", json!([{ "quoi": "poser_plan", "plan": suite, "rang": null }, poser_piste("p", "musique"), { "quoi": "poser_son", "piste": "p", "son": musique }])).unwrap();
        assert_eq!(atelier.scene.montage().duree_s(), 3.0);
        atelier
    }

    pub(super) fn exporter(&self, nom: &str) -> Result<Id, Erreur> {
        self.demander_l_export(nom, json!({}))
    }

    pub(super) fn demander_l_export(&self, nom: &str, suite: Value) -> Result<Id, Erreur> {
        let demande = json!({ "type": "exporter_montage", "video": self.scene.id, "nom": nom, "taille": "720p", "images_par_s": 30, "qualite": "legere" });
        match self.scene.banc.agir(avec(demande, suite))? {
            Reponse::ExporterMontage(Travail { id, .. }) => Ok(id),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn commencer(&self, travail: &Id, secours: bool) -> Result<ExportEnCours, Erreur> {
        match self.scene.banc.agir(json!({ "type": "commencer_export", "travail": travail, "secours": secours }))? {
            Reponse::CommencerExport(export) => Ok(*export),
            autre => unreachable!("{autre:?}"),
        }
    }

    /// Dès que Régie attend la page.
    pub(super) fn a_dessiner(&self, travail: &Id, secours: bool) -> ExportEnCours {
        attendre("le tour de la page", || match self.commencer(travail, secours) {
            Err(e) if e.code == CodeErreur::Occupe => None,
            autre => Some(autre.unwrap()),
        })
    }

    pub(super) fn envoyer(&self, travail: &Id, place: usize, image: u32, octets: &[u8]) -> Result<(), Erreur> {
        self.scene.banc.regie.recevoir_export(travail.as_str(), place as u64, image, octets)
    }

    /// Dans l'ordre, sauf le début du fichier, qui n'est juste qu'au dernier envoi.
    pub(super) fn tout_envoyer(&self, travail: &Id, fichier: &[u8], images: u32) {
        let mut brouillon = fichier.to_vec();
        brouillon[..DEBUT].fill(0);
        for (rang, morceau) in brouillon.chunks(MORCEAU).enumerate() {
            let place = rang * MORCEAU;
            let image = (u64::from(images) * place as u64 / fichier.len() as u64) as u32;
            self.envoyer(travail, place, image, &[]).unwrap();
            self.envoyer(travail, place, image, morceau).unwrap();
        }
        self.envoyer(travail, 0, images, &fichier[..DEBUT]).unwrap();
    }

    pub(super) fn finir(&self, travail: &Id, images: u32, panne: Option<&str>) -> Result<Reponse, Erreur> {
        self.scene.banc.agir(json!({ "type": "finir_export", "travail": travail, "images": images, "panne": panne }))
    }

    /// Un export entier, jusqu'à la fin de son travail. `images` : ce que la page envoie vraiment.
    pub(super) fn mener(&self, nom: &str, images: u32) -> EtatTravail {
        let travail = self.exporter(nom).unwrap();
        self.dessiner(&travail, images);
        self.scene.banc.fin(&travail)
    }

    pub(super) fn dessiner(&self, travail: &Id, images: u32) {
        let voulues = self.a_dessiner(travail, false).images;
        self.tout_envoyer(travail, &dessin(images), images);
        self.finir(travail, voulues, None).unwrap();
    }

    pub(super) fn place(&self, relatif: &str) -> PathBuf {
        self.scene.banc.chemin("videos/film").join(relatif)
    }

    /// Tout ce que Régie a posé à côté du film, fini ou non, et ses provisoires.
    pub(super) fn restes(&self) -> Vec<String> {
        let noms = |dossier: PathBuf| fs::read_dir(dossier).into_iter().flatten().map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>();
        let mut restes: Vec<_> = noms(self.place("")).into_iter().filter(|nom| nom != "film.mp4").chain(noms(self.scene.banc.chemin("ordi/exports"))).collect();
        restes.sort();
        restes
    }
}

/// Le film et le montage sont comme avant ; aucune version finale, ni sur le disque, ni dans la fiche.
pub(super) fn rien_n_a_change(atelier: &Atelier, avant: &(Montage, Vec<u8>)) {
    let banc = &atelier.scene.banc;
    assert_eq!((&atelier.scene.montage(), &fs::read(atelier.place("film.mp4")).unwrap()), (&avant.0, &avant.1));
    let fiche = banc.fiche(&atelier.scene.id);
    assert_eq!((atelier.restes(), fiche.fabriques.len(), fiche.pieces.contains_key(&Role::Finale)), (Vec::new(), 0, false));
}

pub(super) fn avant(atelier: &Atelier) -> (Montage, Vec<u8>) {
    (atelier.scene.montage(), fs::read(atelier.place("film.mp4")).unwrap())
}

pub(super) const FINI: EtatTravail = EtatTravail::Fini { adresse: None };
