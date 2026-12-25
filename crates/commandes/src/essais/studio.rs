//! Un petit studio pour les essais de la pose : de vrais sons fabriqués, posés, puis réécoutés échantillon par échantillon.
use super::plateau::programmes;
use super::*;
use crate::fabriques::EnCours;
use crate::pose::{poser, Demande, Morceau, Posee};
use crate::travaux::Suivi;
use regie_formats::{GenreTravail, Partie, Piste, Volume};
use std::collections::BTreeMap;
use std::process::{Command, Stdio};

pub(super) const F: f64 = 48_000.0;

pub(super) struct Studio {
    pub banc: Banc,
    pub programmes: Programmes,
    morceaux: BTreeMap<Id, Morceau>,
}

impl Studio {
    pub(super) fn nouveau() -> Self {
        let banc = Banc::nu();
        for dossier in ["videos", "provisoires"] {
            fs::create_dir(banc.chemin(dossier)).unwrap();
        }
        Self { banc, programmes: programmes(), morceaux: BTreeMap::new() }
    }

    /// `arguments` : ceux de FFmpeg, séparés par des espaces.
    pub(super) fn fabriquer(&self, nom: &str, arguments: &str) -> PathBuf {
        let sortie = self.banc.chemin("videos").join(nom);
        let fait = Command::new("/opt/homebrew/bin/ffmpeg").args(["-v", "error", "-nostdin", "-y"]).args(arguments.split_whitespace()).arg(&sortie).stdin(Stdio::null()).status().unwrap();
        assert!(fait.success(), "{arguments}");
        sortie
    }

    /// Une vidéo de `duree` secondes, dont la voix est le filtre `voix`.
    pub(super) fn video(&self, nom: &str, duree: f64, voix: &str) -> PathBuf {
        self.fabriquer(nom, &format!("-f lavfi -i testsrc2=s=160x90:r=25:d={duree} -f lavfi -i {voix},atrim=end={duree} -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a pcm_s16le -f mov"))
    }

    /// Un morceau de la bibliothèque, connu sous son nom de fichier.
    pub(super) fn morceau(&mut self, nom: &str, son: &str) -> Id {
        let chemin = self.fabriquer(&format!("{nom}.wav"), &format!("-f lavfi -i {son} -c:a pcm_f32le"));
        self.connaitre(nom, chemin)
    }

    pub(super) fn connaitre(&mut self, nom: &str, chemin: PathBuf) -> Id {
        let id = Id::try_from(nom.to_owned()).unwrap();
        self.morceaux.insert(id.clone(), Morceau { titre: format!("Titre {nom}"), chemin });
        id
    }

    pub(super) fn poser(&self, depart: &Path, pistes: &[Piste]) -> Result<(Posee, PathBuf), Erreur> {
        self.poser_en_suivant(depart, pistes, |_| {})
    }

    pub(super) fn poser_en_suivant(&self, depart: &Path, pistes: &[Piste], pendant: impl FnOnce(&Suivi<'_>)) -> Result<(Posee, PathBuf), Erreur> {
        let provisoires = self.banc.chemin("provisoires");
        self.banc.regie.travaux.sur_place(GenreTravail::PoserMusique, |suivi| {
            pendant(suivi);
            let sortie = EnCours::nouveau(&self.banc.chemin("videos")).unwrap();
            let posee = poser(&self.programmes, &Demande { depart, pistes, morceaux: &self.morceaux, provisoires: &provisoires, sortie: sortie.chemin() }, suivi)?;
            let garde = self.banc.chemin(&format!("{}.mp4", nouvel_id()));
            fs::rename(sortie.chemin(), &garde).unwrap();
            Ok((posee, garde))
        })
    }

    /// Ce que la pose aurait laissé derrière elle.
    pub(super) fn restes(&self) -> Vec<String> {
        let noms = |dossier: &str| fs::read_dir(self.banc.chemin(dossier)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>();
        noms("provisoires").into_iter().chain(noms("videos").into_iter().filter(|n| n.starts_with('.'))).collect()
    }

    /// Rien n'est posé, la phrase est la bonne, et rien ne reste.
    pub(super) fn refuse(&self, depart: &Path, pistes: &[Piste], phrase: &str) {
        let refus = self.poser(depart, pistes).map(|_| ()).unwrap_err();
        assert_eq!(refus.message, phrase);
        assert_eq!(self.restes(), Vec::<String>::new());
    }
}

/// Un morceau entier, à 0 dB, sans fondu ni changement de vitesse.
pub(super) fn partie(morceau: &Id, debut_s: f64) -> Partie {
    Partie { id: nouvel_id(), morceau: morceau.clone(), debut_s, depart_s: 0.0, duree_s: None, vitesse: 1.0, garder_hauteur: true, volume: Volume::Constant(0.0), fondu_debut_s: 0.0, fondu_fin_s: 0.0 }
}

pub(super) fn piste(parties: Vec<Partie>) -> Piste {
    Piste { id: nouvel_id(), coupee: false, parties }
}

/// Le premier son d'un fichier : la voie de gauche, à 48 000 Hz.
pub(super) fn ecouter(chemin: &Path) -> Vec<f32> {
    let lu = Command::new("/opt/homebrew/bin/ffmpeg").args(["-v", "error", "-nostdin", "-i"]).arg(chemin).args(["-map", "0:a:0", "-af", "pan=mono|c0=c0", "-ar", "48000", "-f", "f32le", "-"]).output().unwrap();
    assert!(lu.status.success());
    lu.stdout.as_chunks().0.iter().map(|o| f32::from_le_bytes(*o)).collect()
}

/// L'amplitude d'une note entre deux instants (Goertzel) : ce qu'il y a de cette fréquence, et rien d'autre.
pub(super) fn note(son: &[f32], frequence: f64, de_s: f64, a_s: f64) -> f64 {
    let extrait = &son[(de_s * F) as usize..(a_s * F) as usize];
    let pas = std::f64::consts::TAU * frequence / F;
    let (c, s) = extrait.iter().enumerate().fold((0.0, 0.0), |(c, s), (i, x)| {
        // Une fenêtre douce : sans elle, une note voisine déborde sur celle qu'on mesure.
        let poids = 1.0 - (std::f64::consts::TAU * i as f64 / extrait.len() as f64).cos();
        (c + poids * f64::from(*x) * (pas * i as f64).cos(), s + poids * f64::from(*x) * (pas * i as f64).sin())
    });
    2.0 * c.hypot(s) / extrait.len() as f64
}

pub(super) fn db(rapport: f64) -> f64 {
    20.0 * rapport.log10()
}

/// La fréquence la plus présente entre deux bornes, au demi-hertz près.
pub(super) fn frequence(son: &[f32], bornes: (f64, f64), de_s: f64, a_s: f64) -> f64 {
    let essais = (0..=((bornes.1 - bornes.0) * 2.0) as usize).map(|i| bornes.0 + i as f64 / 2.0);
    essais.map(|f| (f, note(son, f, de_s, a_s))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

/// L'instant du plus fort échantillon.
pub(super) fn instant_du_pic(son: &[f32]) -> f64 {
    son.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0 as f64 / F
}
