//! Chaque action vers son domaine. Ce qui a changé est annoncé ensuite.
use crate::etat::Etat;
use crate::erreurs::refus;
use crate::{demarrage, historique, retours, textes, videos, Lieux};
use regie_formats::{Action, CodeErreur, Erreur, Evenement, Reponse};

pub(crate) fn aiguiller(etat: &mut Etat, lieux: &Lieux, version: &str, action: Action) -> Result<Reponse, Erreur> {
    let donnees = &lieux.donnees;
    let sources = etat.sources();
    let reponse = match action {
        Action::Demarrage {} => Reponse::Demarrage(demarrage::demarrage(etat, lieux, version)?),
        Action::ChoisirAtelier { lieu, modele } => Reponse::ChoisirAtelier(demarrage::choisir_atelier(etat, lieux, &lieu, modele)?),
        Action::RetrouverAtelier { lieu } => Reponse::RetrouverAtelier(demarrage::retrouver_atelier(etat, lieux, &lieu)?),
        Action::ChangerListes { listes } => Reponse::ChangerListes(videos::changer_listes(etat.atelier(donnees)?, listes)?),
        Action::RetirerSource { source } => Reponse::RetirerSource(videos::retirer_source(etat.atelier(donnees)?, source)?),
        Action::Classer { videos: v, etape } => Reponse::Classer(videos::classer(etat.atelier(donnees)?, v, etape)?),
        Action::Renommer { video, titre } => Reponse::Renommer(videos::renommer(etat.atelier(donnees)?, video, titre)?),
        Action::Designer { video, role, chemin } => Reponse::Designer(videos::designer(etat.atelier(donnees)?, &sources, video, role, chemin)?),
        Action::RetirerVideos { videos: v } => Reponse::RetirerVideos(videos::retirer(etat.atelier(donnees)?, v)?),
        Action::AjouterRetour { video, instant_s, texte, point } => Reponse::AjouterRetour(retours::ajouter(etat.atelier(donnees)?, &video, instant_s, texte, point)?),
        Action::ModifierRetour { video, retour, texte, etat: e, reponse } => Reponse::ModifierRetour(retours::modifier(etat.atelier(donnees)?, &video, &retour, texte, e, reponse)?),
        Action::RetirerRetour { video, retour } => Reponse::RetirerRetour(retours::retirer(etat.atelier(donnees)?, &video, &retour)?),
        Action::LireTexte { video, chemin } => Reponse::LireTexte(textes::lire(etat.atelier(donnees)?, &sources, &video, &chemin)?),
        Action::LireVersion { video, chemin, version } => Reponse::LireVersion(textes::lire_version(etat.atelier(donnees)?, &video, &chemin, &version)?),
        Action::EcrireTexte { video, chemin, contenu, empreinte } => Reponse::EcrireTexte(textes::ecrire_texte(etat.atelier(donnees)?, &sources, &video, &chemin, &contenu, &empreinte)?),
        Action::CreerTexte { video, nom, role } => Reponse::CreerTexte(textes::creer(etat.atelier(donnees)?, &sources, &video, &nom, role)?),
        Action::Historique {} => Reponse::Historique(historique::liste(etat.atelier(donnees)?, &sources)?),
        Action::Annuler { action } => Reponse::Annuler(historique::annuler(etat.atelier(donnees)?, &sources, action)?),
        // Écrites par la tâche suivante.
        Action::Videos {}
        | Action::Video { .. }
        | Action::Rechercher { .. }
        | Action::Travaux {}
        | Action::ExaminerSource { .. }
        | Action::AjouterSource { .. }
        | Action::RetrouverSource { .. }
        | Action::RelireSources {}
        | Action::ExaminerDepot { .. }
        | Action::CopierDansAtelier { .. }
        | Action::PreparerLecture { .. }
        | Action::ArreterTravail { .. }
        | Action::EssayerExemple {}
        | Action::QuitterExemple {} => return Err(refus(CodeErreur::Interne, "Cette action n'est pas encore disponible dans Régie.")),
    };
    annoncer(etat, &reponse);
    Ok(reponse)
}

fn annoncer(etat: &mut Etat, reponse: &Reponse) {
    let evenement = match reponse {
        Reponse::ChangerListes(f) | Reponse::RetirerSource(f) if f.action.is_some() => Evenement::Atelier,
        Reponse::Classer(f) | Reponse::Renommer(f) | Reponse::Designer(f) | Reponse::RetirerVideos(f) | Reponse::AjouterRetour(f) | Reponse::ModifierRetour(f) | Reponse::RetirerRetour(f) if f.action.is_some() => Evenement::Videos { videos: None },
        Reponse::CreerTexte(_) | Reponse::EcrireTexte(regie_formats::TexteEcrit::Ecrit { .. }) => Evenement::Videos { videos: None },
        Reponse::Annuler(a) => {
            etat.annonces.push(Evenement::Atelier);
            Evenement::Videos { videos: a.video.clone().map(|v| vec![v]) }
        }
        _ => return,
    };
    etat.annonces.push(evenement);
}
