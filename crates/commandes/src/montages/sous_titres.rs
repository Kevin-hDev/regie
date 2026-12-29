//! Les sous-titres qu'on voit : ceux des sons qu'on entend, en temps du montage. La même règle que `ecrans/montage/sousTitres.ts` :
//! les deux lisent `vecteurs-sous-titres.json`.
use crate::pose::mixage::fin_de;
use regie_formats::{Id, Montage, MotDit, Phrase, PisteMontage};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PhraseVue {
    pub media: Id,
    pub id: Id,
    pub debut_s: f64,
    pub fin_s: f64,
    pub mots: Vec<MotDit>,
}

/// Un bout de média qu'on entend, de `depart_s` dans ce média, à `place_s` dans le montage.
pub(super) struct Passage<'m> {
    pub media: &'m Id,
    place_s: f64,
    duree_s: f64,
    pub depart_s: f64,
    vitesse: f64,
}

impl Passage<'_> {
    /// Où il s'arrête dans son média.
    pub(super) fn bout_s(&self) -> f64 {
        self.depart_s + self.duree_s * self.vitesse
    }
}

/// Dans l'ordre où elles commencent. Un média entendu deux fois donne deux fois ses phrases.
pub(crate) fn phrases_vues(montage: &Montage) -> Vec<PhraseVue> {
    let siennes = |media: &Id| montage.sous_titres.medias.iter().find(|m| m.media == *media).map_or(&[][..], |m| &m.phrases);
    let mut vues: Vec<_> = passages(montage, |_| true).iter().flat_map(|p| siennes(p.media).iter().filter_map(|phrase| vue(p, phrase))).collect();
    vues.sort_by(|a, b| a.debut_s.total_cmp(&b.debut_s));
    vues
}

/// Ceux des plans, puis ceux des pistes que `prendre` choisit parmi celles qu'on entend.
pub(super) fn passages(montage: &Montage, prendre: impl Fn(&PisteMontage) -> bool) -> Vec<Passage<'_>> {
    let (format, fin_s) = (montage.format, montage.duree_s());
    let mut image = 0;
    let des_plans = montage.plans.iter().filter_map(|plan| {
        let place_s = format.instant_de(image);
        image += format.image_de(plan.duree_s);
        (!plan.muet && !montage.plans_muets).then_some(Passage { media: &plan.media, place_s, duree_s: plan.duree_s, depart_s: plan.debut_s, vitesse: plan.vitesse })
    });
    let demi_image_s = 0.5 / f64::from(format.images_par_s);
    let mut rendus = recoller(des_plans, demi_image_s);
    for piste in montage.pistes.iter().filter(|p| !p.coupee && prendre(p)) {
        let sons = piste.parties.iter().map(|son| {
            let duree_s = fin_de(son.debut_s, son.duree_s, montage.reste_s(son), fin_s) - son.debut_s;
            Passage { media: &son.morceau, place_s: son.debut_s, duree_s, depart_s: son.depart_s, vitesse: son.vitesse }
        });
        rendus.extend(recoller(sons, demi_image_s));
    }
    rendus
}

/// Les deux moitiés d'une coupe n'en font qu'un : sinon une phrase coupée se lirait en deux fois.
fn recoller<'m>(rangee: impl Iterator<Item = Passage<'m>>, demi_image_s: f64) -> Vec<Passage<'m>> {
    let mut rendus: Vec<Passage<'m>> = Vec::new();
    for passage in rangee {
        match rendus.last_mut() {
            Some(avant)
                if avant.media == passage.media
                    && avant.vitesse == passage.vitesse
                    && (avant.place_s + avant.duree_s - passage.place_s).abs() <= demi_image_s
                    && (avant.bout_s() - passage.depart_s).abs() <= demi_image_s =>
            {
                avant.duree_s = passage.place_s + passage.duree_s - avant.place_s;
            }
            _ => rendus.push(passage),
        }
    }
    rendus
}

/// Les mots dont le milieu est dans le passage : un mot coupé en deux ne se lit que d'un côté.
fn vue(passage: &Passage<'_>, phrase: &Phrase) -> Option<PhraseVue> {
    let Passage { place_s, depart_s, vitesse, .. } = *passage;
    let bout_s = passage.bout_s();
    if phrase.fin_s <= depart_s || phrase.debut_s >= bout_s {
        return None;
    }
    let dedans = |mot: &MotDit| (depart_s..bout_s).contains(&((mot.debut_s + mot.fin_s) / 2.0));
    let (premier, dernier) = (phrase.mots.iter().position(dedans)?, phrase.mots.iter().rposition(dedans)?);
    let au_montage = |t: f64| place_s + (t.min(bout_s).max(depart_s) - depart_s) / vitesse;
    let debut_s = if premier == 0 { phrase.debut_s } else { phrase.mots[premier].debut_s };
    let fin_s = if dernier + 1 == phrase.mots.len() { phrase.fin_s } else { phrase.mots[dernier].fin_s };
    let mots = phrase.mots.iter().filter(|m| dedans(m)).map(|m| MotDit { debut_s: au_montage(m.debut_s), fin_s: au_montage(m.fin_s), texte: m.texte.clone() });
    Some(PhraseVue { media: passage.media.clone(), id: phrase.id.clone(), debut_s: au_montage(debut_s), fin_s: au_montage(fin_s), mots: mots.collect() })
}
