//! Copier « Données de Régie » dans un dossier au nom caché, qui ne prend son vrai nom qu'une fois entier.
use crate::atelier::{D_ELLE, PRINCIPAL};
use crate::ecriture::{effacer, est_temporaire, nom_a_cote, nommer_dossier, pas, prive, remettre_au_disque, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::identite;
use crate::pose::place;
use crate::sources::Trace;
use regie_formats::bornes::{SAUVEGARDE_FICHIERS, SAUVEGARDE_OCTETS};
use regie_formats::{CodeErreur, Erreur};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, ErrorKind, Read};
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

/// Les vrais fichiers que Régie écrit, par chemin séparé par des « / ». Un lien ou un tube n'en est pas un : ni copié, ni effacé.
/// Pas plus que ce que quelqu'un a posé à côté : illisible, il arrêterait toutes les sauvegardes.
pub(super) fn fichiers(racine: &Path) -> Result<BTreeMap<String, Trace>, Erreur> {
    let a_garder = |e: &DirEntry| {
        let nom = e.file_name().to_string_lossy();
        match e.depth() {
            0 => true,
            // Sans regarder la casse : un disque de Mac ou de Windows ouvre « Fiches » quand Régie demande « fiches ».
            1 => D_ELLE.iter().chain([&PRINCIPAL]).any(|a_elle| nom.eq_ignore_ascii_case(a_elle)),
            _ => !est_temporaire(&nom),
        }
    };
    let mut trouves = BTreeMap::new();
    for entree in WalkDir::new(racine).follow_links(false).follow_root_links(false).into_iter().filter_entry(a_garder) {
        let (infos, entree) = match entree.and_then(|e| Ok((e.metadata()?, e))) {
            Ok(lue) => lue,
            // Parti pendant qu'on regardait. Le dossier lui-même absent, lui, ne passe pas pour vide.
            Err(panne) if panne.depth() > 0 && panne.io_error().is_some_and(|p| p.kind() == ErrorKind::NotFound) => continue,
            Err(panne) => return Err(disque(panne.into())),
        };
        let etages: Option<Vec<_>> = entree.path().strip_prefix(racine).ok().and_then(|r| r.iter().map(|etage| etage.to_str()).collect());
        if let Some(etages) = etages.filter(|_| infos.is_file()) {
            trouves.insert(etages.join("/"), Trace::new(&infos));
        }
        if trouves.len() > SAUVEGARDE_FICHIERS {
            return Err(trop_gros());
        }
    }
    Ok(trouves)
}

fn trop_gros() -> Erreur {
    refus(CodeErreur::DemandeInvalide, dit!("Le dossier « Données de Régie » est trop gros pour être sauvegardé. Retires-en les gros fichiers qui ne viennent pas de Régie, puis recommence."))
}

pub(super) struct Copie {
    depuis: PathBuf,
    a_cote: PathBuf,
    faits: BTreeMap<String, Trace>,
}

impl Copie {
    pub(super) fn commencer(depuis: &Path, dossier: &Path) -> Result<Self, Erreur> {
        let copie = Self { depuis: depuis.to_owned(), a_cote: nom_a_cote(dossier), faits: BTreeMap::new() };
        pas().and_then(|()| fs::create_dir(&copie.a_cote)).map_err(disque)?;
        Ok(copie)
    }

    /// Copie ce qui a changé depuis le passage d'avant, et retire ce qui est parti.
    pub(super) fn passer(&mut self) -> Result<(), Erreur> {
        let mut voulus = fichiers(&self.depuis)?;
        if voulus.values().map(|trace| trace.octets).fold(0, u64::saturating_add) > SAUVEGARDE_OCTETS {
            return Err(trop_gros());
        }
        for parti in self.faits.keys().filter(|f| !voulus.contains_key(*f)) {
            effacer(&self.a_cote.join(parti)).map_err(disque)?;
        }
        let a_copier: Vec<_> = voulus.iter().filter(|(chemin, trace)| trace.fraiche() || self.faits.get(*chemin) != Some(trace)).collect();
        place::verifier(&[(&self.a_cote, a_copier.iter().map(|(_, trace)| trace.octets).sum())])?;
        let mut disparus = Vec::new();
        for (chemin, _) in a_copier {
            let copie = self.a_cote.join(chemin);
            if copier(&self.depuis.join(chemin), &copie).map_err(disque)?.is_none() {
                effacer(&copie).map_err(disque)?;
                disparus.push(chemin.clone());
            }
        }
        voulus.retain(|chemin, _| !disparus.contains(chemin));
        // Un disque débranché en route se lit comme un dossier qui se vide.
        if !self.depuis.join(PRINCIPAL).is_file() {
            return Err(disque(ErrorKind::NotFound.into()));
        }
        self.faits = voulus;
        Ok(())
    }

    pub(super) fn finir(self, chemin: &Path) -> Result<(), Erreur> {
        nommer_dossier(&self.a_cote, chemin).map_err(disque)
    }
}

/// Ratée ou abandonnée, elle ne laisse rien ; ce qui résiste part avec la sauvegarde suivante. Finie, elle n'est plus là.
impl Drop for Copie {
    fn drop(&mut self) {
        match fs::remove_dir_all(&self.a_cote) {
            Err(reste) if reste.kind() != ErrorKind::NotFound => eprintln!("copie temporaire non retirée : {:?}", reste.kind()),
            _ => {}
        }
    }
}

/// Rien : il a disparu entre-temps. Morceau par morceau : un gros fichier posé là par l'utilisateur ne remplit pas la mémoire.
fn copier(de: &Path, vers: &Path) -> io::Result<Option<File>> {
    let lu = match File::open(de) {
        Err(panne) if panne.kind() == ErrorKind::NotFound => return Ok(None),
        ouvert => ouvert?,
    };
    if let Some(dossier) = vers.parent() {
        fs::create_dir_all(dossier)?;
    }
    pas()?;
    let mut neuf = prive().create(true).truncate(true).open(vers)?;
    // Un fichier qui grossit sans fin pendant qu'on le copie ne remplit pas le disque.
    if io::copy(&mut lu.take(SAUVEGARDE_OCTETS + 1), &mut neuf)? > SAUVEGARDE_OCTETS {
        return Err(ErrorKind::FileTooLarge.into());
    }
    remettre_au_disque(&neuf)?;
    Ok(Some(neuf))
}

/// Un fichier de la sauvegarde prend sa place d'un coup. Rien n'est sûr avant `jusqu_au_disque` sur le dernier rendu.
pub(super) fn remplacer(de: &Path, chemin: &Path) -> io::Result<File> {
    let a_cote = nom_a_cote(chemin.parent().ok_or(ErrorKind::InvalidInput)?);
    let pose = (|| {
        let neuf = copier(de, &a_cote)?.ok_or(ErrorKind::NotFound)?;
        identite::recopier(chemin, &neuf)?;
        pas()?;
        fs::rename(&a_cote, chemin)?;
        Ok(neuf)
    })();
    if pose.is_err() {
        retirer_temporaire(&a_cote);
    }
    pose
}

/// Le même contenu, lu morceau par morceau.
pub(super) fn pareils(un: &Path, autre: &Path) -> io::Result<bool> {
    let (un, autre) = (File::open(un)?, File::open(autre)?);
    if un.metadata()?.len() != autre.metadata()?.len() {
        return Ok(false);
    }
    let (mut un, mut autre) = (BufReader::new(un), BufReader::new(autre));
    loop {
        let (a, b) = (un.fill_buf()?, autre.fill_buf()?);
        let lus = a.len().min(b.len());
        if lus == 0 || a[..lus] != b[..lus] {
            return Ok(a.is_empty() && b.is_empty());
        }
        un.consume(lus);
        autre.consume(lus);
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::verrou;

    #[test]
    fn le_second_passage_reprend_tout_ce_qui_a_change() {
        let dossier = tempfile::tempdir().unwrap();
        let (depuis, sauvegardes) = (dossier.path().join("notes"), dossier.path().join("sauvegardes"));
        fs::create_dir_all(depuis.join("fiches")).unwrap();
        fs::create_dir(&sauvegardes).unwrap();
        for nom in [PRINCIPAL, "fiches/a.json", "fiches/b.json", "fiches/c.json", verrou::NOM, "fiches/.x.regie-tmp"] {
            fs::write(depuis.join(nom), "1").unwrap();
        }
        let mut copie = Copie::commencer(&depuis, &sauvegardes).unwrap();
        copie.passer().unwrap();
        // De la même taille, et dans le même instant pour un disque qui compte en secondes.
        fs::write(depuis.join("fiches/a.json"), "2").unwrap();
        fs::remove_file(depuis.join("fiches/b.json")).unwrap();
        fs::write(depuis.join("fiches/d.json"), "4").unwrap();
        copie.passer().unwrap();
        copie.finir(&sauvegardes.join("faite")).unwrap();
        assert_eq!(fs::read_dir(&sauvegardes).unwrap().count(), 1);
        let faite = sauvegardes.join("faite");
        let lus: Vec<_> = fichiers(&faite).unwrap().into_keys().map(|c| (fs::read_to_string(faite.join(&c)).unwrap(), c)).collect();
        assert_eq!(lus, [("1", PRINCIPAL), ("2", "fiches/a.json"), ("1", "fiches/c.json"), ("4", "fiches/d.json")].map(|(t, c)| (t.to_owned(), c.to_owned())));
        assert!(!faite.join(verrou::NOM).exists() && !faite.join("fiches/.x.regie-tmp").exists());
    }
}
