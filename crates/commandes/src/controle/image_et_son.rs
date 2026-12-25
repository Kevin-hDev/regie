//! Ce que la mesure de l'image et du son dit : le volume, les passages figés, et la forme de la couverture.
use super::destination::Cible;
use super::faits::{Couverture, Faits};
use super::{dixieme, memes_proportions, Trouve, A_PEINE};
use crate::medias::a_une_image;
use regie_formats::{Constat, EtatFichier, Passage, PassageVu, Taille, FIGE_DEPART_S};

/// Un passage est le même si ses deux bouts sont à moins de cela : une nouvelle version le décale à peine.
const VOULU_PRES_S: f64 = 0.25;
const CARREE: Taille = Taille { largeur: 1080, hauteur: 1080 };

pub(super) fn volume(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let Some(analyse) = faits.vu.faite.as_ref().filter(|_| !faits.a_poser()) else { return vec![(None, Constat::PasMesure)] };
    let Some(son) = analyse.son else { return vec![(None, Constat::SansSon)] };
    let regle = cible.compte.map(|c| c.son).unwrap_or_default();
    let (lufs, crete_db) = (dixieme(son.lufs), dixieme(son.crete_db));
    let niveau = ((lufs - regle.lufs).abs() > regle.ecart + A_PEINE).then_some(Constat::Niveau { lufs, voulu: regle.lufs, ecart: regle.ecart });
    let crete = (crete_db > regle.crete_max_db + A_PEINE).then_some(Constat::Crete { crete_db, max_db: regle.crete_max_db });
    [niveau, crete].into_iter().flatten().map(|constat| (None, constat)).collect()
}

fn duree(passage: &Passage) -> f64 {
    passage.fin_s - passage.debut_s
}

pub(super) fn le_meme(a: &Passage, b: &Passage) -> bool {
    (a.debut_s - b.debut_s).abs() < VOULU_PRES_S && (a.fin_s - b.fin_s).abs() < VOULU_PRES_S
}

fn voulu(faits: &Faits<'_>, passage: &Passage) -> bool {
    faits.fiche.controle.voulus.iter().any(|v| le_meme(v, passage))
}

/// `des_s` : la plus exigeante des erreurs à ne plus refaire.
pub(super) fn figes(faits: &Faits<'_>, des_s: f64) -> Vec<Trouve> {
    let Some(analyse) = &faits.vu.faite else { return vec![(None, Constat::PasMesure)] };
    let trop_longs = analyse.figes.iter().filter(|p| duree(p) >= des_s - A_PEINE && !voulu(faits, p));
    trop_longs.map(|p| (None, Constat::Fige { debut_s: p.debut_s, fin_s: p.fin_s })).collect()
}

/// Ceux que la règle du temps marque, d'après le seuil du compte.
pub(super) fn a_marquer(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<PassageVu> {
    let Some(seuil_s) = cible.compte.map_or(Some(FIGE_DEPART_S), |c| c.fige_s) else { return Vec::new() };
    let figes = faits.vu.faite.iter().flat_map(|a| &a.figes).filter(|p| duree(p) >= seuil_s - A_PEINE);
    figes.map(|p| PassageVu { debut_s: p.debut_s, fin_s: p.fin_s, voulu: voulu(faits, p) }).collect()
}

/// ponytail: la taille d'avant l'étiquette « à tourner » d'une photo de téléphone : couchée, elle se signale à tort et s'écarte à la
/// main. Une couverture fabriquée ici n'a jamais cette étiquette. Lire l'EXIF le jour où cela gêne.
pub(super) fn couverture(faits: &Faits<'_>) -> Vec<Trouve> {
    let constat = match (&faits.couverture, &faits.vu.mesures) {
        (Couverture::Absente, _) => Constat::SansCouverture,
        // Sans vidéo, il n'y a rien à qui la comparer : c'est le fichier qu'il faut régler.
        _ if faits.vu.fichier != EtatFichier::Present => return Vec::new(),
        (Couverture::Illisible, _) | (_, None) => Constat::PasMesure,
        (&Couverture::Taille(largeur, hauteur), Some(mesures)) => {
            let voulue = match (mesures.largeur, mesures.hauteur) {
                (Some(largeur), Some(hauteur)) => Taille { largeur, hauteur },
                _ if a_une_image(mesures) => return vec![(None, Constat::PasMesure)],
                _ => CARREE,
            };
            if memes_proportions((largeur, hauteur), voulue) {
                return Vec::new();
            }
            Constat::FormeCouverture { largeur, hauteur, voulue }
        }
    };
    vec![(None, constat)]
}
