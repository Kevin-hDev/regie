//! Ce qui se pose par-dessus les plans : textes, images et sous-titres. La même règle que `ecrans/montage/appliquer.ts`.
use super::changer::plus_la;
use super::temps::caler_le_dessus;
use regie_formats::{ContenuDessus, Dessus, Erreur, Id, Montage, Phrase, PhrasesMedia};

/// Le média d'une image par-dessus.
pub(super) fn media(dessus: &Dessus) -> Option<&Id> {
    if let ContenuDessus::Media { media, .. } = &dessus.contenu { Some(media) } else { None }
}

pub(super) fn poser(montage: &mut Montage, voulu: &Dessus, rang: Option<usize>) -> Result<(), Erreur> {
    if media(voulu).is_some_and(|id| montage.media(id).is_none()) {
        return Err(plus_la());
    }
    let mut dessus = voulu.clone();
    caler_le_dessus(montage.format, &mut dessus);
    let ici = montage.dessus.iter().position(|d| d.id == dessus.id);
    montage.dessus.retain(|d| d.id != dessus.id);
    let rang = rang.or(ici).unwrap_or(usize::MAX).min(montage.dessus.len());
    montage.dessus.insert(rang, dessus);
    Ok(())
}

pub(super) fn retirer(montage: &mut Montage, id: &Id) -> Result<(), Erreur> {
    let rang = montage.dessus.iter().position(|d| d.id == *id).ok_or_else(plus_la)?;
    montage.dessus.remove(rang);
    Ok(())
}

pub(super) fn poser_les_phrases(montage: &mut Montage, media: &Id, phrases: Vec<Phrase>) -> Result<(), Erreur> {
    montage.media(media).ok_or_else(plus_la)?;
    montage.sous_titres.medias.retain(|m| m.media != *media);
    montage.sous_titres.medias.push(PhrasesMedia { media: media.clone(), phrases });
    Ok(())
}

pub(super) fn poser_la_phrase(montage: &mut Montage, media: &Id, phrase: &Phrase) -> Result<(), Erreur> {
    let siennes = montage.sous_titres.medias.iter().find(|m| m.media == *media).map_or(&[][..], |m| &m.phrases);
    let phrases = siennes.iter().filter(|p| p.id != phrase.id).chain([phrase]).cloned().collect();
    poser_les_phrases(montage, media, phrases)
}

pub(super) fn retirer_la_phrase(montage: &mut Montage, media: &Id, id: &Id) -> Result<(), Erreur> {
    let siennes = montage.sous_titres.medias.iter_mut().find(|m| m.media == *media).ok_or_else(plus_la)?;
    let rang = siennes.phrases.iter().position(|p| p.id == *id).ok_or_else(plus_la)?;
    siennes.phrases.remove(rang);
    Ok(())
}

/// Un média qui s'en va emmène ses phrases.
pub(super) fn ranger_les_phrases(montage: &mut Montage) {
    let Montage { sous_titres, medias, .. } = montage;
    sous_titres.medias.retain(|m| !m.phrases.is_empty() && medias.iter().any(|media| media.id == m.media));
    sous_titres.medias.iter_mut().for_each(|m| m.phrases.sort_by(|a, b| a.debut_s.total_cmp(&b.debut_s)));
}
