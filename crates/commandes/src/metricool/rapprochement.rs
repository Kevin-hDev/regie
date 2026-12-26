//! À quelle vidéo correspond une publication. Régie ne la relie seule que si une seule vidéo peut être la sienne ; sinon elle demande.
use super::liens::numero;
use crate::horloge::instant;
use crate::recherche::plie;
use regie_formats::{CopieMetricool, EtatPublication, Fiche, Id, PublicationLue, PublicationReseau, Reseau, Sortie};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

/// Deux textes plus courts se ressemblent par hasard.
const DEBUT_COMMUN: usize = 40;
const MEME_MOMENT: Duration = Duration::from_secs(10 * 60);

/// Une vidéo et ses textes, réduits à leurs lettres : les emojis et les retours à la ligne changent d'un service à l'autre.
pub(super) struct Connue {
    pub fiche: Fiche,
    titre: String,
    legendes: Vec<String>,
}

impl Connue {
    /// `commune` : le texte `legende` de la vidéo.
    pub(super) fn new(fiche: Fiche, commune: Option<String>) -> Self {
        let legendes = commune.iter().chain(fiche.legendes.values()).map(|t| lettres(t)).collect();
        Self { titre: lettres(&fiche.titre), legendes, fiche }
    }

    fn a_le_texte(&self, titre: &str, texte: &str) -> bool {
        self.legendes.iter().any(|l| memes(l, texte)) || (!titre.is_empty() && titre == self.titre)
    }

    fn sort_au_moment_de(&self, lue: &PublicationLue) -> bool {
        let proche = |le: &Option<String>| le.as_deref().is_some_and(|le| meme_moment(le, &lue.le));
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| !autre_lien(reseau, sortie, ici) && (proche(&sortie.sortie_le) || proche(&sortie.prevue_le)))
    }

    fn a_le_lien(&self, lue: &PublicationLue) -> bool {
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| numero(reseau, &ici.lien).is_some_and(|n| numero(reseau, &sortie.lien) == Some(n)))
    }

    /// Une autre publication tient déjà la place sur l'un de ces réseaux.
    fn est_prise(&self, lue: &PublicationLue) -> bool {
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| !sortie.lien.is_empty() && numero(reseau, &sortie.lien) != numero(reseau, &ici.lien))
    }
}

pub(super) fn meme_moment(un: &str, autre: &str) -> bool {
    match (instant(un), instant(autre)) {
        (Some(a), Some(b)) => a.duration_since(b).or_else(|_| b.duration_since(a)).is_ok_and(|ecart| ecart <= MEME_MOMENT),
        _ => false,
    }
}

fn lettres(texte: &str) -> String {
    plie(texte).chars().filter(|c| c.is_alphanumeric()).collect()
}

fn memes(un: &str, autre: &str) -> bool {
    let court = un.len().min(autre.len());
    court > 0 && (un == autre || (court >= DEBUT_COMMUN && (un.starts_with(autre) || autre.starts_with(un))))
}

fn sorties<'a>(fiche: &'a Fiche, lue: &'a PublicationLue) -> impl Iterator<Item = (Reseau, &'a Sortie, &'a PublicationReseau)> {
    lue.reseaux.iter().filter_map(|(reseau, ici)| Some((*reseau, fiche.sorties.get(reseau)?, ici)))
}

pub(super) fn autre_lien(reseau: Reseau, sortie: &Sortie, ici: &PublicationReseau) -> bool {
    matches!((numero(reseau, &sortie.lien), numero(reseau, &ici.lien)), (Some(a), Some(b)) if a != b)
}

/// La fiche fait foi : annulée ou corrigée par l'utilisateur, la sortie n'y est plus, et la publication attend à nouveau sa vidéo.
pub(super) fn tient(fiche: &Fiche, lue: &PublicationLue) -> bool {
    sorties(fiche, lue).any(|(reseau, sortie, ici)| (sortie.prevue_le.is_some() || sortie.sortie_le.is_some()) && !autre_lien(reseau, sortie, ici))
}

/// Pas partie : elle n'est la sortie d'aucune vidéo.
pub(super) fn est_partie(lue: &PublicationLue) -> bool {
    lue.reseaux.values().any(|r| r.etat != EtatPublication::Echouee)
}

#[derive(Default)]
pub(super) struct Rapprochement {
    /// Une seule vidéo peut être la sienne, et elle seule celle de cette vidéo.
    pub sures: BTreeMap<String, Id>,
    /// À confirmer par l'utilisateur.
    pub proposees: BTreeMap<String, Id>,
}

/// Une publication déjà reliée une fois ne l'est plus jamais toute seule : si le lien a disparu, c'est que l'utilisateur l'a défait.
pub(super) fn rapprocher(connues: &[Connue], copie: &CopieMetricool) -> Rapprochement {
    let par_id: HashMap<&Id, &Connue> = connues.iter().map(|c| (&c.fiche.id, c)).collect();
    let mut prises: HashSet<(&Id, Reseau)> = HashSet::new();
    for (cle, video) in &copie.reliees {
        if let Some((lue, connue)) = copie.publications.get(cle).zip(par_id.get(video)) {
            if tient(&connue.fiche, lue) {
                prises.extend(lue.reseaux.keys().map(|r| (&connue.fiche.id, *r)));
            }
        }
    }
    let mut rendu = Rapprochement::default();
    let mut par_texte = Vec::new();
    for (cle, lue) in copie.publications.iter().filter(|(cle, lue)| !copie.ecartees.contains(*cle) && est_partie(lue)) {
        let deja = copie.reliees.get(cle);
        if deja.is_some_and(|video| par_id.get(video).is_some_and(|c| tient(&c.fiche, lue))) {
            continue;
        }
        let lien = seule(connues, |c| c.a_le_lien(lue));
        let (titre, texte) = (lettres(&lue.titre), lettres(&lue.texte));
        let ecrite = || seule(connues, |c| c.a_le_texte(&titre, &texte) && !c.est_prise(lue) && lue.reseaux.keys().all(|r| !prises.contains(&(&c.fiche.id, *r))));
        if let Some(video) = lien.filter(|_| deja.is_none()) {
            rendu.sures.insert(cle.clone(), video.clone());
        } else if let Some(video) = ecrite() {
            par_texte.push((cle, lue, video, deja.is_none()));
        } else if let Some(video) = lien.or_else(|| seule(connues, |c| c.sort_au_moment_de(lue))) {
            rendu.proposees.insert(cle.clone(), video.clone());
        }
    }
    // Deux publications du même texte sur le même réseau : la vidéo n'a qu'une place, l'utilisateur dit laquelle.
    let mut demandes: HashMap<(&Id, Reseau), usize> = HashMap::new();
    for (_, lue, video, _) in &par_texte {
        lue.reseaux.keys().for_each(|r| *demandes.entry((*video, *r)).or_default() += 1);
    }
    for (cle, lue, video, seule) in par_texte {
        let sure = seule && lue.reseaux.keys().all(|r| demandes.get(&(video, *r)) == Some(&1));
        if sure { &mut rendu.sures } else { &mut rendu.proposees }.insert(cle.clone(), video.clone());
    }
    rendu
}

/// La vidéo qui convient, s'il n'y en a qu'une.
fn seule(connues: &[Connue], convient: impl Fn(&Connue) -> bool) -> Option<&Id> {
    let mut bonnes = connues.iter().filter(|c| convient(c));
    let premiere = bonnes.next()?;
    bonnes.next().is_none().then_some(&premiere.fiche.id)
}
