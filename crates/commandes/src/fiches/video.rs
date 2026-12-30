//! `fiches/<id>.json` : la fiche d'une vidéo, et ce qui n'y est pas un geste de l'utilisateur.
use regie_langues::dit;
use super::{Rangee, Rangees};
use crate::atelier::Atelier;
use crate::historique::Defaire;
use crate::reperes::inconnu;
use crate::sorties;
use regie_formats::bornes::{FICHES_OCTETS, FICHE_OCTETS, VIDEOS_MAX};
use regie_formats::{Erreur, Fiche, Id, Role, Sujet, Verdict, VERSION_FICHE};
use std::collections::BTreeSet;

pub(crate) fn chemin(id: &Id) -> String {
    super::chemin_de::<Fiche>(id)
}

/// Tous les fichiers que la fiche connaît : ceux qui ont un rôle, et ceux que Régie a fabriqués, qui n'en ont pas toujours.
pub(crate) fn fichiers(fiche: &Fiche) -> impl Iterator<Item = &str> {
    fiche.pieces.values().map(|p| p.chemin.as_str()).chain(fiche.fabriques.values().map(|f| f.chemin.as_str()))
}

impl Rangee for Fiche {
    const DOSSIER: &'static str = "fiches";
    const VERSION: u32 = VERSION_FICHE;
    const OCTETS: u64 = FICHE_OCTETS;
    const OCTETS_EN_TOUT: u64 = FICHES_OCTETS;
    const NOMBRE: usize = VIDEOS_MAX;
    fn illisible() -> &'static str {
        dit!("La fiche de cette vidéo est illisible. Récupère une copie de sauvegarde du dossier de Régie.")
    }
    fn trop_lourdes() -> &'static str {
        dit!("Tes vidéos ont trop de retours en tout. Retire ceux qui sont clos, puis recommence.")
    }

    fn trop_nombreuses() -> String {
        dit!("Régie suit {VIDEOS_MAX} vidéos au plus, et il y en aurait davantage. Annule d'abord ce qui en a ajouté depuis, puis recommence.")
    }

    fn id(&self) -> &Id {
        &self.id
    }

    fn version(&self) -> u32 {
        self.version
    }

    fn ecriture(&mut self) -> (&mut u32, &mut String) {
        (&mut self.revision, &mut self.modifiee_le)
    }

    fn verifier(&self) -> Result<(), Erreur> {
        self.verifier()
    }

    fn reparer(&mut self) {
        sorties::reparer(self);
    }

    fn ranger(&mut self) {
        sorties::ranger(self);
    }

    /// Où sont les fichiers, ce que Régie a reconnu, fabriqué ou mesuré : relire un dossier, poser la musique ou finir une mesure n'est pas un geste.
    fn oublier_le_reste(&mut self) {
        self.dossier.clear();
        self.fabriques.clear();
        self.lecons_vues.clear();
        self.pieces.retain(|_, piece| piece.choisi);
        self.pieces.values_mut().for_each(|p| p.repere = inconnu(0));
    }

    fn rendue(mut self, actuelle: &Self) -> Self {
        let choisie = |f: &Self, role: &Role| f.pieces.get(role).is_some_and(|p| p.choisi);
        // Vider un rôle est aussi un choix, même quand Régie l'avait rempli seule : son fichier revient avec lui.
        let garder = |role: &Role| !choisie(&self, role) && !choisie(actuelle, role) && self.ecartes.contains(role) == actuelle.ecartes.contains(role);
        let gardes: BTreeSet<Role> = self.pieces.keys().chain(actuelle.pieces.keys()).copied().filter(garder).collect();
        self.pieces.retain(|role, _| !gardes.contains(role));
        self.pieces.extend(gardes.iter().filter_map(|role| Some((*role, actuelle.pieces.get(role)?.clone()))));
        // Le même fichier, mais son contenu a pu changer depuis.
        for (role, piece) in &mut self.pieces {
            if let Some(vue) = actuelle.pieces.get(role).filter(|p| p.chemin == piece.chemin) {
                piece.repere = vue.repere.clone();
            }
        }
        // Trouvée par une mesure, une erreur reste comptée ; notée par l'utilisateur, elle suit sa décision.
        let notee = |f: &Self, lecon: &Id| f.controle.decisions.iter().any(|d| d.verdict == Verdict::Present && d.sujet == Sujet::Lecon { lecon: lecon.clone() });
        let gardee = |lecon: &&Id| if notee(&self, lecon) == notee(actuelle, lecon) { actuelle.lecons_vues.contains(*lecon) } else { self.lecons_vues.contains(*lecon) };
        let lecons_vues = self.lecons_vues.union(&actuelle.lecons_vues).filter(gardee).cloned().collect();
        Self { dossier: actuelle.dossier.clone(), fabriques: actuelle.fabriques.clone(), lecons_vues, ..self }
    }

    fn defaire(id: Id, avant: Option<Box<Self>>, apres: Option<String>) -> Defaire {
        Defaire::Fiche { id, avant, apres }
    }

    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self> {
        &mut atelier.fiches
    }
}

#[cfg(test)]
mod essais {
    use super::super::*;
    use super::*;
    use crate::horloge::maintenant;
    use regie_formats::bornes::RETOURS_MAX;
    use regie_formats::{Auteur, Etape, EtatRetour, Piece, Retour, Role};

    fn id(nom: &str) -> Id {
        Id::try_from(nom.to_owned()).unwrap()
    }

    fn fiche(nom: &str, retours: usize) -> Fiche {
        let retour = |i: usize| Retour {
            id: crate::horloge::nouvel_id(), instant_s: 12.345 + i as f64, texte: "Le texte arrive trop tard sur la voix, avance-le d'une demi-seconde et agrandis-le un peu. ".repeat(2), point: Some(regie_formats::Point { x: 0.512_345, y: 0.312_345 }),
            etat: EtatRetour::Fait, reponse: Some("Avancé d'une demi-seconde, et agrandi.".into()), reponse_par: Default::default(), par: Auteur::Ia, cree_le: maintenant(),
        };
        let piece = |nom: &str| Piece { chemin: format!("2026/12/2026-12-25-une-video-au-nom-assez-long/publication/{nom}"), repere: inconnu(123_456_789), choisi: false };
        Fiche {
            version: VERSION_FICHE, id: id(nom), revision: 1, titre: "Une vidéo au nom assez long pour tenir sur deux lignes".into(), source: id("s"), dossier: "2026/12/2026-12-25-une-video-au-nom-assez-long".into(),
            pieces: [(Role::Regarder, piece("video.mp4")), (Role::Couverture, piece("couverture.jpg")), (Role::Script, piece("script.txt")), (Role::Legende, piece("legende.txt"))].into(),
            ecartes: Default::default(), etape: Etape::Publiee, retours: (0..retours).map(retour).collect(), musique: Default::default(), legendes: Default::default(), controle: Default::default(), fabriques: Default::default(), lecons_vues: Default::default(), sorties: Default::default(), idee: None, accroche: None, hors_montages: None, creee_le: maintenant(), modifiee_le: maintenant(),
        }
    }

    #[test]
    fn toutes_les_videos_a_cinquante_retours_chacune_se_chargent() {
        let texte = serde_json::to_string_pretty(&fiche("a", 50)).unwrap();
        println!("5 000 fiches à cinquante retours : {} Mo", (texte.len() * VIDEOS_MAX) >> 20);
        assert!((texte.len() * VIDEOS_MAX) as u64 <= FICHES_OCTETS);
        // Et une seule, pleine, tient dans la sienne, même tout en caractères de quatre octets.
        let plein = |r: Retour| Retour { texte: "🎬".repeat(2_000), reponse: Some("🎬".repeat(2_000)), ..r };
        let pleine = Fiche { retours: fiche("a", RETOURS_MAX).retours.into_iter().map(plein).collect(), ..fiche("a", 0) };
        pleine.verifier().unwrap();
        assert!(serde_json::to_string_pretty(&pleine).unwrap().len() as u64 <= FICHE_OCTETS);
    }

    #[test]
    fn au_dela_du_total_une_fiche_est_signalee_sans_etre_ouverte() {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir(dossier.path().join("fiches")).unwrap();
        let mut total = 0;
        for nom in ["a", "b", "c"] {
            let texte = serde_json::to_string_pretty(&fiche(nom, 1)).unwrap();
            total += texte.len() as u64;
            fs::write(dossier.path().join(chemin(&id(nom))), texte).unwrap();
        }
        let toutes: Rangees<Fiche> = charger_au_plus(dossier.path(), total).unwrap();
        assert_eq!((toutes.par_id.len(), toutes.octets, toutes.illisibles.len()), (3, total, 0));
        let moins: Rangees<Fiche> = charger_au_plus(dossier.path(), total - 1).unwrap();
        assert_eq!((moins.par_id.len(), moins.illisibles), (2, vec!["c.json".to_owned()]));
    }
}
