//! Une ligne JSON par événement. Jamais de chemin, de nom de fichier, de titre ni de texte de l'utilisateur.
use crate::ecriture::ecrire;
use crate::horloge::maintenant;
use regie_formats::bornes::JOURNAL_OCTETS;
use regie_formats::Id;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Mutex;

pub(crate) const NOM: &str = "journal.jsonl";

#[derive(Serialize)]
pub(crate) struct Ligne<'a> {
    pub op: &'a Id,
    pub evenement: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub(crate) struct Journal {
    chemin: PathBuf,
    borne: u64,
    tour: Mutex<()>,
}

/// Le seul morceau d'une demande qui va au journal : son nom.
pub(crate) fn nom_de(demande: &impl std::fmt::Debug) -> String {
    struct Nom(String);
    impl std::fmt::Write for Nom {
        fn write_str(&mut self, morceau: &str) -> std::fmt::Result {
            if morceau.starts_with(' ') {
                return Err(std::fmt::Error);
            }
            self.0.push_str(morceau);
            Ok(())
        }
    }
    let mut nom = Nom(String::new());
    // L'« erreur » rendue ici est l'arrêt voulu après le nom, avant de mettre en forme un texte de 20 Mo.
    let _arret = std::fmt::Write::write_fmt(&mut nom, format_args!("{demande:?}"));
    nom.0
}

impl Journal {
    pub(crate) fn new(donnees: &std::path::Path) -> Self {
        Self { chemin: donnees.join(NOM), borne: JOURNAL_OCTETS, tour: Mutex::new(()) }
    }

    #[cfg(test)]
    pub(crate) fn borne_d_essai(mut self, borne: u64) -> Self {
        self.borne = borne;
        self
    }

    /// Une panne du journal ne doit pas faire échouer l'action : elle se dit sur la sortie d'erreur.
    pub(crate) fn noter(&self, ligne: Ligne<'_>) {
        let _tour = self.tour.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(panne) = self.ajouter(&ligne) {
            eprintln!("journal non écrit : {:?}", panne.kind());
        }
    }

    fn ajouter(&self, ligne: &Ligne<'_>) -> std::io::Result<()> {
        #[derive(Serialize)]
        struct Datee<'a> {
            t: String,
            #[serde(flatten)]
            ligne: &'a Ligne<'a>,
        }
        let mut texte = serde_json::to_vec(&Datee { t: maintenant(), ligne })?;
        texte.push(b'\n');
        let taille = match fs::metadata(&self.chemin) {
            Ok(infos) if infos.is_file() => infos.len(),
            // Écrire dans un tube attendrait pour toujours, et toute l'appli avec.
            Ok(_) => return Err(std::io::ErrorKind::InvalidInput.into()),
            Err(_) => 0,
        };
        if taille + texte.len() as u64 > self.borne {
            // On garde la fin, à partir d'une ligne entière.
            let mut ancien = fs::File::open(&self.chemin)?;
            ancien.seek(SeekFrom::Start(taille.saturating_sub(self.borne / 2)))?;
            let mut fin = Vec::new();
            ancien.take(self.borne / 2).read_to_end(&mut fin)?;
            let coupe = fin.iter().position(|&o| o == b'\n').map_or(fin.len(), |i| i + 1);
            let mut garde = fin.split_off(coupe);
            garde.extend_from_slice(&texte);
            return ecrire(&self.chemin, &garde);
        }
        if let Some(dossier) = self.chemin.parent() {
            fs::create_dir_all(dossier)?;
        }
        OpenOptions::new().create(true).append(true).open(&self.chemin)?.write_all(&texte)
    }
}
