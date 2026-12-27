//! `questions/<id>.json` : ce que les IA demandent à l'utilisateur. Elles s'écrivent par `historique`, comme les fiches.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::fiches::{self, Rangee, Rangees};
use crate::historique::{Changement, Defaire};
use crate::horloge::{id_date, maintenant};
use crate::videos::fait;
use regie_formats::bornes::{QUESTIONS_MAX, QUESTIONS_OCTETS, QUESTION_OCTETS};
use regie_formats::{CodeErreur, Erreur, Fait, Id, Question, VERSION_QUESTION};

pub(crate) fn chemin(id: &Id) -> String {
    fiches::chemin_de::<Question>(id)
}

fn trouver(atelier: &Atelier, id: &Id) -> Result<Question, Erreur> {
    atelier.questions.par_id.get(id).cloned().ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Cette question n'est plus là.")))
}

/// La plus ancienne d'abord : elle attend depuis plus longtemps.
pub(crate) fn lister(atelier: &Atelier) -> Vec<Question> {
    let mut questions: Vec<Question> = atelier.questions.par_id.values().cloned().collect();
    questions.sort_by(|a, b| (&a.creee_le, &a.id).cmp(&(&b.creee_le, &b.id)));
    questions
}

/// Une IA qui repasse chaque nuit reposerait la même : celle qui attend déjà suffit.
pub(crate) fn poser(atelier: &mut Atelier, texte: String, video: Option<Id>, choix: Vec<String>) -> Result<Fait, Erreur> {
    if let Some(video) = &video {
        atelier.video(video)?;
    }
    if atelier.questions.par_id.values().any(|q| q.attend() && q.texte == texte && q.video == video) {
        return Ok(Fait { action: None });
    }
    let (id, le) = (id_date(), maintenant());
    let question = Question { version: VERSION_QUESTION, id: id.clone(), revision: 0, texte, video, choix, reponse: String::new(), creee_le: le.clone(), modifiee_le: le };
    fait(atelier, dit!("Question posée").into(), None, vec![Changement::Question(id, Some(Box::new(question)))])
}

pub(crate) fn repondre(atelier: &mut Atelier, id: Id, reponse: String) -> Result<Fait, Erreur> {
    let question = trouver(atelier, &id)?;
    if question.reponse == reponse {
        return Ok(Fait { action: None });
    }
    fait(atelier, dit!("Réponse donnée à une IA").into(), None, vec![Changement::Question(id, Some(Box::new(Question { reponse, ..question })))])
}

pub(crate) fn retirer(atelier: &mut Atelier, questions: Vec<Id>) -> Result<Fait, Erreur> {
    for id in &questions {
        trouver(atelier, id)?;
    }
    let phrase = if questions.len() == 1 { dit!("Question retirée").to_owned() } else { dit!("{} questions retirées", questions.len()) };
    fait(atelier, phrase, None, questions.into_iter().map(|id| Changement::Question(id, None)).collect())
}

impl Rangee for Question {
    const DOSSIER: &'static str = "questions";
    const VERSION: u32 = VERSION_QUESTION;
    const OCTETS: u64 = QUESTION_OCTETS;
    const OCTETS_EN_TOUT: u64 = QUESTIONS_OCTETS;
    const NOMBRE: usize = QUESTIONS_MAX;
    fn illisible() -> &'static str {
        dit!("Cette question est illisible. Récupère une copie de sauvegarde du dossier de Régie.")
    }
    fn trop_lourdes() -> &'static str {
        dit!("Les questions contiennent trop de texte en tout. Retires-en, puis recommence.")
    }

    fn trop_nombreuses() -> String {
        dit!("Régie garde {QUESTIONS_MAX} questions au plus. Retire celles qui ont leur réponse, puis recommence.")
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
        Defaire::Question { id, avant, apres }
    }

    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self> {
        &mut atelier.questions
    }
}
