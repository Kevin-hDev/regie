//! L'empreinte du flux d'image et sa durée, en une seule lecture. C'est elle qui prouve que l'image n'a pas été recompressée.
use super::patience;
use crate::programmes::{executer_en_flux, par_ligne, Echec};
use crate::Programmes;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Regard {
    /// Les paquets tels qu'ils sont rangés : rapide, et sans rien décoder.
    Paquets,
    /// Les images une fois décodées : quand le nouveau fichier range autrement les mêmes images.
    Images,
}

#[derive(Debug, PartialEq)]
pub(super) struct Image {
    pub empreinte: String,
    pub duree_s: f64,
    pub images: u64,
}

/// `duree_s` : une idée de la durée, pour borner l'attente.
pub(super) fn regarder(programmes: &Programmes, chemin: &Path, regard: Regard, duree_s: f64, arret: &AtomicBool) -> Result<Image, Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    commande.arg("-i").arg(chemin).args(["-map", "0:V:0"]);
    commande.args(match regard {
        Regard::Paquets => ["-c", "copy"],
        Regard::Images => ["-fps_mode", "passthrough"],
    });
    commande.args(["-f", "framemd5", "pipe:1"]);
    let mut lecture = Lecture::default();
    executer_en_flux(commande, patience(duree_s), arret, None, &mut par_ligne(|ligne| lecture.ligne(ligne).ok_or(Echec::Refuse)))?;
    lecture.finir().ok_or(Echec::Refuse)
}

#[derive(Default)]
struct Lecture {
    empreinte: Sha256,
    base_s: f64,
    images: u64,
    derniere: i64,
    fin: i64,
}

impl Lecture {
    /// « #tb 0: 1/12800 », puis une ligne par image : flux, dts, pts, durée, taille, empreinte.
    fn ligne(&mut self, ligne: &str) -> Option<()> {
        if let Some(base) = ligne.strip_prefix("#tb 0:") {
            let (haut, bas) = base.trim().split_once('/')?;
            self.base_s = haut.parse::<f64>().ok()? / bas.parse::<f64>().ok()?;
        }
        if ligne.starts_with('#') {
            return Some(());
        }
        let mut champs = ligne.split(',').map(str::trim).skip(2);
        let (pts, duree): (i64, i64) = (champs.next()?.parse().ok()?, champs.next()?.parse().ok()?);
        for champ in champs {
            self.empreinte.update(champ);
            self.empreinte.update([0]);
        }
        self.images += 1;
        self.derniere = self.derniere.max(pts);
        self.fin = self.fin.max(pts.saturating_add(duree));
        Some(())
    }

    fn finir(self) -> Option<Image> {
        // Un fichier qui ne dit pas combien dure sa dernière image : autant que les autres.
        let fin = if self.fin > self.derniere { self.fin as f64 } else { self.derniere as f64 * self.images as f64 / (self.images as f64 - 1.0) };
        let duree_s = fin * self.base_s;
        (self.images > 0 && duree_s.is_finite() && duree_s > 0.0).then(|| Image { empreinte: self.empreinte.finalize().iter().map(|o| format!("{o:02x}")).collect(), duree_s, images: self.images })
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn lire(lignes: &str) -> Option<Image> {
        let mut lecture = Lecture::default();
        lignes.lines().try_for_each(|l| lecture.ligne(l))?;
        lecture.finir()
    }

    #[test]
    fn la_duree_va_jusqu_au_bout_de_la_derniere_image_montree() {
        let entete = "#format: frame checksums\n#tb 0: 1/100\n";
        // Rangées dans l'ordre où elles se décodent, pas dans celui où elles se voient.
        let image = lire(&format!("{entete}0, 0, 0, 4, 90, aa\n0, 4, 12, 4, 50, bb\n0, 8, 4, 4, 20, cc\n0, 12, 8, 4, 20, dd\n")).unwrap();
        assert_eq!((image.duree_s, image.images), (0.16, 4));
        // Les mêmes images à d'autres instants ont la même empreinte ; une image changée, non.
        let empreinte = |lignes: &str| lire(&format!("{entete}{lignes}")).unwrap().empreinte;
        assert_eq!(empreinte("0, 0, 0, 4, 90, aa"), empreinte("0, 7, 7, 3, 90, aa"));
        assert_ne!(empreinte("0, 0, 0, 4, 90, aa"), empreinte("0, 0, 0, 4, 90, ab"));
        assert_eq!(lire(&format!("{entete}0, 0, 0, 0, 9, aa\n0, 4, 4, 0, 9, bb\n")).unwrap().duree_s, 0.08);
        for rien in ["", entete, "0, 0", "0, 0, 0, 4, 90, aa", "#tb 0: 1/0\n0, 0, 0, 4, 90, aa"] {
            assert_eq!(lire(rien), None, "{rien}");
        }
    }
}
