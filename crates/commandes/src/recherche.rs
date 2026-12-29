//! Retrouver une vidéo par son titre, par une phrase de son script ou de sa légende, ou par ce qui y est dit ; un élément de la
//! bibliothèque par son titre, son auteur ou une étiquette ; une idée par sa phrase, ses notes ou une étiquette. Sans accents ni
//! majuscules.
use crate::chemins::{lire_borne, resoudre_dans};
use crate::etat::Racines;
use crate::{montages, paroles};
use crate::reconnaitre::plier;
use crate::sources::dans_le_nuage;
use crate::textes::{codage::decoder, est_texte};
use crate::Regie;
use regie_formats::bornes::TROUVAILLES_MAX;
use regie_formats::{Element, Erreur, Fiche, Note, Role, Trouvaille};
use std::ops::Range;

/// Un script tient en quelques pages ; au-delà c'est un journal ou un export, long à lire pour rien.
const TEXTE_MAX: u64 = 2 * 1024 * 1024;
const AVANT: usize = 40;
const APRES: usize = 120;
/// Un mot courant est dit cent fois : une seule vidéo cacherait toutes les autres.
const PHRASES_PAR_VIDEO: usize = 5;

pub(crate) fn plie(texte: &str) -> String {
    let mut rendu = String::with_capacity(texte.len());
    texte.chars().for_each(|c| plier(c, |p| rendu.push(p)));
    rendu
}

/// Où `aiguille`, déjà pliée, se trouve dans le texte tel qu'il est écrit.
fn passage(texte: &str, aiguille: &str) -> Option<Range<usize>> {
    let debut = plie(texte).find(aiguille)?;
    let fin = debut + aiguille.len();
    let (mut lus, mut passage) = (0, None);
    for (ou, c) in texte.char_indices() {
        let avant = lus;
        plier(c, |p| lus += p.len_utf8());
        if lus > debut && avant < fin {
            passage.get_or_insert(ou..ou).end = ou + c.len_utf8();
        }
    }
    passage
}

/// Le passage et ce qui l'entoure, sur une ligne.
fn extrait(texte: &str, passage: Range<usize>) -> String {
    let (tete, suite) = (&texte[..passage.start], &texte[passage.start..]);
    let debut = tete.char_indices().rev().nth(AVANT - 1).map_or(0, |(ou, _)| ou);
    let longueur = texte[passage].chars().count() + APRES;
    let fin = suite.char_indices().nth(longueur).map_or(suite.len(), |(ou, _)| ou);
    let ligne = [&tete[debut..], &suite[..fin]].concat().split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{}{ligne}{}", if debut > 0 { "…" } else { "" }, if fin < suite.len() { "…" } else { "" })
}

/// `None` : parti, resté en ligne, trop gros, ou pas un texte. La recherche passe au suivant.
pub(crate) fn lire(racines: &mut Racines, fiche: &Fiche, chemin: &str) -> Option<String> {
    let fichier = resoudre_dans(racines.de(&fiche.source)?, chemin).ok()?;
    if !est_texte(&fichier) || dans_le_nuage(&fichier.metadata().ok()?) {
        return None;
    }
    lire_borne(&fichier, TEXTE_MAX).ok().map(|octets| decoder(&octets).contenu)
}

// ponytail: relit les textes et les paroles à chaque recherche ; un index quand des milliers de scripts la rendront lente.
pub(crate) fn rechercher(regie: &Regie, texte: &str) -> Result<Vec<Trouvaille>, Erreur> {
    let (racine, mut fiches, mut elements, mut idees, sources) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (atelier.racine.clone(), atelier.fiches.par_id.values().cloned().collect::<Vec<_>>(), atelier.elements.par_id.values().cloned().collect::<Vec<_>>(), atelier.idees.par_id.values().cloned().collect::<Vec<_>>(), sources)
    };
    let aiguille = plie(texte.trim());
    if aiguille.is_empty() {
        return Ok(Vec::new());
    }
    fiches.sort_by_cached_key(|f| plie(&f.titre));
    elements.sort_by_cached_key(|e| plie(&e.titre));
    idees.sort_by_cached_key(|i| plie(&i.note.phrase));
    let trouvaille = |fiche: &Fiche, fichier: Option<&str>, extrait: String| Trouvaille::Video { video: fiche.id.clone(), titre: fiche.titre.clone(), fichier: fichier.map(Into::into), extrait };
    let titres = fiches.iter().filter(|f| plie(&f.titre).contains(&aiguille)).map(|f| trouvaille(f, None, f.titre.clone()));
    let mut racines = Racines::new(sources);
    let textes = fiches.iter().flat_map(|f| [Role::Script, Role::Legende].into_iter().filter_map(move |role| Some((f, f.pieces.get(&role)?.chemin.as_str()))));
    let dans_les_textes = textes.filter_map(|(fiche, chemin)| {
        let contenu = lire(&mut racines, fiche, chemin)?;
        Some(trouvaille(fiche, Some(chemin), extrait(&contenu, passage(&contenu, &aiguille)?)))
    });
    let dites = fiches.iter().flat_map(|fiche| {
        // Illisibles, elles se diront en ouvrant la vidéo.
        let ecoutees = || paroles::lire(&racine, &fiche.id).ok().flatten().map(|p| p.phrases);
        let phrases = montages::phrases_du_montage(&racine, &fiche.id).or_else(ecoutees).unwrap_or_default();
        let aiguille = &aiguille;
        phrases.into_iter().filter_map(move |phrase| {
            let texte = phrase.texte();
            let extrait = extrait(&texte, passage(&texte, aiguille)?);
            Some(Trouvaille::Parole { video: fiche.id.clone(), titre: fiche.titre.clone(), instant_s: phrase.debut_s, extrait })
        }).take(PHRASES_PAR_VIDEO)
    });
    let dans_la_bibliotheque = elements.iter().filter_map(|element| {
        let extrait = correspond(element, &aiguille)?.clone();
        Some(Trouvaille::Element { element: element.id.clone(), titre: element.titre.clone(), rayon: element.rayon, extrait })
    });
    let dans_les_idees = idees.iter().filter_map(|idee| {
        Some(Trouvaille::Idee { idee: idee.id.clone(), genre: idee.note.genre, phrase: idee.note.phrase.clone(), extrait: dans_la_note(&idee.note, &aiguille)? })
    });
    Ok(titres.chain(dans_les_textes).chain(dites).chain(dans_la_bibliotheque).chain(dans_les_idees).take(TROUVAILLES_MAX).collect())
}

/// Le premier des mots d'un élément où se trouve ce qu'on cherche.
fn correspond<'e>(element: &'e Element, aiguille: &str) -> Option<&'e String> {
    [&element.titre, &element.auteur].into_iter().chain(&element.etiquettes).find(|mots| plie(mots).contains(aiguille))
}

/// La phrase ou l'étiquette telle quelle ; des notes, longues, ce qui entoure le passage.
fn dans_la_note(note: &Note, aiguille: &str) -> Option<String> {
    let trouve = |mots: &&String| plie(mots).contains(aiguille);
    let notes = || Some(extrait(&note.notes, passage(&note.notes, aiguille)?));
    Some(&note.phrase).filter(trouve).cloned().or_else(notes).or_else(|| note.etiquettes.iter().find(trouve).cloned())
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_passage_se_trouve_quel_que_soit_l_accent_et_se_montre_tel_qu_il_est_ecrit() {
        let texte = "Il était une fois un Cœur brisé par l'E\u{301}TÉ, à la mer, là où l’on s'aime.";
        for (cherche, attendu) in [("coeur BRISE", "Cœur brisé"), ("été,", "E\u{301}TÉ,"), ("a la", "à la"), ("ou l'on", "où l’on"), ("s’aime", "s'aime")] {
            assert_eq!(&texte[passage(texte, &plie(cherche)).unwrap()], attendu);
        }
        assert_eq!(passage(texte, "absent"), None);
        assert_eq!(&"fin été"[passage("fin été", "ete").unwrap()], "été");
    }

    #[test]
    fn un_extrait_reste_court_et_sur_une_ligne() {
        let texte = format!("{}\n\nici le\tpassage\n{}", "é ".repeat(300), "ü ".repeat(300));
        let rendu = extrait(&texte, passage(&texte, "passage").unwrap());
        assert!(rendu.starts_with('…') && rendu.ends_with('…') && rendu.contains("ici le passage ü") && rendu.chars().count() < 180, "{rendu}");
        assert_eq!(extrait("court", 0..5), "court");
    }
}
