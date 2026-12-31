//! Le montage d'une vidéo, `montages/<vidéo>.json` : ses fichiers, ses plans bout à bout, et ses sons.
//! Les instants s'écrivent en secondes et se calculent en images.
use crate::{Couleurs, Dessus, Genre, Id, Mesures, Mouvement, Partie, Rayon, Repere, SousTitres, Transition, Volume};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const VERSION_MONTAGE: u32 = 2;

/// Un champ inconnu ne le rend pas illisible : une Régie plus récente a pu l'écrire, et il s'ouvre alors en lecture seule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Montage {
    pub version: u32,
    pub video: Id,
    pub revision: u64,
    pub format: FormatMontage,
    /// Le son de la piste Vidéo est coupé.
    #[serde(default)]
    pub plans_muets: bool,
    pub medias: Vec<MediaMontage>,
    /// Bout à bout, dans l'ordre.
    pub plans: Vec<Plan>,
    /// Voix, Musique, Bruitages, puis dans l'ordre où elles ont été créées. Les sons d'une piste vont par `debut_s`.
    pub pistes: Vec<PisteMontage>,
    /// Textes et images par-dessus les plans : le dernier passe devant.
    #[serde(default)]
    pub dessus: Vec<Dessus>,
    #[serde(default)]
    pub sous_titres: SousTitres,
    pub modifie_le: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FormatMontage {
    pub proportions: Proportions,
    pub images_par_s: u32,
    pub fond: Fond,
}

impl FormatMontage {
    /// L'image la plus proche. À mi-chemin, celle d'après, comme `Math.round` de la page : les deux font le même calcul.
    pub fn image_de(&self, instant_s: f64) -> i64 {
        (instant_s * f64::from(self.images_par_s) + 0.5).floor() as i64
    }

    pub fn instant_de(&self, image: i64) -> f64 {
        image as f64 / f64::from(self.images_par_s)
    }
}

/// Largeur : hauteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum Proportions {
    #[serde(rename = "9:16")]
    Vertical,
    #[serde(rename = "4:5")]
    Portrait,
    #[serde(rename = "1:1")]
    Carre,
    #[serde(rename = "16:9")]
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Fond {
    Noir,
    Blanc,
}

/// Un fichier dont le montage se sert, ou que l'utilisateur garde à portée. Écrit par le moteur seul.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MediaMontage {
    /// Pour un son de la bibliothèque, celui de l'élément.
    pub id: Id,
    pub origine: OrigineMedia,
    pub nom: String,
    pub genre: Genre,
    /// Telles qu'on voit l'image, sens appliqué. Une photo a `duree_s` à 0.
    pub mesures: Mesures,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum OrigineMedia {
    Fichier {
        source: Id,
        /// Relatif à la source.
        chemin: String,
        repere: Repere,
    },
    Bibliotheque {},
}

/// Sa place dans le montage ne s'écrit pas : c'est la somme des durées d'avant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Plan {
    pub id: Id,
    pub media: Id,
    /// Dans le média.
    pub debut_s: f64,
    /// Dans le montage : le fichier en donne `duree_s × vitesse`.
    pub duree_s: f64,
    #[serde(default = "normale")]
    pub vitesse: f64,
    #[serde(default = "gardee")]
    pub garder_hauteur: bool,
    pub cadrage: CadragePlan,
    #[serde(default)]
    pub mouvement: Option<Mouvement>,
    #[serde(default)]
    pub couleurs: Couleurs,
    #[serde(default)]
    pub transition: Option<Transition>,
    pub volume: Volume,
    pub fondu_debut_s: f64,
    pub fondu_fin_s: f64,
    pub muet: bool,
    /// Une musique qui baisse sous la voix baisse aussi sous lui.
    pub compte_comme_voix: bool,
}

fn normale() -> f64 {
    1.0
}

fn gardee() -> bool {
    true
}

impl Plan {
    /// Dans le média.
    pub fn fin_s(&self) -> f64 {
        self.debut_s + self.duree_s * self.vitesse
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CadragePlan {
    pub mode: ModeCadrage,
    pub zoom: f64,
    /// En degrés, dans le sens des aiguilles.
    pub rotation: f64,
    /// Écart du centre, en part de la largeur du cadre.
    pub x: f64,
    /// En part de sa hauteur.
    pub y: f64,
    pub opacite: f64,
    pub miroir: bool,
    pub coupe: Coupe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ModeCadrage {
    Remplir,
    ToutMontrer,
}

/// Ce qu'on enlève de chaque bord, en part de l'image d'origine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Coupe {
    pub gauche: f64,
    pub haut: f64,
    pub droite: f64,
    pub bas: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PisteMontage {
    pub id: Id,
    /// Jamais `image`.
    pub sorte: Rayon,
    pub coupee: bool,
    /// Leur `morceau` est l'identifiant d'un média du montage.
    pub parties: Vec<Partie>,
}

impl Montage {
    pub fn media(&self, id: &Id) -> Option<&MediaMontage> {
        self.medias.iter().find(|m| m.id == *id)
    }

    pub fn sons(&self) -> impl Iterator<Item = &Partie> {
        self.pistes.iter().flat_map(|p| &p.parties)
    }

    /// Ce qu'il reste du fichier d'un son après son départ, étiré par sa vitesse.
    pub fn reste_s(&self, son: &Partie) -> f64 {
        self.media(&son.morceau).map_or(0.0, |m| (m.mesures.duree_s - son.depart_s) / son.vitesse).max(0.0)
    }

    pub fn fin_des_plans_s(&self) -> f64 {
        self.format.instant_de(self.plans.iter().map(|p| self.format.image_de(p.duree_s)).sum())
    }

    /// Sans plan, voix ni bruitage à accompagner. Un texte posé sur une musique ne la coupe pas.
    pub fn musique_seule(&self) -> bool {
        self.plans.is_empty() && self.pistes.iter().all(|p| p.sorte == Rayon::Musique || p.parties.is_empty())
    }

    /// La fin du dernier plan, de la voix, des bruitages, des textes ou des images : poser une image ne raccourcit jamais ce qui
    /// était là. La musique accompagne : elle s'arrête avec le reste, et ne compte que quand elle est seule.
    pub fn duree_s(&self) -> f64 {
        let sons = |musique: bool| {
            let pistes = self.pistes.iter().filter(move |p| (p.sorte == Rayon::Musique) == musique);
            pistes.flat_map(|p| &p.parties).map(|s| s.debut_s + s.duree_s.unwrap_or(f64::INFINITY).min(self.reste_s(s)))
        };
        let plans = self.fin_des_plans_s();
        let reste = sons(false).chain(self.dessus.iter().map(|d| d.debut_s + d.duree_s)).fold(plans, f64::max);
        let fin_s = if self.musique_seule() { sons(true).fold(reste, f64::max) } else { reste };
        // Un son qui déborde des plans de moins d'une image n'en ajoute pas une, qui serait noire.
        if plans > 0.0 && fin_s - plans < 1.0 / f64::from(self.format.images_par_s) - 1e-6 {
            return plans;
        }
        // Un nombre entier d'images, sans couper le bout d'un son. La marge rattrape les traces de calcul.
        self.format.instant_de((fin_s * f64::from(self.format.images_par_s) - 1e-6).ceil() as i64)
    }
}
