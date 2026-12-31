//! Les mots d'une phrase : chacun sur une ligne, et leurs instants à la milliseconde, croissants, dans leur phrase.
use regie_formats::{MotDit, Phrase};

/// Ce que mesure le programme qui écoute. Et un nombre à trois décimales se relit d'un fichier exactement comme il y a été écrit.
fn milli(instant_s: f64) -> f64 {
    (instant_s * 1000.0).round() / 1000.0
}

/// Ce qui sépare deux mots, et n'est donc jamais dans un mot.
pub(super) fn separe(c: char) -> bool {
    c.is_whitespace() || c.is_control()
}

pub(super) fn ranger(phrase: &mut Phrase) {
    // Retouché à la main, un mot peut porter un retour à la ligne : dans un fichier de sous-titres, il en ouvrirait un autre.
    for mot in phrase.mots.iter_mut().filter(|m| m.texte.contains(separe)) {
        mot.texte = mot.texte.split(separe).filter(|m| !m.is_empty()).collect::<Vec<_>>().join(" ");
    }
    phrase.mots.retain(|m| !m.texte.is_empty());
    phrase.debut_s = milli(phrase.debut_s);
    phrase.fin_s = milli(phrase.fin_s).max(phrase.debut_s);
    let mut ici = phrase.debut_s;
    for mot in &mut phrase.mots {
        mot.debut_s = milli(mot.debut_s).clamp(ici, phrase.fin_s);
        mot.fin_s = milli(mot.fin_s).clamp(mot.debut_s, phrase.fin_s);
        ici = mot.fin_s;
    }
}

/// Entendue dans un passage qui commence là dans son fichier.
pub(super) fn decaler(phrase: &mut Phrase, de_s: f64) {
    phrase.debut_s += de_s;
    phrase.fin_s += de_s;
    for mot in &mut phrase.mots {
        mot.debut_s += de_s;
        mot.fin_s += de_s;
    }
    ranger(phrase);
}

/// Des mots sans durée prennent leur part de celle du suivant, ou, à la fin, du précédent.
pub(super) fn etaler(mots: &mut [MotDit]) {
    let mut debut = 0;
    while debut < mots.len() {
        let dure = |m: &MotDit| m.fin_s > m.debut_s;
        let Some(porteur) = mots[debut..].iter().position(dure) else { return };
        let mut fin = debut + porteur + 1;
        if !mots[fin..].iter().any(dure) {
            fin = mots.len();
        }
        let groupe = &mut mots[debut..fin];
        if groupe.len() > 1 {
            let (de, a) = (groupe[0].debut_s, groupe[groupe.len() - 1].fin_s);
            let textes: Vec<String> = groupe.iter().map(|m| m.texte.clone()).collect();
            groupe.clone_from_slice(&repartir(&textes, de, a));
        }
        debut = fin;
    }
}

/// Ces textes se partagent le temps entre `de` et `a`, au prorata de leur longueur.
pub(super) fn repartir(textes: &[String], de: f64, a: f64) -> Vec<MotDit> {
    let longueur = |texte: &String| texte.chars().count().max(1) as f64;
    let total: f64 = textes.iter().map(longueur).sum();
    let mut passe = 0.0;
    let mut avancer = |de_plus: f64| {
        passe += de_plus;
        milli(de + (a - de).max(0.0) * passe / total)
    };
    textes.iter().map(|texte| MotDit { debut_s: avancer(0.0), fin_s: avancer(longueur(texte)), texte: texte.clone() }).collect()
}

/// Les mots d'une phrase donnée d'un seul tenant, entre `de` et `a`.
pub(crate) fn mots_de(texte: &str, de: f64, a: f64) -> Vec<MotDit> {
    repartir(&texte.split(separe).filter(|m| !m.is_empty()).map(Into::into).collect::<Vec<_>>(), de, a)
}

/// Un mot trop long, en morceaux de `max` caractères : rien ne se perd.
pub(super) fn morceler(mot: MotDit, max: usize) -> Vec<MotDit> {
    let signes: Vec<char> = mot.texte.chars().collect();
    if signes.len() <= max {
        return vec![mot];
    }
    repartir(&signes.chunks(max).map(|m| m.iter().collect()).collect::<Vec<_>>(), mot.debut_s, mot.fin_s)
}
