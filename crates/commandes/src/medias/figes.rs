//! Les images arrêtées : ce que FFmpeg compare, et les passages que Régie en tire.
use regie_formats::bornes::{FIGES_MAX, FIGE_MIN_S};
use regie_formats::Passage;

/// L'image se regarde à cette cadence, une demi-seconde à la fois : l'image complète qu'un export remet régulièrement n'y pèse pas.
const PAR_SECONDE: u64 = 30;
const FENETRE: u64 = 15;
/// Le plus petit passage qui se voit est une fenêtre.
const _: () = assert!(FENETRE as f64 / PAR_SECONDE as f64 <= FIGE_MIN_S);
/// Sur 255 : ce qu'un point peut varier dans une fenêtre sans que l'image bouge. Mesuré : 15 au plus pour un export, 42 au moins pour un petit objet qui bouge.
const BRUIT: f64 = 16.0;
/// La lumière et les deux couleurs : l'image est arrêtée quand aucune ne bouge.
const ECARTS: [&str; 3] = ["lavfi.signalstats.YMAX", "lavfi.signalstats.UMAX", "lavfi.signalstats.VMAX"];

/// Pour chaque point, le plus clair moins le plus sombre de la fenêtre. Chaque fenêtre s'écrit, et dit où en est la lecture.
/// `start_time=0` : une image qui commence après le son se compte arrêtée jusque-là.
pub(super) fn filtre() -> String {
    let rayon = FENETRE / 2;
    format!("scale=w='min(180,iw)':h=-2:flags=area,format=yuv444p,fps={PAR_SECONDE}:start_time=0,split[a][b];[a]tmedian=radius={rayon}:percentile=1[haut];[b]tmedian=radius={rayon}:percentile=0[bas];[haut][bas]blend=all_mode=difference,signalstats,metadata=mode=print:file=-")
}

fn seconde(image: u64) -> f64 {
    image as f64 / PAR_SECONDE as f64
}

fn centieme(secondes: f64) -> f64 {
    (secondes * 100.0).round() / 100.0
}

/// Les instants se comptent en images, de la première d'un passage à celle qui le suit.
#[derive(Default)]
pub(super) struct Figes {
    fenetre: Option<u64>,
    calmes: usize,
    ouvert: Option<(u64, u64)>,
    passages: Vec<Passage>,
}

impl Figes {
    /// Rend l'instant de la fenêtre, quand la ligne le dit.
    pub(super) fn lire(&mut self, ligne: &str) -> Option<f64> {
        if ligne.starts_with("frame:") {
            self.calmes = 0;
            self.fenetre = ligne.split_once(" pts:").and_then(|(_, suite)| suite.split_whitespace().next()?.parse().ok());
            return self.fenetre.map(seconde);
        }
        let (quoi, ecart) = ligne.split_once('=')?;
        if ECARTS.contains(&quoi) && ecart.trim().parse::<f64>().is_ok_and(|ecart| ecart <= BRUIT) {
            self.calmes += 1;
            if self.calmes == ECARTS.len() {
                self.figer(self.fenetre?);
            }
        }
        None
    }

    /// Deux fenêtres arrêtées qui partagent une image sont le même passage, même si une fenêtre entre elles a un peu bougé.
    fn figer(&mut self, debut: u64) {
        self.prolonger(debut, debut.saturating_add(FENETRE));
    }

    fn prolonger(&mut self, debut: u64, fin: u64) {
        match &mut self.ouvert {
            Some((_, ouverte)) if debut < *ouverte => *ouverte = fin,
            _ => {
                self.fermer();
                self.ouvert = Some((debut, fin));
            }
        }
    }

    /// Une vidéo de douze heures peut en avoir des milliers : seuls les plus longs restent.
    fn fermer(&mut self) {
        let Some((debut, fin)) = self.ouvert.take() else { return };
        self.passages.push(Passage { debut_s: centieme(seconde(debut)), fin_s: centieme(seconde(fin)) });
        if self.passages.len() > FIGES_MAX {
            let duree = |p: &Passage| p.fin_s - p.debut_s;
            if let Some((rang, _)) = self.passages.iter().enumerate().min_by(|(_, a), (_, b)| duree(a).total_cmp(&duree(b))) {
                self.passages.remove(rang);
            }
        }
    }

    /// Une image qui s'arrête avant le son reste à l'écran jusqu'au bout : c'est un passage de plus, ou la suite du dernier.
    /// Elle peut aussi déborder un peu de la durée annoncée : aucun passage ne finit après la vidéo.
    pub(super) fn finir(mut self, duree_s: f64) -> Vec<Passage> {
        // Sans aucune fenêtre, l'image a duré moins que la première.
        let (fin, vue) = ((duree_s * PAR_SECONDE as f64) as u64, self.fenetre.unwrap_or(0).saturating_add(FENETRE));
        if fin >= vue.saturating_add(FENETRE) {
            self.prolonger(vue - 1, fin);
        }
        self.fermer();
        self.passages.iter_mut().for_each(|p| p.fin_s = p.fin_s.min(centieme(duree_s)));
        self.passages.retain(|p| p.debut_s < p.fin_s);
        self.passages
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Une fenêtre, telle que FFmpeg l'écrit.
    fn fenetre(figes: &mut Figes, image: u64, ecarts: [&str; 3]) -> Option<f64> {
        let instant = figes.lire(&format!("frame:3    pts:{image}      pts_time:{}", image as f64 / 30.0));
        ECARTS.iter().zip(ecarts).for_each(|(quoi, ecart)| assert_eq!(figes.lire(&format!("{quoi}={ecart}")), None));
        assert_eq!(figes.lire("lavfi.signalstats.SATMAX=181"), None);
        instant
    }

    fn passage((debut_s, fin_s): (f64, f64)) -> Passage {
        Passage { debut_s, fin_s }
    }

    #[test]
    fn un_passage_va_de_sa_premiere_image_a_la_derniere() {
        let trouver = |fenetres: &[(u64, [&str; 3])], duree_s| {
            let mut figes = Figes::default();
            fenetres.iter().for_each(|(image, ecarts)| assert_eq!(fenetre(&mut figes, *image, *ecarts), Some(*image as f64 / 30.0)));
            figes.finir(duree_s)
        };
        let (calme, bouge) = (["16", "0", "3"], ["17", "0", "0"]);
        assert_eq!(trouver(&[(30, calme)], 1.5), [passage((1.0, 1.5))]);
        assert_eq!(trouver(&[(29, bouge), (30, calme), (31, calme), (60, calme)], 2.5), [passage((1.0, 1.53)), passage((2.0, 2.5))]);
        // La fenêtre du milieu dérive un peu trop, mais toutes ses images sont dans une fenêtre arrêtée.
        assert_eq!(trouver(&[(30, calme), (31, bouge), (32, calme)], 1.9), [passage((1.0, 1.57))]);
        // Une image, puis une autre : deux passages qui se touchent.
        assert_eq!(trouver(&[(30, calme), (31, bouge), (45, calme)], 2.0), [passage((1.0, 1.5)), passage((1.5, 2.0))]);
        // La couleur seule qui bouge, un écart illisible ou absent : rien n'est arrêté.
        assert_eq!(trouver(&[(30, ["0", "17", "0"]), (31, ["0", "0", "200"]), (32, ["0", "nan", "0"]), (33, ["0", "", "0"])], 1.6), []);
        assert_eq!(trouver(&[(30, calme), (90, calme)], 1.4), [passage((1.0, 1.4))]);
        // Le son continue après la dernière image : elle reste à l'écran.
        assert_eq!(trouver(&[(30, bouge)], 1.99), []);
        assert_eq!(trouver(&[(30, bouge)], 4.0), [passage((1.47, 4.0))]);
        assert_eq!(trouver(&[(30, calme)], 4.0), [passage((1.0, 4.0))]);
        assert_eq!(trouver(&[], 0.9), []);
        assert_eq!(trouver(&[], 4.0), [passage((0.47, 4.0))]);
    }

    #[test]
    fn une_fenetre_sans_numero_ne_compte_pas_pour_la_precedente() {
        let mut figes = Figes::default();
        for ligne in ["frame:0    pts:NOPTS   pts_time:NOPTS", "lavfi.signalstats.YMAX=0", "lavfi.signalstats.UMAX=0", "lavfi.signalstats.VMAX=0", "frame:1 pts:-3 pts_time:-0.1", "frame:2"] {
            assert_eq!(figes.lire(ligne), None);
        }
        assert_eq!(figes.finir(0.5), []);
    }

    #[test]
    fn au_dela_de_la_borne_les_plus_longs_restent_dans_l_ordre_du_temps() {
        let mut figes = Figes::default();
        for i in 0..FIGES_MAX as u64 + 50 {
            figes.figer(i * 300);
            if i >= 50 {
                figes.figer(i * 300 + 1);
            }
        }
        let gardes = figes.finir(f64::MAX);
        assert!(gardes.len() == FIGES_MAX && gardes[0].debut_s == 500.0 && gardes.is_sorted_by(|a, b| a.fin_s < b.debut_s));
    }
}
