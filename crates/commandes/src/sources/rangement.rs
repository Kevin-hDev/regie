//! Trouver les dossiers qui sont une vidéo, à n'importe quel étage d'une source, sans imposer une façon de ranger.
use super::releve::{lignee, Fichier, Releve};
use crate::atelier::est_le_rangeur;
use crate::reconnaitre::{compose, designe_une_piece, est_un_contenant, est_un_dossier_de_rushs, est_une_partie, est_une_periode, range_une_sorte};
use regie_formats::Genre;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Au-delà, des vidéos posées dans un même dossier sont chacune une vidéo ; en dessous, ce sont les exports d'une seule.
const PEU: usize = 12;

#[derive(Default)]
struct Noeud<'a> {
    enfants: BTreeSet<&'a str>,
    fichiers: Vec<&'a Fichier>,
    /// Ce dossier ou un de ceux qu'il contient a une vidéo ou un son.
    media: bool,
}

pub(super) struct Rangement<'a> {
    noeuds: HashMap<&'a str, Noeud<'a>>,
    genre: Genre,
}

fn nom(dossier: &str) -> &str {
    dossier.rsplit('/').next().unwrap_or(dossier)
}

fn periode(dossier: &str) -> bool {
    let (dessus, seul) = dossier.rsplit_once('/').unwrap_or(("", dossier));
    est_une_periode(seul, nom(dessus))
}

impl<'a> Rangement<'a> {
    /// `genre` : ce que sont les vidéos de cette source, des sons s'il n'y a que des sons.
    pub(super) fn new(releve: &'a Releve, genre: Genre) -> Self {
        let mut noeuds: HashMap<&str, Noeud<'_>> = HashMap::new();
        for fichier in &releve.fichiers {
            let mut enfant = None;
            for dossier in lignee(fichier.parent()).chain([""]) {
                let noeud = noeuds.entry(dossier).or_default();
                noeud.media |= fichier.media();
                noeud.enfants.extend(enfant);
                enfant = Some(dossier).filter(|d| !d.is_empty());
            }
            noeuds.entry(fichier.parent()).or_default().fichiers.push(fichier);
        }
        Self { noeuds, genre }
    }

    fn enfants(&self, dossier: &str) -> impl Iterator<Item = &'a str> + '_ {
        self.noeuds.get(dossier).into_iter().flat_map(|n| n.enfants.iter().copied())
    }

    fn avec_medias(&self, dossier: &str) -> impl Iterator<Item = &'a str> + '_ {
        self.enfants(dossier).filter(|e| self.noeuds.get(e).is_some_and(|n| n.media))
    }

    fn fichiers(&self, dossier: &str) -> &[&'a Fichier] {
        self.noeuds.get(dossier).map_or(&[], |n| &n.fichiers)
    }

    /// Un script, une couverture ou un dossier de morceaux : on est dans une vidéo.
    fn a_des_morceaux(&self, dossier: &str) -> bool {
        self.enfants(dossier).any(|e| est_une_partie(nom(e)) && !est_un_contenant(nom(e))) || self.fichiers(dossier).iter().any(|f| !f.media() && designe_une_piece(f))
    }

    /// Les vidéos sûres sous ce dossier. Des rushs rangés avec soin n'en sont pas.
    fn completes(&self, dossier: &str) -> usize {
        let une = |enfant: &str| match nom(enfant) {
            n if est_un_dossier_de_rushs(n) => 0,
            n if !est_une_partie(n) && self.a_des_morceaux(enfant) => self.completes(enfant).max(1),
            _ => self.completes(enfant),
        };
        self.avec_medias(dossier).map(une).sum()
    }

    fn directes(&self, dossier: &str) -> impl Iterator<Item = &'a Fichier> + '_ {
        self.fichiers(dossier).iter().copied().filter(|f| f.genre == self.genre)
    }

    fn contenants(&self, dossier: &str) -> impl Iterator<Item = &'a str> + '_ {
        self.avec_medias(dossier).filter(|e| est_un_contenant(nom(e)) || est_le_rangeur(nom(e)))
    }

    /// Des vidéos sont plus bas, chacune dans son dossier.
    fn est_un_rangement(&self, dossier: &str) -> bool {
        if est_le_rangeur(nom(dossier)) || self.completes(dossier) > 1 || self.contenants(dossier).any(|c| self.est_un_rangement(c)) {
            return true;
        }
        let autres = self.avec_medias(dossier).any(|e| !est_une_partie(nom(e)));
        autres && (periode(dossier) || !self.a_des_morceaux(dossier) && self.directes(dossier).next().is_none())
    }

    /// Des vidéos sans rapport posées ensemble, plutôt que les essais d'une seule : le mois où elles sont faites,
    /// trop de fichiers, ou plusieurs qui ont chacun leur image ou leur texte au même nom.
    /// Un doute, qui sert à proposer une découpe ; l'utilisateur qui choisit « un dossier, une vidéo » a raison contre lui.
    pub(super) fn est_du_vrac(&self, dossier: &str) -> bool {
        let souches: HashSet<Cow<'_, str>> = self.fichiers(dossier).iter().filter(|f| !f.media()).map(|f| compose(f.souche())).collect();
        let accompagnees = self.directes(dossier).filter(|f| souches.contains(&compose(f.souche()))).count();
        periode(dossier) || accompagnees > 1 || self.directes(dossier).count() > PEU && !self.a_des_morceaux(dossier) || self.contenants(dossier).any(|c| self.est_du_vrac(c))
    }

    /// `connus` : les dossiers des vidéos déjà suivies. Ils gardent leur découpe, quoi qu'on y ajoute.
    pub(super) fn videos(&self, connus: &HashSet<Cow<'_, str>>) -> Vec<&'a str> {
        let au_dessus: HashSet<&str> = connus.iter().flat_map(|c| lignee(c).skip(1)).collect();
        let mut trouvees = Vec::new();
        let mut a_voir = vec![""];
        while let Some(dossier) = a_voir.pop() {
            for enfant in self.avec_medias(dossier) {
                let compare = compose(enfant);
                if connus.contains(&compare) {
                    trouvees.push(enfant);
                } else if au_dessus.contains(compare.as_ref()) || self.est_un_rangement(enfant) {
                    a_voir.push(enfant);
                } else if !range_une_sorte(nom(enfant)) {
                    trouvees.push(enfant);
                }
            }
        }
        trouvees.sort_unstable();
        trouvees
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::reconnaitre::genre;
    use std::path::Path;
    use std::time::SystemTime;

    fn lire<T>(chemins: &[&str], voir: impl Fn(&Rangement<'_>) -> T) -> T {
        let mut fichiers: Vec<_> = chemins.iter().map(|c| Fichier { chemin: (*c).into(), genre: genre(Path::new(c)), octets: 1, modifie: SystemTime::UNIX_EPOCH, nuage: false }).collect();
        fichiers.sort_by(|a, b| a.chemin.cmp(&b.chemin));
        let releve = Releve { fichiers, tronque: false };
        voir(&Rangement::new(&releve, Genre::Video))
    }

    fn trouver(chemins: &[&str], connus: &[&str]) -> Vec<String> {
        lire(chemins, |r| r.videos(&connus.iter().map(|c| Cow::Borrowed(*c)).collect()).into_iter().map(str::to_owned).collect())
    }

    #[test]
    fn un_dossier_par_video_a_tout_etage() {
        assert_eq!(trouver(&["Lac/final.mp4", "Lac/rush1.mp4", "Lac/script.txt", "Vélo/export.mp4", "Vélo/cover.jpg"], &[]), ["Lac", "Vélo"]);
        assert_eq!(trouver(&["Cuisine/une/export.mp4", "Cuisine/deux/export.mp4", "Voyage/trois/a.mp4", "Voyage/README.md"], &[]), ["Cuisine/deux", "Cuisine/une", "Voyage/trois"]);
        assert_eq!(trouver(&["prod/cuisine/2026-12-01-a/publication/video.mp4", "prod/cuisine/2026-12-02-b/rushs/1.mp4", "prod/cuisine/suite/2026-12-03-c/rendus/v1.mp4"], &[]), ["prod/cuisine/2026-12-01-a", "prod/cuisine/2026-12-02-b", "prod/cuisine/suite/2026-12-03-c"]);
        assert_eq!(trouver(&["Compte/Vidéos/Lac/a.mp4", "Compte/Vidéos/Ville/b.mp4", "Compte/Musiques/m.mp3"], &[]), ["Compte/Vidéos/Lac", "Compte/Vidéos/Ville"]);
        assert_eq!(trouver(&["2026/11/Lac/a.mp4", "2026/12/Ville/b.mp4", "Vidéo 1/a.mp4", "v2/a.mp4"], &[]), ["2026/11/Lac", "2026/12/Ville", "Vidéo 1", "v2"]);
    }

    #[test]
    fn les_morceaux_d_une_video_n_en_font_pas_plusieurs() {
        for chemins in [
            &["Lac/final.mp4", "Lac/drone/a.mp4", "Lac/interview/b.mp4"][..],
            &["Lac/script.txt", "Lac/drone/a.mp4", "Lac/interview/b.mp4"],
            &["Lac/rushs/jour 1/drone/a.mp4", "Lac/rushs/jour 2/sol/b.mp4", "Lac/exports/v1.mp4", "Lac/v2/x.mp4"],
            &["Lac/DCIM/100MEDIA/1.mp4", "Lac/DCIM/101MEDIA/2.mp4"],
            &["Lac/vidéos/a.mp4", "Lac/images/b.png"],
        ] {
            assert_eq!(trouver(chemins, &[]), ["Lac"], "{chemins:?}");
        }
        // Une vidéo oubliée à côté des dossiers ne les fait pas disparaître.
        assert_eq!(trouver(&["Cuisine/intro.mp4", "Cuisine/une/script.txt", "Cuisine/une/a.mp4", "Cuisine/deux/rushs/a.mp4"], &[]), ["Cuisine/deux", "Cuisine/une"]);
    }

    #[test]
    fn le_dossier_de_regie_ne_fait_pas_de_son_projet_une_video() {
        assert_eq!(trouver(&["Potager/script.txt", "Potager/Vidéos de Régie/Semis/film.mp4"], &[]), ["Potager/Vidéos de Régie/Semis"]);
    }

    #[test]
    fn des_videos_posees_ensemble_se_devinent() {
        let vrac = |chemins: &[&str], dossier: &str| lire(chemins, |r| r.est_du_vrac(dossier));
        assert!(vrac(&["2026-10/une.mp4", "2026-10/deux.mp4"], "2026-10"));
        assert!(vrac(&["Léa/lac.mp4", "Léa/lac.jpg", "Léa/vélo.mp4", "Léa/vélo.txt"], "Léa"));
        assert!(!vrac(&["Lac/lac.mp4", "Lac/lac.jpg", "Lac/essai.mp4"], "Lac"));
        let mut beaucoup: Vec<String> = (0..13).map(|i| format!("Léa/Vidéos/{i}.mp4")).collect();
        assert!(vrac(&beaucoup.iter().map(String::as_str).collect::<Vec<_>>(), "Léa"));
        beaucoup.push("Léa/Vidéos/script.txt".into());
        assert!(!vrac(&beaucoup.iter().map(String::as_str).collect::<Vec<_>>(), "Léa"));
        // Un dossier par sorte de fichier n'est jamais une vidéo.
        assert!(trouver(&["Rushs/lac.mp4", "Exports/lac.mp4", "Miniatures/lac.jpg", "Scripts/lac.txt"], &[]).is_empty());
    }

    #[test]
    fn une_video_deja_suivie_garde_son_dossier() {
        let chemins = ["Cuisine/une/script.txt", "Cuisine/une/a.mp4", "Cuisine/deux/rushs/a.mp4", "Lac/a.mp4", "Lac/neuf/b.mp4"];
        assert_eq!(trouver(&chemins, &["Cuisine"]), ["Cuisine", "Lac"]);
        assert_eq!(trouver(&chemins, &["Lac/neuf", "Exports"]), ["Cuisine/deux", "Cuisine/une", "Lac/neuf"]);
    }
}
