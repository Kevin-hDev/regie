//! Le contrôle, sur de vraies vidéos fabriquées ici : une saine, qui est prête, et les mêmes avec un défaut chacune.
mod annulation;
mod decisions;
mod destination;
mod exemple;
mod fautives;
mod lecons;
#[cfg(unix)]
mod mesure;
mod planche;
mod prete;

use super::fabrique::attendre;
use super::plateau::{fabriquer, programmes};
use super::*;
use regie_formats::{Compte, CompteType, Constat, Controle, EtatAnalyse, EtatPoint, Modele, PointControle, Reseau, Sujet};
use std::sync::OnceLock;

/// La couleur de toute l'image tourne sans arrêt : rien n'y est figé, et le fichier ne pèse presque rien.
const IMAGE: &str = "-f lavfi -i color=red:s=1080x1920:r=5:d=4,hue=h=90*t";
const SON: &str = "-f lavfi -i sine=f=440:r=48000:d=4,volume=8dB";
const VERS: &str = "-c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac";

/// `sain.mp4` convient à TikTok et à Instagram. Les autres lui ressemblent, sauf pour ce que dit leur nom.
fn films() -> &'static Path {
    static FILMS: OnceLock<TempDir> = OnceLock::new();
    FILMS.get_or_init(|| {
        let dossier = tempfile::tempdir().unwrap();
        let faire = |nom: &str, arguments: &str| fabriquer(&dossier.path().join(nom), arguments);
        let sain = format!("-i {}", dossier.path().join("sain.mp4").display());
        faire("sain.mp4", &format!("{IMAGE} {SON} {VERS}"));
        faire("petit.mp4", &format!("{sain} -vf scale=720:1280 {VERS} -c:a copy"));
        faire("mpeg4.mp4", &format!("{sain} -c:v mpeg4 -c:a copy"));
        faire("mp3.mp4", &format!("{sain} -c:v copy -c:a libmp3lame"));
        faire("court.mp4", &format!("{sain} -t 2 {VERS}"));
        faire("sans-son.mp4", &format!("{sain} -an -c:v copy"));
        faire("muet.mp4", &format!("{IMAGE} -f lavfi -i anullsrc=r=48000:cl=stereo:d=4 {VERS}"));
        faire("faible.mp4", &format!("{IMAGE} -f lavfi -i sine=f=440:r=48000:d=4 {VERS}"));
        faire("pointu.mp4", &format!("{IMAGE} -f lavfi -i aevalsrc=0.28*sin(880*PI*t)+0.68*lt(mod(t\\,1)\\,0.001):s=48000:d=4 {VERS}"));
        // Un petit carré glisse deux secondes, puis s'arrête : tant qu'il bouge, l'image n'est pas figée.
        faire("fige.mp4", &format!("-f lavfi -i color=gray:s=1080x1920:r=5:d=4[fond];color=white:s=60x60:r=5:d=4[carre];[fond][carre]overlay=x=20*min(t\\,2):y=900 {SON} {VERS}"));
        faire("son.m4a", &format!("{SON} -c:a aac"));
        faire("couverture.jpg", "-f lavfi -i color=red:s=108x192 -frames:v 1");
        faire("carree.jpg", "-f lavfi -i color=red:s=64x64 -frames:v 1");
        dossier
    }).path()
}

fn film(nom: &str) -> Vec<u8> {
    fs::read(films().join(nom)).unwrap()
}

fn compte(id: &str, reseaux: &[Reseau]) -> Compte {
    let modele = CompteType::de(Modele::VideoCourte);
    let gardes = modele.reseaux.into_iter().filter(|(r, _)| reseaux.contains(r)).collect();
    Compte { id: Id::try_from(id.to_owned()).unwrap(), nom: format!("Compte {id}"), reseaux: gardes, autre: String::new(), son: modele.son, fige_s: modele.fige_s }
}

/// La vidéo « lac », en cours, à qui il ne manque que d'être mesurée et regardée.
fn finie(programmes: Programmes, nom: &str) -> (Banc, Id) {
    let banc = Banc::avec(programmes);
    let extension = nom.rsplit_once('.').unwrap().1;
    banc.poser(&format!("clips/lac/lac.{extension}"), film(nom), 1);
    banc.poser("clips/lac/couverture.jpg", film("couverture.jpg"), 1);
    banc.poser("clips/lac/legende.txt", "Le lac au matin", 1);
    banc.ajouter("clips", "dossier");
    let id = banc.vue("lac").id;
    banc.comptes(&[compte("a", &[Reseau::Tiktok, Reseau::Instagram])]);
    banc.decider(&id, "sans", &[]).unwrap();
    banc.classer(&id, "finition");
    (banc, id)
}

fn sujet(nom: &str) -> Value {
    json!({ "type": nom })
}

impl Banc {
    fn comptes(&self, comptes: &[Compte]) {
        self.ok(json!({ "type": "changer_comptes", "comptes": comptes }));
    }

    fn classer(&self, id: &Id, etape: &str) {
        self.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "en_cours", "liste": "video-courte", "etape": etape } }));
    }

    fn juger(&self, id: &Id, sujet: &Value, verdict: Option<&str>, raison: Option<&str>) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "juger", "video": id, "sujet": sujet, "verdict": verdict, "raison": raison }))
    }

    /// Une erreur à ne plus refaire. Rend son identifiant.
    fn lecon(&self, verification: Value) -> Id {
        self.ok(json!({ "type": "ecrire_lecon", "lecon": null, "consigne": { "phrase": "Une erreur", "verification": verification } }));
        crate::atelier::lire_fiche_atelier(&self.chemin("Regie")).unwrap().lecons.pop().unwrap().id
    }

    /// Une autre version. Changé pendant que Régie en tire l'affiche, un fichier est « en cours d'écriture » un instant.
    fn remplacer(&self, contenu: impl AsRef<[u8]>, minute: u64) {
        self.au_calme();
        self.poser("clips/lac/lac.mp4", contenu, minute);
    }

    /// Ouvre la vidéo, ce qui lance sa mesure, et attend qu'elle soit finie.
    fn mesuree(&self) -> Controle {
        attendre("la mesure", || self.detail("lac").controle.filter(|c| c.analyse != EtatAnalyse::EnCours))
    }

    /// Mesurée, et les zones regardées.
    fn regardee(&self, id: &Id) -> Controle {
        if self.mesuree().points.iter().any(|p| p.sujet == Sujet::Zones && p.etat != EtatPoint::Bon) {
            self.juger(id, &sujet("zones"), Some("bon"), None).unwrap();
        }
        self.mesuree()
    }
}

fn point(controle: &Controle, sujet: &Sujet) -> PointControle {
    controle.points.iter().find(|p| p.sujet == *sujet).cloned().unwrap_or_else(|| unreachable!("{sujet:?} n'est pas dans {controle:?}"))
}

/// Ce qui n'est ni bon ni écarté.
fn restent(controle: &Controle) -> Vec<(Sujet, Vec<Constat>)> {
    let restent: Vec<_> = controle.points.iter().filter(|p| !matches!(p.etat, EtatPoint::Bon | EtatPoint::Ecarte)).map(|p| (p.sujet.clone(), p.constats.clone())).collect();
    assert_eq!(restent.len() as u32, controle.restent);
    restent
}
