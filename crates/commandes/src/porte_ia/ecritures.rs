//! Les huit écritures d'une IA. Chacune passe par `Regie::agir`, s'annonce à l'écran, et s'annule comme celles de l'utilisateur.
use super::lectures::{de_la_video, imprevue};
use super::prendre;
use crate::erreurs::{ranger_plus_tard, refus};
use crate::historique::{self, Defaire, Entree};
use crate::reperes::empreinte;
use crate::sources::SCRIPT;
use crate::Regie;
use regie_formats::{Action, Chiffres, CodeErreur, Erreur, Etape, EtatRetour, Evenement, Fait, Genre, Id, ListeEtapes, Note, Reponse, Reseau, Role, TexteEcrit};
use serde_json::{json, Value};
use std::time::Instant;

fn demande_invalide(phrase: &str) -> Erreur {
    refus(CodeErreur::DemandeInvalide, phrase)
}

/// Une IA ne supprime rien : vider un texte en serait une façon.
fn rempli(texte: &str) -> Result<(), Erreur> {
    if texte.trim().is_empty() {
        return Err(demande_invalide("Ce texte est vide, et une IA n'efface rien. Écris ce qu'il doit dire, ou laisse l'utilisateur le vider dans Régie."));
    }
    Ok(())
}

pub(super) struct Faite {
    /// Son action dans l'historique : de quoi le dire, et l'annuler. `None` : l'utilisateur vient de l'oublier, ou de l'effacer.
    entree: Option<Entree>,
    /// Ce qu'elle a créé : le champ qui le dit, et de quoi le désigner.
    cree: Option<(&'static str, Value)>,
}

/// `None` : rien n'a changé.
type Ecriture = Result<Option<Faite>, Erreur>;

/// Seule une écriture faite compte dans le rythme.
pub(super) fn rendre(regie: &Regie, faite: Option<Faite>) -> Value {
    let Some(Faite { entree, cree }) = faite else { return json!({ "fait": false }) };
    prendre(&regie.porte_ia.rythme).compter(Instant::now());
    let mut rendu = json!({ "fait": true, "quoi": entree.as_ref().map(|e| &e.quoi) });
    if let Some((champ, valeur)) = cree {
        rendu[champ] = valeur;
    }
    if let Some(entree) = entree {
        if let [Defaire::Idee { id, .. }] = &entree.defaire[..] {
            rendu["idee"] = json!(id);
        }
        regie.annonces.dire(Evenement::ParIa { quoi: entree.quoi, video: entree.video, action: entree.id });
    }
    rendu
}

/// L'écriture est faite : ne pas retrouver son action se note, et ne la rend pas ratée.
fn retrouver(regie: &Regie, voulue: impl Fn(&Entree) -> bool) -> Option<Entree> {
    let trouvee = regie.etat().and_then(|mut etat| historique::derniere_d_une_ia(etat.atelier(&regie.lieux.donnees)?, voulue));
    trouvee.unwrap_or_else(|panne| {
        ranger_plus_tard(Err(panne));
        None
    })
}

fn noter(regie: &Regie, action: Action) -> Ecriture {
    use Reponse::{Classer, Designer, EcrireIdee, EcrireLegende, ModifierRetour, NoterChiffres};
    let (ModifierRetour(Fait { action }) | EcrireIdee(Fait { action }) | EcrireLegende(Fait { action }) | NoterChiffres(Fait { action }) | Designer(Fait { action }) | Classer(Fait { action })) = regie.agir(action)? else { return Err(imprevue()) };
    Ok(action.map(|id| Faite { entree: retrouver(regie, |e| e.id == id), cree: None }))
}

pub(super) fn creer(regie: &Regie, titre: String, idee: Option<Id>) -> Ecriture {
    let liste = regie.etat()?.atelier(&regie.lieux.donnees)?.fiche.listes.first().map(|l| l.id.clone()).ok_or_else(imprevue)?;
    let Reponse::CreerVideo(creee) = regie.agir(Action::CreerVideo { titre, liste, idee, accroche: None, source: None })? else { return Err(imprevue()) };
    Ok(Some(Faite { entree: retrouver(regie, |e| e.id == creee.action), cree: Some(("video", json!(creee.video))) }))
}

/// Dire une vidéo en ligne ou abandonnée, ou revenir dessus, reste à l'utilisateur.
pub(super) fn etape(regie: &Regie, video: Id, voulue: &str) -> Ecriture {
    let etape = {
        let mut etat = regie.etat()?;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let la_sienne = match &atelier.video(&video)?.etape {
            Etape::EnCours { liste, .. } => Some(liste),
            Etape::ATrier => None,
            Etape::Publiee | Etape::Abandonnee => return Err(demande_invalide("L'utilisateur a rangé cette vidéo : en ligne ou abandonnée, son étape ne se change que dans Régie.")),
        };
        // Deux listes peuvent avoir une étape du même nom : celle où est la vidéo passe d'abord.
        let mut listes: Vec<&ListeEtapes> = atelier.fiche.listes.iter().collect();
        listes.sort_by_key(|l| Some(&l.id) != la_sienne);
        let nommee = |l: &&ListeEtapes| l.etapes.iter().find(|e| e.nom == voulue).map(|e| Etape::EnCours { liste: l.id.clone(), etape: e.id.clone() });
        listes.iter().find_map(nommee)
    };
    let etape = etape.ok_or_else(|| demande_invalide("Une IA ne met une vidéo qu'à une étape de fabrication. Prends son nom dans lire_videos : « À trier », « En ligne » et « Abandonnée » restent à l'utilisateur."))?;
    noter(regie, Action::Classer { videos: vec![video], etape })
}

pub(super) fn retour(regie: &Regie, video: Id, retour: Id, reponse: String, fait: bool) -> Ecriture {
    rempli(&reponse)?;
    noter(regie, Action::ModifierRetour { video, retour, texte: None, etat: fait.then_some(EtatRetour::Fait), reponse: Some(reponse) })
}

pub(super) fn idee(regie: &Regie, note: Note) -> Ecriture {
    noter(regie, Action::EcrireIdee { idee: None, note })
}

pub(super) fn legende(regie: &Regie, video: Id, reseau: Reseau, texte: String) -> Ecriture {
    rempli(&texte)?;
    noter(regie, Action::EcrireLegende { video, reseau, texte })
}

pub(super) fn chiffres(regie: &Regie, video: Id, reseau: Reseau, le: String, chiffres: Chiffres) -> Ecriture {
    noter(regie, Action::NoterChiffres { video, reseau, releve: None, le, chiffres })
}

pub(super) fn version(regie: &Regie, video: Id, chemin: String) -> Ecriture {
    let fichier = de_la_video(regie, &video, &chemin)?;
    if !matches!(fichier.genre, Genre::Video | Genre::Son) {
        return Err(demande_invalide("Ce fichier ne se regarde pas et ne s'écoute pas. Prends une vidéo, ou le son d'un podcast."));
    }
    noter(regie, Action::Designer { video, role: Role::Regarder, chemin: Some(fichier.chemin) })
}

/// Le fichier de ce rôle, tel que la fiche le désigne.
fn designe(regie: &Regie, video: &Id, role: Role) -> Result<Option<String>, Erreur> {
    let mut etat = regie.etat()?;
    Ok(etat.atelier(&regie.lieux.donnees)?.video(video)?.pieces.get(&role).map(|piece| piece.chemin.clone()))
}

/// Les autres textes d'un dossier, notes ou sources, ne sont pas à récrire : seuls ceux que l'utilisateur a désignés le sont.
pub(super) fn script(regie: &Regie, video: Id, chemin: String, contenu: String, empreinte: Option<String>) -> Ecriture {
    rempli(&contenu)?;
    if designe(regie, &video, Role::Script)?.as_ref() != Some(&chemin) && designe(regie, &video, Role::Legende)?.as_ref() != Some(&chemin) {
        return Err(demande_invalide("Une IA n'écrit que dans le script ou la légende d'une vidéo. Demande à l'utilisateur de désigner ce fichier dans Régie."));
    }
    let empreinte = empreinte.ok_or_else(|| demande_invalide("Lis d'abord ce texte en entier avec lire_texte, puis donne l'empreinte de cette lecture."))?;
    ecrire(regie, video, chemin, contenu, empreinte)
}

fn ecrire(regie: &Regie, video: Id, chemin: String, contenu: String, lue: String) -> Ecriture {
    let ecrit = regie.agir(Action::EcrireTexte { video: video.clone(), chemin: chemin.clone(), contenu, empreinte: lue.clone() })?;
    match ecrit {
        Reponse::EcrireTexte(TexteEcrit::Ecrit { empreinte }) if empreinte == lue => Ok(None),
        Reponse::EcrireTexte(TexteEcrit::Ecrit { empreinte }) => {
            let la_sienne = |d: &Defaire| matches!(d, Defaire::Texte { video: v, chemin: c, apres, .. } if *v == video && *c == chemin && *apres == empreinte);
            Ok(Some(Faite { entree: retrouver(regie, |e| e.defaire.iter().any(la_sienne)), cree: None }))
        }
        Reponse::EcrireTexte(TexteEcrit::ChangeAilleurs { .. }) => Err(refus(CodeErreur::ChangeAilleurs, "Ce texte a changé entre-temps. Relis-le, puis recommence.")),
        _ => Err(imprevue()),
    }
}

/// Deux actions : le fichier, puis ce qui s'y écrit. Si la seconde rate, la première s'annule : un script vide ferait croire qu'il est écrit.
pub(super) fn premier_script(regie: &Regie, video: Id, contenu: String) -> Ecriture {
    rempli(&contenu)?;
    if designe(regie, &video, Role::Script)?.is_some() {
        return Err(demande_invalide("Cette vidéo a déjà un script. Lis-le avec lire_texte, puis donne son chemin et son empreinte."));
    }
    let deja_la = |refus: Erreur| match refus.code {
        CodeErreur::DemandeInvalide => demande_invalide("Le dossier de cette vidéo a déjà un fichier script.txt. Demande à l'utilisateur de le désigner comme script dans Régie."),
        _ => refus,
    };
    let Reponse::CreerTexte(cree) = regie.agir(Action::CreerTexte { video: video.clone(), nom: SCRIPT.into(), role: Some(Role::Script) }).map_err(deja_la)? else { return Err(imprevue()) };
    let creation = retrouver(regie, |e| e.defaire.iter().any(|d| matches!(d, Defaire::Cree { video: v, chemin, .. } if *v == video && *chemin == cree.chemin)));
    match ecrire(regie, video, cree.chemin.clone(), contenu, empreinte(b"")) {
        Ok(ecrite) => Ok(Some(Faite { entree: ecrite.and_then(|e| e.entree).or(creation), cree: Some(("chemin", cree.chemin.into())) })),
        Err(echec) => {
            if let Some(creation) = creation {
                ranger_plus_tard(regie.agir(Action::Annuler { action: Some(creation.id) }).map(drop));
            }
            Err(echec)
        }
    }
}
