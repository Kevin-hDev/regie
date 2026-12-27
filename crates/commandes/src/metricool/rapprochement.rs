//! À quelle vidéo correspond une publication. Régie ne la relie seule que si une seule vidéo peut être la sienne ; sinon elle demande.
use super::liens::numero;
use crate::horloge::instant;
use crate::recherche::plie;
use regie_formats::{CopieMetricool, EtatPublication, Fiche, Id, PublicationLue, PublicationReseau, Reliee, Reseau, Sortie};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

/// Deux textes plus courts se ressemblent par hasard.
const TEXTE_COMMUN: usize = 40;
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
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| !occupee(reseau, sortie, lue, ici) && (proche(&sortie.sortie_le) || proche(&sortie.prevue_le)))
    }

    fn a_le_lien(&self, lue: &PublicationLue) -> bool {
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| numero(reseau, &ici.lien).is_some_and(|n| numero(reseau, &sortie.lien) == Some(n)))
    }

    /// Une autre publication tient déjà la place sur l'un de ces réseaux.
    fn est_prise(&self, lue: &PublicationLue) -> bool {
        let autre = |reseau, sortie: &Sortie, ici: &PublicationReseau| !sortie.lien.is_empty() && numero(reseau, &sortie.lien) != numero(reseau, &ici.lien);
        sorties(&self.fiche, lue).any(|(reseau, sortie, ici)| ici.etat != EtatPublication::Echouee && (autre(reseau, sortie, ici) || occupee(reseau, sortie, lue, ici)))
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

/// Le même texte, ou l'un avec un seul morceau de plus que l'autre : une phrase ajoutée au moment de publier, des mots-clés retirés.
fn memes(un: &str, autre: &str) -> bool {
    let court = un.len().min(autre.len());
    let pareils = |a: &mut dyn Iterator<Item = u8>, b: &mut dyn Iterator<Item = u8>| a.zip(b).take_while(|(a, b)| a == b).count();
    let (debut, fin) = (pareils(&mut un.bytes(), &mut autre.bytes()), pareils(&mut un.bytes().rev(), &mut autre.bytes().rev()));
    court > 0 && (un == autre || (court >= TEXTE_COMMUN && debut + fin >= court))
}

fn sorties<'a>(fiche: &'a Fiche, lue: &'a PublicationLue) -> impl Iterator<Item = (Reseau, &'a Sortie, &'a PublicationReseau)> {
    lue.reseaux.iter().filter_map(|(reseau, ici)| Some((*reseau, fiche.sorties.get(reseau)?, ici)))
}

pub(super) fn autre_lien(reseau: Reseau, sortie: &Sortie, ici: &PublicationReseau) -> bool {
    matches!((numero(reseau, &sortie.lien), numero(reseau, &ici.lien)), (Some(a), Some(b)) if a != b)
}

/// La vidéo y est déjà sortie, par une autre publication.
fn occupee(reseau: Reseau, sortie: &Sortie, lue: &PublicationLue, ici: &PublicationReseau) -> bool {
    autre_lien(reseau, sortie, ici) || (ici.etat == EtatPublication::Programmee && sortie.sortie_le.as_deref().is_some_and(|le| !meme_moment(le, &lue.le)))
}

/// Les sorties de la fiche là où va cette publication, sans leurs relevés ; vides là où il n'y en a pas.
pub(super) fn notees(fiche: &Fiche, lue: &PublicationLue) -> BTreeMap<Reseau, Sortie> {
    let nue = |reseau| Sortie { releves: Vec::new(), ..fiche.sorties.get(reseau).cloned().unwrap_or_default() };
    lue.reseaux.keys().map(|reseau| (*reseau, nue(reseau))).collect()
}

/// La fiche fait foi : annulée ou corrigée par l'utilisateur, la sortie n'y est plus, et la publication attend à nouveau sa vidéo.
pub(super) fn tient(fiche: &Fiche, reliee: &Reliee, lue: &PublicationLue) -> bool {
    let ici = notees(fiche, lue);
    let mut avant = reliee.avant.iter().filter_map(|(reseau, avant)| Some(ici.get(reseau)? == avant)).peekable();
    let annulee = avant.peek().is_some() && avant.all(|revenue| revenue);
    !annulee && sorties(fiche, lue).any(|(reseau, sortie, ici)| datee(sortie) && !autre_lien(reseau, sortie, ici))
}

fn datee(sortie: &Sortie) -> bool {
    sortie.prevue_le.is_some() || sortie.sortie_le.is_some()
}

/// Reportée à l'instant : a-t-elle vraiment trouvé sa place dans la fiche ?
pub(super) fn a_pris_place(fiche: &Fiche, lue: &PublicationLue) -> bool {
    sorties(fiche, lue).any(|(reseau, sortie, ici)| ici.etat != EtatPublication::Echouee && datee(sortie) && !occupee(reseau, sortie, lue, ici))
}

/// Les réseaux où elle prend la place de la vidéo. Là où elle a échoué, la place reste libre pour une autre.
pub(super) fn places(lue: &PublicationLue) -> impl Iterator<Item = Reseau> + '_ {
    lue.reseaux.iter().filter(|(_, ici)| ici.etat != EtatPublication::Echouee).map(|(reseau, _)| *reseau)
}

/// Pas partie : elle n'est la sortie d'aucune vidéo.
pub(super) fn est_partie(lue: &PublicationLue) -> bool {
    places(lue).next().is_some()
}

/// Metricool la dit partie, mais n'en a aucun lien : un brouillon, ou une publication retirée depuis. Elle prendrait la place de la vraie.
fn sans_trace(lue: &PublicationLue) -> bool {
    lue.reseaux.values().all(|ici| ici.etat != EtatPublication::Programmee && ici.lien.is_empty())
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
    for (cle, reliee) in &copie.reliees {
        if let Some((lue, connue)) = copie.publications.get(cle).zip(par_id.get(&reliee.video)) {
            if tient(&connue.fiche, reliee, lue) {
                prises.extend(places(lue).map(|r| (&connue.fiche.id, r)));
            }
        }
    }
    let mut rendu = Rapprochement::default();
    let mut par_texte = Vec::new();
    // Deux publications pour la même place : le lien l'emporte sur le texte ; entre deux textes, l'utilisateur dit laquelle.
    let mut demandes: HashMap<(&Id, Reseau), usize> = HashMap::new();
    let mut demander = |video, lue| places(lue).for_each(|r| *demandes.entry((video, r)).or_default() += 1);
    for (cle, lue) in copie.publications.iter().filter(|(cle, lue)| !copie.ecartees.contains(*cle) && est_partie(lue) && !sans_trace(lue)) {
        let deja = copie.reliees.get(cle);
        if deja.is_some_and(|reliee| par_id.get(&reliee.video).is_some_and(|c| tient(&c.fiche, reliee, lue))) {
            continue;
        }
        let libre = |c: &Connue| places(lue).all(|r| !prises.contains(&(&c.fiche.id, r)));
        let lien = seule(connues, |c| c.a_le_lien(lue) && libre(c));
        let (titre, texte) = (lettres(&lue.titre), lettres(&lue.texte));
        let ecrite = || seule(connues, |c| c.a_le_texte(&titre, &texte) && !c.est_prise(lue) && libre(c));
        if let Some(video) = lien.filter(|_| deja.is_none()) {
            demander(video, lue);
            rendu.sures.insert(cle.clone(), video.clone());
        } else if let Some(video) = ecrite() {
            demander(video, lue);
            par_texte.push((cle, lue, video, deja.is_none()));
        } else if let Some(video) = lien.or_else(|| seule(connues, |c| c.sort_au_moment_de(lue) && libre(c))) {
            rendu.proposees.insert(cle.clone(), video.clone());
        }
    }
    for (cle, lue, video, seule) in par_texte {
        let sure = seule && places(lue).all(|r| demandes.get(&(video, r)) == Some(&1));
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
