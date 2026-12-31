//! Ce qu'une IA lit de l'atelier. Chaque champ est choisi : ni adresse de média, ni dossier de l'ordinateur, sauf celui que rend `dossier`.
use crate::atelier::D_UNE_VIDEO;
use crate::chemins::{morceau, Sorte};
use crate::erreurs::{disque, refus};
use crate::etapes::place;
use crate::noms::raccourcir;
use crate::reconnaitre::compose;
use crate::videos::est_un_dossier;
use crate::Regie;
use regie_formats::bornes::{IA_LIGNE_OCTETS, IA_RETOURS_MAX, IA_VIDEOS_PAGE};
use regie_formats::{Action, CodeErreur, Erreur, Etape, EtatRetour, Exigence, Fiche, FichierVu, Id, ListeEtapes, Manquant, Reponse, Retour, Role, Source};
use serde_json::{json, Value};
use std::io::ErrorKind;

const A_TRIER: &str = "À trier";
const EN_LIGNE: &str = "En ligne";
const ABANDONNEE: &str = "Abandonnée";
/// Dans une ligne, guillemets et retours à la ligne comptent double. Le reste de la réponse tient dans les mille octets laissés.
pub(super) const TEXTE_MAX: usize = IA_LIGNE_OCTETS / 2 - 1_000;

/// La réponse d'une autre action : impossible, chacune porte le nom de la sienne.
pub(super) fn imprevue() -> Erreur {
    refus(CodeErreur::Interne, "Régie n'a pas su répondre. Recommence.")
}

fn listes(regie: &Regie) -> Result<Vec<ListeEtapes>, Erreur> {
    Ok(regie.etat()?.atelier(&regie.lieux.donnees)?.fiche.listes.clone())
}

fn sources(regie: &Regie) -> Result<Vec<Source>, Erreur> {
    Ok(regie.etat()?.atelier(&regie.lieux.donnees)?.fiche.sources.clone())
}

/// Les mots de `ecrans/textes/videos.ts` : l'utilisateur et son IA parlent des mêmes étapes.
pub(super) fn nom_d_etape<'a>(etape: &Etape, listes: &'a [ListeEtapes]) -> &'a str {
    match etape {
        Etape::ATrier => A_TRIER,
        Etape::Publiee => EN_LIGNE,
        Etape::Abandonnee => ABANDONNEE,
        Etape::EnCours { .. } => place(etape, listes).map_or("En cours", |(liste, rang)| &liste.etapes[rang].nom),
    }
}

/// L'inverse de `nom_d_etape`. `d_abord` : la liste où chercher en premier.
pub(super) fn etape_nommee(listes: &[ListeEtapes], d_abord: Option<&Id>, nom: &str) -> Option<Etape> {
    let mut listes: Vec<&ListeEtapes> = listes.iter().collect();
    listes.sort_by_key(|l| Some(&l.id) != d_abord);
    let nommee = |l: &&ListeEtapes| l.etapes.iter().find(|e| e.nom == nom).map(|e| Etape::EnCours { liste: l.id.clone(), etape: e.id.clone() });
    listes.iter().find_map(nommee).or(match nom {
        A_TRIER => Some(Etape::ATrier),
        EN_LIGNE => Some(Etape::Publiee),
        ABANDONNEE => Some(Etape::Abandonnee),
        _ => None,
    })
}

/// Même origine que les étapes.
pub(super) fn manque(quoi: Exigence) -> &'static str {
    match quoi {
        Exigence::Video => "Vidéo à exporter",
        Exigence::Script => "Script à écrire",
        Exigence::Couverture => "Couverture à poser",
        Exigence::Legende => "Légende à écrire",
        Exigence::Musique => "Musique à régler",
        Exigence::AucunRetour => "Retours à traiter",
        Exigence::Controle => "Contrôle à passer",
    }
}

fn manques(manquants: &[Manquant]) -> Vec<&'static str> {
    manquants.iter().map(|m| manque(m.quoi)).collect()
}

pub(super) fn videos(regie: &Regie, etape: Option<String>, page: Option<u32>) -> Result<Value, Erreur> {
    let listes = listes(regie)?;
    let Reponse::Videos(mut vues) = regie.agir(Action::Videos {})? else { return Err(imprevue()) };
    let mut etapes = vec![A_TRIER];
    for nom in listes.iter().flat_map(|l| &l.etapes).map(|e| e.nom.as_str()).chain([EN_LIGNE, ABANDONNEE]) {
        if !etapes.contains(&nom) {
            etapes.push(nom);
        }
    }
    if let Some(voulue) = etape {
        vues.retain(|v| nom_d_etape(&v.etape, &listes) == voulue);
        if vues.is_empty() && !etapes.contains(&voulue.as_str()) {
            return Err(refus(CodeErreur::Introuvable, "Aucune étape ne porte ce nom. Demande lire_videos sans étape : la réponse donne leurs noms."));
        }
    }
    let page = page.unwrap_or(1).max(1);
    let pages = vues.len().div_ceil(IA_VIDEOS_PAGE).max(1);
    let montrees = vues.iter().skip((page as usize - 1).saturating_mul(IA_VIDEOS_PAGE)).take(IA_VIDEOS_PAGE);
    let sources = sources(regie)?;
    let source = |id: &Id| sources.iter().find(|s| s.id == *id).map(|s| s.nom.as_str());
    let montrees = montrees.map(|v| {
        let sorties: Vec<Value> = v.sorties.iter().map(|s| json!({ "reseau": s.reseau, "prevue_le": s.prevue_le, "sortie_le": s.sortie_le })).collect();
        json!({ "video": v.id, "titre": v.titre, "source": source(&v.source), "dossier": v.dossier, "etape": nom_d_etape(&v.etape, &listes), "manques": manques(&v.manque), "retours_ouverts": v.retours_ouverts, "sorties": sorties })
    });
    Ok(json!({ "page": page, "pages": pages, "etapes": etapes, "videos": montrees.collect::<Vec<_>>() }))
}

pub(super) fn video(regie: &Regie, video: Id) -> Result<Value, Erreur> {
    let listes = listes(regie)?;
    let Reponse::Video(detail) = regie.agir(Action::Video { video })? else { return Err(imprevue()) };
    let (vue, fiche) = (&detail.vue, &detail.fiche);
    // Seul le fichier que Régie joue est mesuré.
    let joue = [Role::Regarder, Role::Finale].iter().find_map(|role| fiche.pieces.get(role)).map(|piece| &piece.chemin);
    let duree = |chemin: &String| vue.mesures.as_ref().filter(|_| joue == Some(chemin)).map(|m| m.duree_s);
    let fichiers: Vec<Value> = detail.fichiers.iter().map(|f| json!({ "chemin": f.chemin, "role": f.role, "duree_s": duree(&f.chemin) })).collect();
    let retours: Vec<Value> = fiche.retours.iter().map(|r| json!({ "retour": r.id, "instant_s": r.instant_s, "texte": r.texte, "etat": r.etat, "reponse": r.reponse, "cree_le": r.cree_le })).collect();
    let controle: Option<Vec<Value>> = detail.controle.as_ref().map(|c| c.points.iter().map(|p| json!({ "sujet": p.sujet, "etat": p.etat, "constats": p.constats })).collect());
    let releves = |s: &regie_formats::Sortie| s.releves.iter().map(|r| json!({ "le": r.le, "chiffres": r.chiffres })).collect::<Vec<_>>();
    let sorties: Vec<Value> = fiche.sorties.iter().map(|(reseau, s)| json!({ "reseau": reseau, "prevue_le": s.prevue_le, "sortie_le": s.sortie_le, "releves": releves(s) })).collect();
    Ok(json!({
        "titre": vue.titre, "etape": nom_d_etape(&vue.etape, &listes), "manques": manques(&vue.manque), "fichiers": fichiers, "tronque": detail.tronque,
        "legendes": fiche.legendes, "retours": retours, "controle": controle, "sorties": sorties,
    }))
}

/// L'IA y dépose elle-même ce qu'elle fabrique : Régie n'y est pour rien, et ne peut pas l'annuler. `places` : ses sous-dossiers.
pub(super) fn dossier(regie: &Regie, video: Id) -> Result<Value, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let fiche = atelier.video(&video)?.clone();
    if !atelier.fiche.sources.iter().any(|s| s.id == fiche.source && est_un_dossier(&fiche, s)) {
        // Le dossier autour est à toutes les vidéos : un film de plus y en serait une nouvelle.
        return Err(refus(CodeErreur::DemandeInvalide, "Cette vidéo est un seul fichier, sans dossier à elle. Range ailleurs ce que tu fabriques, ou crée une vidéo avec creer_video."));
    }
    let dossier = etat.sources().fichier(&fiche, &fiche.dossier)?;
    let places: Vec<&str> = D_UNE_VIDEO.into_iter().filter(|nom| morceau(&dossier, nom, Sorte::Dossier).is_ok_and(|p| p.is_dir())).collect();
    let dossier = dossier.to_str().ok_or_else(|| disque(ErrorKind::InvalidData.into()))?;
    Ok(json!({ "dossier": dossier, "places": places }))
}

pub(super) fn retours(regie: &Regie, video: Option<Id>) -> Result<Value, Erreur> {
    let mut etat = regie.etat()?;
    let atelier = etat.atelier(&regie.lieux.donnees)?;
    let fiches: Vec<&Fiche> = match &video {
        Some(video) => vec![atelier.video(video)?],
        None => atelier.fiches.par_id.values().collect(),
    };
    let mut ouverts: Vec<(&Fiche, &Retour)> = fiches.into_iter().flat_map(|f| f.retours.iter().filter(|r| r.etat == EtatRetour::Ouvert).map(move |r| (f, r))).collect();
    ouverts.sort_by(|a, b| a.1.cree_le.cmp(&b.1.cree_le));
    let reste = ouverts.len().saturating_sub(IA_RETOURS_MAX);
    let montres = ouverts.iter().take(IA_RETOURS_MAX).map(|(f, r)| json!({ "video": f.id, "titre": f.titre, "retour": r.id, "instant_s": r.instant_s, "texte": r.texte, "cree_le": r.cree_le }));
    Ok(json!({ "retours": montres.collect::<Vec<_>>(), "reste": reste }))
}

/// L'utilisateur ouvre tout ce que sa source contient. Une IA trompée par un texte piégé, elle, ne sort pas des fichiers de cette vidéo.
pub(super) fn de_la_video(regie: &Regie, video: &Id, chemin: &str) -> Result<FichierVu, Erreur> {
    let Reponse::Video(detail) = regie.agir(Action::Video { video: video.clone() })? else { return Err(imprevue()) };
    let voulu = compose(chemin);
    detail.fichiers.into_iter().find(|f| compose(&f.chemin) == voulu).ok_or_else(|| refus(CodeErreur::DemandeInvalide, "Ce fichier n'est pas à cette vidéo. Prends un chemin que lire_video donne."))
}

pub(super) fn texte(regie: &Regie, video: Id, chemin: String) -> Result<Value, Erreur> {
    let chemin = de_la_video(regie, &video, &chemin)?.chemin;
    let Reponse::LireTexte(lu) = regie.agir(Action::LireTexte { video, chemin })? else { return Err(imprevue()) };
    let contenu = raccourcir(&lu.contenu, TEXTE_MAX);
    let tronque = contenu.len() < lu.contenu.len();
    // Sans empreinte, ce qui n'a été lu qu'à moitié ne se réécrit pas : la fin serait perdue.
    Ok(json!({ "contenu": contenu, "empreinte": (!tronque).then_some(lu.empreinte), "tronque": tronque }))
}

pub(super) fn paroles(regie: &Regie, video: Id) -> Result<Value, Erreur> {
    let Reponse::Paroles(vues) = regie.agir(Action::Paroles { video })? else { return Err(imprevue()) };
    let du_montage = vues.du_montage.is_some();
    let phrases = vues.du_montage.or(vues.ecoute.map(|e| e.phrases));
    let phrases = phrases.map(|p| p.iter().map(|p| json!({ "debut_s": p.debut_s, "fin_s": p.fin_s, "texte": p.texte() })).collect::<Vec<_>>());
    Ok(json!({ "phrases": phrases, "du_montage": du_montage }))
}

pub(super) fn erreurs(regie: &Regie) -> Result<Value, Erreur> {
    let Reponse::Lecons(lecons) = regie.agir(Action::Lecons {})? else { return Err(imprevue()) };
    let erreurs = lecons.iter().map(|l| json!({ "phrase": l.lecon.consigne.phrase, "verification": l.lecon.consigne.verification, "exemple": l.exemple, "revenue_dans": l.revenue_dans }));
    Ok(json!({ "erreurs": erreurs.collect::<Vec<_>>() }))
}

pub(super) fn automations(regie: &Regie) -> Result<Value, Erreur> {
    let Reponse::Automations(vues) = regie.agir(Action::Automations {})? else { return Err(imprevue()) };
    Ok(json!({ "automations": vues.liste, "fewchat": vues.fewchat }))
}

pub(super) fn idees(regie: &Regie) -> Result<Value, Erreur> {
    let Reponse::Idees(idees) = regie.agir(Action::Idees {})? else { return Err(imprevue()) };
    let idees = idees.iter().map(|i| json!({ "idee": i.idee.id, "note": i.idee.note, "creee_le": i.idee.creee_le, "videos": i.videos }));
    Ok(json!({ "idees": idees.collect::<Vec<_>>() }))
}

pub(super) fn chiffres(regie: &Regie) -> Result<Value, Erreur> {
    let Reponse::Chiffres(lignes) = regie.agir(Action::Chiffres {})? else { return Err(imprevue()) };
    let Reponse::Metricool(metricool) = regie.agir(Action::Metricool {})? else { return Err(imprevue()) };
    let sorties = lignes.iter().map(|l| json!({ "video": l.video, "reseau": l.reseau, "sortie_le": l.sortie_le, "dernier_le": l.dernier.as_ref().map(|d| &d.le), "chiffres": l.chiffres, "releves": l.releves }));
    Ok(json!({ "sorties": sorties.collect::<Vec<_>>(), "metricool": { "connecte": metricool.connecte, "lu_le": metricool.lu_le } }))
}

pub(super) fn chercher(regie: &Regie, texte: String) -> Result<Value, Erreur> {
    let Reponse::Rechercher(trouvailles) = regie.agir(Action::Rechercher { texte })? else { return Err(imprevue()) };
    Ok(json!({ "trouvailles": trouvailles }))
}
