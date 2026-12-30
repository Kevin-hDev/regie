//! Les fichiers que Régie fabrique à côté d'une vidéo : le nom qu'elle a le droit de prendre, et l'ordre où tout s'écrit.
pub(crate) mod fraicheur;
pub(crate) mod origine;

use regie_langues::dit;
use crate::cache::Cache;
use crate::chemins::resoudre_dans;
use crate::ecriture::{effacer, effacer_les_restes, nom_a_cote, pas, remettre_au_disque, retirer_temporaire};
use crate::erreurs::{disque, refus};
use crate::horloge::maintenant;
use crate::identite::recopier;
use crate::medias::retenir_empreinte;
use crate::programmes::Echec;
use crate::sources::{dans_le_nuage, Trace};
use regie_formats::bornes::FABRIQUE_VERSIONS;
use regie_formats::{CodeErreur, Erreur, Fabrique, Id};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const NOMS_MAX: u32 = 100;
/// La limite des disques courants, en octets sur le Mac et en caractères sous Windows : la plus dure des deux.
const NOM_OCTETS: usize = 255;
const MORCEAU: usize = 1024 * 1024;

/// Après le nom de la vidéo : ce qu'est le fichier, et son extension.
#[derive(Clone, Copy)]
pub(crate) struct Terminaison(&'static str, &'static str);

pub(crate) const FINALE: Terminaison = Terminaison("finale", "mp4");
/// D'un podcast : sous `.mp4`, l'ordinateur et Régie la prendraient pour une vidéo.
pub(crate) const FINALE_SON: Terminaison = Terminaison("finale", "m4a");
pub(crate) const COUVERTURE: Terminaison = Terminaison("couverture", "jpg");
/// Le son d'un montage, exporté sans son image.
pub(crate) const SON_M4A: Terminaison = Terminaison("son", "m4a");
pub(crate) const SON_WAV: Terminaison = Terminaison("son", "wav");

/// Le nom donné à un son exporté, d'après celui de son fichier ; rien s'il ne finit pas ainsi. Aucune fiche ne garde ces sons :
/// leur nom est tout ce qui les reconnaît.
pub(crate) fn nom_du_son(souche: &str) -> Option<&str> {
    let sans_rang = souche.rsplit_once('-').filter(|(_, rang)| rang.parse::<u32>().is_ok()).map_or(souche, |(avant, _)| avant);
    sans_rang.strip_suffix(SON_M4A.0)?.strip_suffix('-').filter(|nom| !nom.is_empty())
}

/// Un fichier en train de se faire, caché à côté de sa place. Lâché sans être installé, il disparaît.
pub(crate) struct EnCours(PathBuf);

impl EnCours {
    pub(crate) fn nouveau(dossier: &Path) -> io::Result<Self> {
        effacer_les_restes(dossier)?;
        Ok(Self(nom_a_cote(dossier)))
    }

    pub(crate) fn chemin(&self) -> &Path {
        &self.0
    }
}

impl Drop for EnCours {
    fn drop(&mut self) {
        retirer_temporaire(&self.0);
    }
}

pub(crate) struct Fabrication<'f> {
    /// Le dossier de la source, déjà résolu.
    pub racine: &'f Path,
    /// La vidéo dont le fichier prend le nom et le dossier. Relatif à la source.
    pub depart: &'f str,
    pub terminaison: Terminaison,
    /// Ce que la fiche dit de la version d'avant.
    pub ancienne: Option<&'f Fabrique>,
}

/// Ce que la fiche dira de la nouvelle version.
pub(crate) struct Neuve {
    pub empreinte: String,
    pub depart: Option<String>,
    pub reglages: String,
    pub element: Option<Id>,
}

fn couper(relatif: &str) -> (&str, &str) {
    relatif.rsplit_once('/').unwrap_or(("", relatif))
}

fn trace(place: &Path) -> Option<Trace> {
    place.symlink_metadata().ok().filter(|m| m.is_file()).map(|m| Trace::new(&m))
}

impl Fabrication<'_> {
    pub(crate) fn dossier(&self) -> Result<PathBuf, Erreur> {
        match couper(self.depart).0 {
            "" => Ok(self.racine.to_owned()),
            dossier => resoudre_dans(self.racine, dossier),
        }
    }

    pub(crate) fn commencer(&self) -> Result<EnCours, Erreur> {
        EnCours::nouveau(&self.dossier()?).map_err(disque)
    }

    /// Pose le fichier sous le nom auquel il a droit. `noter` écrit la fiche, et passe toujours avant le fichier : coupée entre les
    /// deux, la fiche connaît encore l'ancienne version, qui est sur le disque. Dans l'autre ordre, le disque porterait un fichier
    /// que la fiche ne connaît pas, et que Régie prendrait ensuite pour celui de l'utilisateur.
    pub(crate) fn installer(&self, en_cours: EnCours, neuve: Neuve, cache: &Cache, arret: &AtomicBool, mut noter: impl FnMut(Fabrique) -> Result<(), Erreur>) -> Result<Fabrique, Erreur> {
        let dossier = self.dossier()?;
        let intacte = self.intacte(&dossier, arret)?;
        let (mut empreintes, sous_titres) = self.ancienne.map(|a| (a.empreintes.clone(), a.sous_titres.clone())).unwrap_or_default();
        ajouter_version(&mut empreintes, neuve.empreinte.clone());
        let parent = couper(self.depart).0;
        for (nom, remplace) in intacte.into_iter().map(|(nom, trace)| (nom, Some(trace))).chain((1..=NOMS_MAX).map(|rang| (self.nom(rang), None))) {
            let place = dossier.join(&nom);
            if remplace.is_none() && place.symlink_metadata().is_ok() {
                continue;
            }
            let chemin = if parent.is_empty() { nom } else { format!("{parent}/{nom}") };
            let fabrique = Fabrique { chemin, empreintes: empreintes.clone(), sous_titres: sous_titres.clone(), depart: neuve.depart.clone(), reglages: neuve.reglages.clone(), element: neuve.element.clone(), le: maintenant() };
            noter(fabrique.clone())?;
            if let Some(posee) = poser(en_cours.chemin(), &place, remplace).map_err(disque)? {
                retenir_empreinte(cache, &place, posee, &neuve.empreinte);
                return Ok(fabrique);
            }
        }
        Err(refus(CodeErreur::DemandeInvalide, dit!("Cent fichiers portent déjà ce nom à côté de la vidéo. Range-en quelques-uns ailleurs, puis recommence.")))
    }

    pub(crate) fn nom(&self, rang: u32) -> String {
        let Terminaison(quoi, extension) = self.terminaison;
        let fin = if rang == 1 { format!("-{quoi}.{extension}") } else { format!("-{quoi}-{rang}.{extension}") };
        let nom = couper(self.depart).1;
        let tige = nom.rsplit_once('.').map_or(nom, |(tige, _)| tige);
        let coupe = (0..=tige.len().min(NOM_OCTETS - fin.len())).rev().find(|i| tige.is_char_boundary(*i)).unwrap_or(0);
        format!("{}{fin}", &tige[..coupe])
    }

    /// La version d'avant, si elle est au même endroit et si son contenu est encore l'un de ceux que Régie y a écrits.
    fn intacte(&self, dossier: &Path, arret: &AtomicBool) -> Result<Option<(String, Trace)>, Erreur> {
        let Some(ancienne) = self.ancienne else { return Ok(None) };
        let Ok(place) = resoudre_dans(self.racine, &ancienne.chemin) else { return Ok(None) };
        let extension = place.extension().and_then(|e| e.to_str());
        // Une fiche écrite par quelqu'un d'autre ne fait passer pour le nôtre ni la vidéo de départ, ni un fichier d'un autre nom.
        let est_des_notres = place.parent() == Some(dossier) && extension == Some(self.terminaison.1) && resoudre_dans(self.racine, self.depart).ok().as_ref() != Some(&place);
        let nom = place.file_name().and_then(|n| n.to_str()).filter(|n| est_des_notres && n.contains(&format!("-{}", self.terminaison.0)));
        let Some(nom) = nom else { return Ok(None) };
        Ok(encore_la(&place, &ancienne.empreintes, arret)?.map(|avant| (nom.to_owned(), avant)))
    }
}

/// La dernière à la fin.
pub(crate) fn ajouter_version(versions: &mut Vec<String>, neuve: String) {
    versions.retain(|e| *e != neuve);
    versions.push(neuve);
    versions.drain(..versions.len().saturating_sub(FABRIQUE_VERSIONS));
}

/// Ce qui est à cette place, si c'est encore l'une de ces versions.
pub(crate) fn encore_la(place: &Path, versions: &[String], arret: &AtomicBool) -> Result<Option<Trace>, Erreur> {
    let Some(avant) = trace(place) else { return Ok(None) };
    // Resté en ligne, le lire le téléchargerait : on ne sait pas si c'est le nôtre, donc on n'y touche pas.
    if place.metadata().is_ok_and(|m| dans_le_nuage(&m)) {
        return Ok(None);
    }
    match empreinte(place, arret) {
        Ok(lue) => Ok(versions.contains(&lue).then_some(avant)),
        Err(Echec::Arrete) => Err(Echec::Arrete.dire("")),
        Err(_) => Ok(None),
    }
}

/// Rien si la place a été prise, ou changée, par un autre programme entre-temps.
pub(crate) fn poser(a_cote: &Path, place: &Path, remplace: Option<Trace>) -> io::Result<Option<Trace>> {
    let fichier = File::options().read(true).write(true).open(a_cote)?;
    if remplace.is_some() {
        recopier(place, &fichier)?;
    }
    remettre_au_disque(&fichier)?;
    let posee = Some(Trace::new(&fichier.metadata()?));
    pas()?;
    if let Some(avant) = remplace {
        if trace(place) != Some(avant) {
            return Ok(None);
        }
        return fs::rename(a_cote, place).map(|()| posee);
    }
    // Un second nom pour le même fichier : contrairement à un renommage, il échoue si la place est prise.
    if fs::hard_link(a_cote, place).is_ok() {
        return Ok(posee);
    }
    // Pris entre-temps, ou un disque sans second nom (clé USB, réseau) : on réserve la place, vide, avant d'y renommer.
    match File::create_new(place) {
        Ok(_) => fs::rename(a_cote, place).inspect_err(|_| retirer_temporaire(place)).map(|()| posee),
        Err(panne) if panne.kind() == ErrorKind::AlreadyExists => Ok(None),
        Err(panne) => Err(panne),
    }
}

/// Rien si ce n'est pas l'une de ces versions, ou si un autre programme la change entre-temps.
pub(crate) fn retirer(place: &Path, versions: &[String], arret: &AtomicBool) -> Result<(), Erreur> {
    let avant = encore_la(place, versions, arret)?;
    if avant.is_some() && trace(place) == avant { effacer(place).map_err(disque) } else { Ok(()) }
}

/// Lue au fil de l'eau : une version finale peut peser plusieurs gigaoctets.
pub(crate) fn empreinte(chemin: &Path, arret: &AtomicBool) -> Result<String, Echec> {
    let (mut fichier, mut hachage, mut morceau) = (File::open(chemin)?, Sha256::new(), vec![0; MORCEAU]);
    while let lus @ 1.. = fichier.read(&mut morceau)? {
        if arret.load(Ordering::Relaxed) {
            return Err(Echec::Arrete);
        }
        hachage.update(&morceau[..lus]);
    }
    Ok(hachage.finalize().iter().map(|o| format!("{o:02x}")).collect())
}
