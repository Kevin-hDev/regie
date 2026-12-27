//! `idees/<id>.json` : les idées et les accroches. Elles s'écrivent par `historique`, comme les fiches.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::fiches::{self, Rangee, Rangees};
use crate::historique::{Changement, Defaire};
use crate::horloge::{id_date, maintenant};
use crate::videos::{changer, fait};
use regie_formats::bornes::{IDEES_MAX, IDEES_OCTETS, IDEE_OCTETS};
use regie_formats::{CodeErreur, Erreur, Fait, Fiche, GenreIdee, Id, Idee, IdeeVue, Note, VERSION_IDEE};
use std::collections::BTreeMap;

pub(crate) fn chemin(id: &Id) -> String {
    fiches::chemin_de::<Idee>(id)
}

fn introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette idée n'est plus là."))
}

/// La plus récente d'abord, avec les vidéos qui la désignent.
pub(crate) fn lister(atelier: &Atelier) -> Vec<IdeeVue> {
    let mut nees: BTreeMap<&Id, Vec<&Fiche>> = BTreeMap::new();
    for fiche in atelier.fiches.par_id.values() {
        let accroche = fiche.accroche.iter().filter(|a| fiche.idee.as_ref() != Some(*a));
        fiche.idee.iter().chain(accroche).for_each(|id| nees.entry(id).or_default().push(fiche));
    }
    let mut vues: Vec<IdeeVue> = atelier.idees.par_id.values().map(|idee| {
        let mut videos = nees.remove(&idee.id).unwrap_or_default();
        videos.sort_by(|a, b| b.creee_le.cmp(&a.creee_le));
        IdeeVue { idee: idee.clone(), videos: videos.into_iter().map(|f| f.id.clone()).collect() }
    }).collect();
    // Dans la même seconde, l'identifiant dit laquelle est venue après.
    vues.sort_by(|a, b| (&b.idee.creee_le, &b.idee.id).cmp(&(&a.idee.creee_le, &a.idee.id)));
    vues
}

/// « Idée ajoutée », « Accroche retirée ».
fn selon(genre: GenreIdee, idee: &'static str, accroche: &'static str) -> &'static str {
    match genre { GenreIdee::Idee => idee, GenreIdee::Accroche => accroche }
}

pub(crate) fn ecrire(atelier: &mut Atelier, idee: Option<Id>, note: Note) -> Result<Fait, Erreur> {
    let genre = note.genre;
    let (voulue, quoi) = match idee {
        Some(id) => {
            let avant = atelier.idees.par_id.get(&id).ok_or_else(introuvable)?;
            if avant.note == note {
                return Ok(Fait { action: None });
            }
            (Idee { note, ..avant.clone() }, selon(genre, dit!("Idée modifiée"), dit!("Accroche modifiée")))
        }
        None => {
            let le = maintenant();
            (Idee { version: VERSION_IDEE, id: id_date(), revision: 0, note, creee_le: le.clone(), modifiee_le: le }, selon(genre, dit!("Idée ajoutée"), dit!("Accroche ajoutée")))
        }
    };
    fait(atelier, quoi.into(), None, vec![Changement::Idee(voulue.id.clone(), Some(Box::new(voulue)))])
}

/// Les vidéos qui en viennent gardent son identifiant : annuler rend le lien avec elle.
pub(crate) fn retirer(atelier: &mut Atelier, idees: Vec<Id>) -> Result<Fait, Erreur> {
    let connues = idees.iter().map(|id| atelier.idees.par_id.get(id).ok_or_else(introuvable)).collect::<Result<Vec<_>, _>>()?;
    let quoi = match connues[..] {
        [seule] => selon(seule.note.genre, dit!("Idée retirée"), dit!("Accroche retirée")).into(),
        _ => dit!("{} idées retirées", idees.len()),
    };
    fait(atelier, quoi, None, idees.into_iter().map(|id| Changement::Idee(id, None)).collect())
}

/// Celle qu'une vidéo va désigner : encore là, et du genre attendu.
pub(crate) fn exiger<'a>(atelier: &'a Atelier, id: &Id, genre: GenreIdee) -> Result<&'a Idee, Erreur> {
    atelier.idees.par_id.get(id).filter(|i| i.note.genre == genre).ok_or_else(introuvable)
}

pub(crate) fn rattacher(atelier: &mut Atelier, video: &Id, idee: Option<Id>, accroche: Option<Id>) -> Result<Fait, Erreur> {
    let fiche = atelier.video(video)?;
    // Restée telle quelle, elle a pu être retirée depuis : cela n'empêche pas de changer l'autre.
    for (voulue, avant, genre) in [(&idee, &fiche.idee, GenreIdee::Idee), (&accroche, &fiche.accroche, GenreIdee::Accroche)] {
        if let Some(id) = voulue.as_ref().filter(|_| voulue != avant) {
            exiger(atelier, id, genre)?;
        }
    }
    changer(atelier, video, dit!("Origine de la vidéo changée"), |fiche| {
        (fiche.idee, fiche.accroche) = (idee, accroche);
        Ok(())
    })
}

impl Rangee for Idee {
    const DOSSIER: &'static str = "idees";
    const VERSION: u32 = VERSION_IDEE;
    const OCTETS: u64 = IDEE_OCTETS;
    const OCTETS_EN_TOUT: u64 = IDEES_OCTETS;
    const NOMBRE: usize = IDEES_MAX;
    fn illisible() -> &'static str {
        dit!("Cette idée est illisible. Récupère une copie de sauvegarde du dossier de Régie.")
    }
    fn trop_lourdes() -> &'static str {
        dit!("Tes idées contiennent trop de texte en tout. Raccourcis des notes ou retire des idées, puis recommence.")
    }

    fn trop_nombreuses() -> String {
        dit!("Régie garde {} {:03} idées au plus. Retires-en, puis recommence.", IDEES_MAX / 1_000, IDEES_MAX % 1_000)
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

    fn defaire(id: Id, avant: Option<Box<Self>>, apres: Option<String>) -> Defaire {
        Defaire::Idee { id, avant, apres }
    }

    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self> {
        &mut atelier.idees
    }
}
