//! Le calendrier, les chiffres et les idées de l'exemple : tout y est inventé.
use crate::horloge::{date, millis};
use crate::Regie;
use regie_langues::dit;
use regie_formats::{Action, Chiffres, Erreur, GenreIdee, Id, Note, Reseau};

const HEURE_MS: u64 = 3_600_000;
const JOUR_MS: u64 = 24 * HEURE_MS;

fn idees() -> [(GenreIdee, &'static str, &'static str, &'static str); 3] {
    [
        (GenreIdee::Idee, dit!("Un légume prêt en moins d'un mois"), dit!("Montrer le pot le premier jour, puis le même pot à la récolte."), dit!("débuter")),
        (GenreIdee::Idee, dit!("Sauver les tomates restées vertes"), dit!("Avec une pomme, dans un sac en papier. Compter les jours."), dit!("tomates")),
        (GenreIdee::Accroche, dit!("Tu arroses trop, et ta plante essaie de te le dire."), "dit!(", ")arrosage"),
    ]
}

/// Une sortie prévue pour celle qui est prête, une sortie et deux relevés pour celle qui est publiée.
pub(super) fn remplir(regie: &Regie, prete: &Id, publiee: &Id) -> Result<(), Erreur> {
    for (genre, phrase, notes, etiquette) in idees() {
        regie.agir(Action::EcrireIdee { idee: None, note: Note { genre, phrase: phrase.into(), notes: notes.into(), etiquettes: [etiquette.into()].into(), lien: String::new() } })?;
    }
    let idee = regie.etat()?.atelier(&regie.lieux.donnees)?.idees.par_id.values().find(|i| i.note.phrase == idees()[0].1).map(|i| i.id.clone());
    regie.agir(Action::Rattacher { video: prete.clone(), idee, accroche: None })?;

    // À l'heure juste, comme on la choisit dans un calendrier.
    let heure = millis() / HEURE_MS * HEURE_MS;
    regie.agir(Action::Planifier { video: prete.clone(), reseaux: [Reseau::Tiktok, Reseau::Instagram].into(), le: Some(date(heure + 3 * JOUR_MS)) })?;
    let sortie = heure - 20 * JOUR_MS;
    regie.agir(Action::Constater { video: publiee.clone(), le: Some(date(sortie)), liens: [(Reseau::Tiktok, String::new())].into() })?;
    let releves = [
        (1, Chiffres { vues: Some(640), jaime: Some(41), commentaires: Some(3), partages: Some(5), ..Default::default() }),
        (7, Chiffres { vues: Some(2_310), jaime: Some(168), commentaires: Some(12), partages: Some(27), enregistrements: Some(54), ..Default::default() }),
    ];
    for (jours, chiffres) in releves {
        regie.agir(Action::NoterChiffres { video: publiee.clone(), reseau: Reseau::Tiktok, releve: None, le: date(sortie + jours * JOUR_MS), chiffres })?;
    }
    Ok(())
}
