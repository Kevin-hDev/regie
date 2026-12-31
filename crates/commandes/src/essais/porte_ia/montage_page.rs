//! La page jouée par les essais du montage : ce qu'une IA demande, et ce que la page dessine et envoie.
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::plateau::{fabriquer, programmes};
use crate::historique::{inscrire, Changement, Entree};
use regie_formats::bornes::{ENVOI_OCTETS, IMAGES_BANDE_PX};
use regie_formats::{EtatTravail, ExportEnCours, GenreTravail, Travail};

pub(super) fn porte() -> Porte {
    Porte::ouverte(Banc::avec(programmes()))
}

impl Porte {
    /// Créée par l'IA, avec son montage et deux fichiers qu'elle a rangés dans son dossier.
    pub(super) fn montee(&self) -> Id {
        let video: Id = serde_json::from_value(self.lire(json!({ "type": "creer_video", "titre": "Les semis" }))["video"].clone()).unwrap();
        self.une(json!({ "type": "monter", "video": video })).unwrap();
        let dossier = PathBuf::from(self.lire(json!({ "type": "lire_dossier", "video": video }))["dossier"].as_str().unwrap());
        fabriquer(&dossier.join("semis.mp4"), "-f lavfi -i testsrc2=s=180x320:r=30:d=4 -f lavfi -i sine=d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -shortest");
        fabriquer(&dossier.join("air.wav"), "-f lavfi -i sine=f=300:d=6");
        self.ajouter(&video, &[dossier.join("semis.mp4"), dossier.join("air.wav")], 0.0);
        video
    }

    pub(super) fn ajouter(&self, video: &Id, chemins: &[PathBuf], a_s: f64) {
        let ajouts: Vec<Value> = chemins.iter().map(|c| json!({ "type": "lieu", "lieu": c })).collect();
        let travail = self.une(json!({ "type": "ajouter_au_montage", "video": video, "ajouts": ajouts, "copier": true, "a_s": a_s, "remplace": null })).unwrap();
        let fin = self.fin(&serde_json::from_value(travail["id"].clone()).unwrap());
        assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
    }

    pub(super) fn fin(&self, travail: &Id) -> EtatTravail {
        attendre("la fin du travail", || self.travaux().into_iter().find(|t| t.id == *travail).map(|t| t.etat).filter(|e| !matches!(e, EtatTravail::EnAttente | EtatTravail::EnCours { .. })))
    }

    pub(super) fn travaux(&self) -> Vec<Travail> {
        let Reponse::Travaux(travaux) = self.ok(json!({ "type": "travaux" })) else { unreachable!() };
        travaux
    }

    pub(super) fn dessins(&self) -> Vec<Travail> {
        self.travaux().into_iter().filter(|t| t.genre == GenreTravail::ImagesMontage).collect()
    }

    pub(super) fn montage(&self, video: &Id) -> Value {
        self.lire(json!({ "type": "lire_montage", "video": video }))
    }

    pub(super) fn changer(&self, video: &Id, revision: u64, geste: &str, changement: Value) -> Result<Value, String> {
        self.une(json!({ "type": "changer_montage", "video": video, "revision": revision, "geste": geste, "aimant": true, "changements": [changement] }))
    }

    /// Ce que la page reçoit, dès que Régie attend ses images.
    pub(super) fn commencer(&self, genre: GenreTravail) -> (Id, ExportEnCours) {
        attendre("le tour de la page", || {
            let travail = self.travaux().into_iter().find(|t| t.genre == genre && matches!(t.etat, EtatTravail::EnCours { .. } | EtatTravail::EnAttente))?.id;
            match self.agir(json!({ "type": "commencer_export", "travail": travail, "secours": false })) {
                Ok(Reponse::CommencerExport(voulu)) => Some((travail, *voulu)),
                _ => None,
            }
        })
    }

    pub(super) fn envoyer(&self, travail: &Id, octets: &[u8], images: u32) {
        for (rang, morceau) in octets.chunks(ENVOI_OCTETS).enumerate() {
            self.regie.recevoir_export(travail.as_str(), (rang * ENVOI_OCTETS) as u64, images, morceau).unwrap();
        }
    }

    pub(super) fn finir(&self, travail: &Id, images: u32) {
        self.ok(json!({ "type": "finir_export", "travail": travail, "images": images, "panne": null }));
    }

    /// La page dessine ce qu'on attend d'elle, et rend les instants demandés.
    pub(super) fn jouer(&self, genre: GenreTravail) -> ExportEnCours {
        let (travail, voulu) = self.commencer(genre);
        self.envoyer(&travail, &dessin(&voulu), voulu.images);
        self.finir(&travail, voulu.images);
        voulu
    }

    /// `voir_montage` pendant que la page dessine.
    pub(super) fn voir(&self, video: &Id, instants: &[f64]) -> Value {
        std::thread::scope(|fils| {
            let page = fils.spawn(|| self.jouer(GenreTravail::ImagesMontage));
            // Sur une machine lente, l'image arrive après l'attente : comme une IA, on la redemande.
            let demander = || self.demander(voir(video, instants));
            let rendu = (0..20).map(|_| demander()).find(|lu| !lu.as_ref().is_err_and(|refus| refus.contains("n'est pas prête")));
            page.join().unwrap();
            rendu.unwrap().unwrap()
        })
    }
}

pub(super) fn voir(video: &Id, instants: &[f64]) -> Value {
    json!({ "type": "voir_montage", "video": video, "instants": instants })
}

pub(super) fn exporter(video: &Id) -> Value {
    json!({ "type": "exporter_montage", "video": video, "nom": "semis", "taille": "720p", "images_par_s": 30, "qualite": "legere" })
}

/// Ce que la page enverrait : une planche en une ligne, ou la vidéo.
pub(super) fn dessin(voulu: &ExportEnCours) -> Vec<u8> {
    let dossier = tempfile::tempdir().unwrap();
    let (l, h, n) = (voulu.largeur, voulu.hauteur, voulu.images);
    let sortie = match &voulu.instants {
        Some(_) => {
            let sortie = dossier.path().join("image.jpg");
            let taille = if n == 1 { (l, h) } else { (n * (l + IMAGES_BANDE_PX) - IMAGES_BANDE_PX, h + IMAGES_BANDE_PX) };
            fabriquer(&sortie, &format!("-f lavfi -i testsrc2=s={}x{} -frames:v 1", taille.0, taille.1));
            sortie
        }
        None => {
            let sortie = dossier.path().join("film.mp4");
            fabriquer(&sortie, &format!("-f lavfi -i testsrc2=s={l}x{h}:r={} -frames:v {n} -c:v libx264 -preset ultrafast -pix_fmt yuv420p", voulu.images_par_s));
            sortie
        }
    };
    fs::read(sortie).unwrap()
}

/// Ce que seul le moteur sait écrire d'un coup.
pub(super) fn ecrire(porte: &Porte, video: &Id, changer: impl FnOnce(&mut Value)) {
    let mut etat = porte.regie.etat().unwrap();
    let atelier = etat.atelier(&porte.regie.lieux.donnees).unwrap();
    let mut montage = serde_json::to_value(crate::montages::modifiables(&atelier.racine, video).unwrap().unwrap()).unwrap();
    changer(&mut montage);
    let montage = serde_json::from_value(montage).unwrap();
    inscrire(atelier, Entree::nouvelle("Montage d'essai", Some(video.clone()), Vec::new()), vec![Changement::Montage(video.clone(), Some(Box::new(montage)))]).unwrap();
}

/// La page envoie ce que `envoi` envoie, et la demande en attente doit le refuser.
pub(super) fn refuser_le_dessin(porte: &Porte, video: &Id, envoi: impl FnOnce(&Id) + Send) {
    std::thread::scope(|fils| {
        let page = fils.spawn(|| {
            let (travail, _) = porte.commencer(GenreTravail::ImagesMontage);
            envoi(&travail);
            porte.finir(&travail, 1);
        });
        let refus = porte.refus(voir(video, &[1.0]));
        assert!(refus.contains("n'a pas pu être dessinée"), "{refus}");
        page.join().unwrap();
    });
}
