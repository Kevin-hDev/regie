//! Le montage d'une vidéo, de la première action au redémarrage.
mod ajouter;
mod ajouter_pannes;
#[cfg(unix)]
mod bout_en_bout;
mod calcul;
mod changer;
mod connus;
mod connus_ailleurs;
mod coupures;
mod dupliquer;
mod livres;
#[cfg(unix)]
mod entendre;
#[cfg(unix)]
mod entendre_pendant;
#[cfg(unix)]
mod export_coupures;
mod export_dossier;
mod export_dossier_projet;
mod export_fini;
mod export_page;
mod export_pannes;
mod export_recevoir;
mod export_son;
mod export_son_seul;
mod export_srt;
mod forger;
mod images;
mod monter;
mod nommer;
#[cfg(unix)]
mod paroles;
mod premier_format;
mod preparer;
mod prise;
mod prise_pannes;
mod reprendre;
mod retrouver;
mod sons;
mod sortir;
mod sons_d_abord;
mod sous_titres;
mod voix;

use super::bibliotheque::changer as changer_l_element;
use super::creer_video::{creee, demande};
use super::musique::{avec, partie};
use super::*;
use crate::montages::modifiables;
use regie_formats::{Genre, MediaMontage, Mesures, Montage, MontageChange, MontageLu, MontageVu, OrigineMedia, Rayon, Repere};

struct Scene {
    banc: Banc,
    id: Id,
}

fn mesures(duree_s: f64) -> Mesures {
    Mesures { duree_s, largeur: Some(1080), hauteur: Some(1920), images_par_s: Some(30.0), codec_video: Some("h264".into()), codec_son: Some("aac".into()) }
}

fn plan(id: &str, debut_s: f64, duree_s: f64) -> Value {
    json!({ "id": id, "media": "film", "debut_s": debut_s, "duree_s": duree_s, "volume": 0.0, "fondu_debut_s": 0.0, "fondu_fin_s": 0.0, "muet": false, "compte_comme_voix": true,
        "cadrage": { "mode": "remplir", "zoom": 1.0, "rotation": 0.0, "x": 0.0, "y": 0.0, "opacite": 1.0, "miroir": false, "coupe": { "gauche": 0.0, "haut": 0.0, "droite": 0.0, "bas": 0.0 } } })
}

fn poser_plan(id: &str, debut_s: f64, duree_s: f64) -> Value {
    json!({ "quoi": "poser_plan", "plan": plan(id, debut_s, duree_s), "rang": null })
}

fn poser_piste(id: &str, sorte: &str) -> Value {
    json!({ "quoi": "poser_piste", "id": id, "sorte": sorte, "coupee": false })
}

fn poser_son(piste: &str, id: &str, morceau: &str, debut_s: f64) -> Value {
    json!({ "quoi": "poser_son", "piste": piste, "son": avec(partie(id, morceau), json!({ "debut_s": debut_s })) })
}

/// Un son de la bibliothèque, mesuré.
fn ranger_un_son(banc: &Banc, id: &str, rayon: Rayon, duree_s: f64) {
    changer_l_element(banc, id, |e| (e.rayon, e.titre, e.mesures) = (rayon, format!("Titre {id}"), Some(mesures(duree_s)))).unwrap();
}

impl Scene {
    /// Une vidéo née avec son montage, vide.
    fn nue() -> Self {
        let banc = Banc::sans_source();
        let id = creee(banc.ok(avec(demande(&banc, "Les semis"), json!({ "montage": true })))).video;
        Self { banc, id }
    }

    /// Avec un film d'une minute à portée, et deux sons dans la bibliothèque : « air », une minute, et « pas », une seconde.
    fn garnie() -> Self {
        let scene = Self::nue();
        ranger_un_son(&scene.banc, "air", Rayon::Musique, 60.0);
        ranger_un_son(&scene.banc, "pas", Rayon::Bruitage, 1.0);
        let source = scene.banc.sources().remove(0).id;
        let origine = OrigineMedia::Fichier { source, chemin: "Les semis/3 Clips/semis.mp4".into(), repere: Repere { octets: 4, bouts: "a".into() } };
        let film = MediaMontage { id: Id::try_from("film".to_owned()).unwrap(), origine, nom: "semis.mp4".into(), genre: Genre::Video, mesures: mesures(60.0) };
        scene.poser_sans_page(|montage| montage.medias.push(film)).unwrap();
        scene
    }

    /// Deux plans, de 4 et 6 secondes, et une musique.
    fn montee() -> Self {
        let scene = Self::garnie();
        scene.changer("ajouter", json!([poser_plan("a", 0.0, 4.0), poser_plan("b", 10.0, 6.0), poser_piste("p", "musique"), poser_son("p", "m", "air", 0.0)])).unwrap();
        scene
    }

    /// Ce que seul le moteur sait écrire, par le même chemin que lui.
    fn poser_sans_page(&self, changer: impl FnOnce(&mut Montage)) -> Result<(), Erreur> {
        let mut etat = self.banc.regie.etat().unwrap();
        let atelier = etat.atelier(&self.banc.regie.lieux.donnees).unwrap();
        let mut montage = modifiables(&atelier.racine, &self.id).unwrap().unwrap();
        changer(&mut montage);
        inscrire(atelier, Entree::nouvelle("Fichier ajouté", Some(self.id.clone()), Vec::new()), vec![Changement::Montage(self.id.clone(), Some(Box::new(montage)))]).map(drop)
    }

    fn lire(&self) -> MontageLu {
        lire(&self.banc, &self.id)
    }

    fn vu(&self) -> MontageVu {
        vu(&self.banc, &self.id)
    }

    fn montage(&self) -> Montage {
        self.vu().montage
    }

    fn changer(&self, geste: &str, changements: Value) -> Result<MontageChange, Erreur> {
        self.a_la_revision(self.montage().revision, geste, changements)
    }

    fn a_la_revision(&self, revision: u64, geste: &str, changements: Value) -> Result<MontageChange, Erreur> {
        match self.banc.agir(json!({ "type": "changer_montage", "video": self.id, "revision": revision, "geste": geste, "aimant": true, "changements": changements }))? {
            Reponse::ChangerMontage(change) => Ok(change),
            autre => unreachable!("{autre:?}"),
        }
    }

    fn fichier(&self) -> PathBuf {
        fichier(&self.banc, &self.id)
    }

    fn octets(&self) -> Vec<u8> {
        fs::read(self.fichier()).unwrap()
    }

    /// Refusé avec ce code et cette phrase, sans que rien n'ait bougé dans le dossier de Régie.
    fn refuse(&self, demande: Value, code: regie_formats::CodeErreur, phrase: &str) {
        let avant = self.banc.photo("Regie");
        let refus = self.banc.agir(demande.clone()).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (code, phrase), "{demande}");
        assert_eq!(self.banc.photo("Regie"), avant, "{demande}");
    }

    fn demande(&self, geste: &str, changements: Value) -> Value {
        json!({ "type": "changer_montage", "video": self.id, "revision": self.montage().revision, "geste": geste, "aimant": true, "changements": changements })
    }
}

fn lire(banc: &Banc, id: &Id) -> MontageLu {
    let Reponse::LireMontage(lu) = banc.ok(json!({ "type": "lire_montage", "video": id })) else { unreachable!() };
    lu
}

fn vu(banc: &Banc, id: &Id) -> MontageVu {
    let MontageLu::Ouvert { vu } = lire(banc, id) else { unreachable!("pas ouvert") };
    *vu
}

fn fichier(banc: &Banc, id: &Id) -> PathBuf {
    banc.chemin(&format!("Regie/Données de Régie/montages/{id}.json"))
}

/// Sans ce qui change à chaque écriture.
fn nu(montage: Montage) -> Montage {
    Montage { revision: 0, modifie_le: String::new(), ..montage }
}

fn plans(montage: &Montage) -> Vec<(&str, f64)> {
    montage.plans.iter().map(|p| (p.id.as_str(), p.duree_s)).collect()
}
