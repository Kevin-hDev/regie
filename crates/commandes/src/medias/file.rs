//! Les fichiers qui attendent d'être mesurés : chacun une seule fois, et pas plus qu'on ne peut en tenir.
use super::Demande;
use regie_formats::Id;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

const FILE_MAX: usize = 10_000;

pub(super) struct Attente {
    pub videos: BTreeSet<Option<Id>>,
    pub affiche: bool,
}

#[derive(Default)]
pub(super) struct File {
    /// Ceux qui attendent et ceux qu'on mesure : un fichier demandé dix fois n'est mesuré qu'une.
    pub attendus: HashMap<PathBuf, Attente>,
    pub ordre: VecDeque<PathBuf>,
    pub en_route: bool,
    pub faits: usize,
    pub en_pause: bool,
}

impl File {
    pub(super) fn demander(&mut self, demande: Demande) {
        if self.en_pause {
            return;
        }
        if let Some(deja) = self.attendus.get_mut(&demande.chemin) {
            deja.videos.insert(demande.video);
            deja.affiche |= demande.affiche;
        } else if self.attendus.len() < FILE_MAX {
            self.ajouter(demande.chemin, BTreeSet::from([demande.video]), demande.affiche);
        }
    }

    pub(super) fn ajouter(&mut self, chemin: PathBuf, videos: BTreeSet<Option<Id>>, affiche: bool) {
        self.ordre.push_back(chemin.clone());
        self.attendus.insert(chemin, Attente { videos, affiche });
    }
}
