//! La légende de chaque réseau, et les crédits qu'elle doit porter.
use super::destination::Cible;
use super::faits::{Commune, Faits};
use super::Trouve;
use regie_formats::{Constat, Reseau};
use std::collections::BTreeSet;

/// Celle du réseau, sinon la commune.
fn texte<'f>(faits: &'f Faits<'_>, reseau: Reseau) -> Result<Option<&'f str>, Constat> {
    match (faits.fiche.legendes.get(&reseau), &faits.commune) {
        (Some(propre), _) if !propre.trim().is_empty() => Ok(Some(propre)),
        (_, Commune::Texte(commune)) => Ok(Some(commune)),
        (_, Commune::Absente) => Ok(None),
        (_, Commune::Illisible) => Err(Constat::PasMesure),
    }
}

pub(super) fn legende(faits: &Faits<'_>, cible: &Cible<'_>) -> Vec<Trouve> {
    let constat = |reseau: Reseau, max: Option<u32>| match texte(faits, reseau) {
        Err(constat) => Some(constat),
        Ok(None) => Some(Constat::SansLegende { reseau }),
        Ok(Some(texte)) => {
            // Blancs du bout compris, comme le compteur des écrans.
            let longueur = u32::try_from(reseau.longueur(texte)).unwrap_or(u32::MAX);
            max.filter(|max| longueur > *max).map(|max| Constat::LegendeLongue { reseau, longueur, max })
        }
    };
    cible.reseaux.iter().filter_map(|&(reseau, limites)| Some((Some(reseau), constat(reseau, limites.legende_max)?))).collect()
}

/// Deux morceaux au même crédit ne le demandent qu'une fois.
pub(super) fn demandes(faits: &Faits<'_>) -> Vec<String> {
    let mut demandes: Vec<String> = Vec::new();
    for credit in faits.morceaux.iter().filter_map(|(_, m)| m.as_ref()?.credit.as_ref()) {
        if !demandes.contains(credit) {
            demandes.push(credit.clone());
        }
    }
    demandes
}

pub(super) fn credits(faits: &Faits<'_>, cible: &Cible<'_>, demandes: &[String]) -> Vec<Trouve> {
    let un_reseau = |&(reseau, _): &(Reseau, _)| match texte(faits, reseau) {
        Err(constat) => vec![(Some(reseau), constat)],
        Ok(texte) => manquants(texte.unwrap_or_default(), demandes).map(|credit| (Some(reseau), Constat::SansCredit { reseau, credit: credit.clone() })).collect(),
    };
    cible.reseaux.iter().flat_map(un_reseau).collect()
}

/// La même règle que `credits.ts`, qui les ajoute : ligne par ligne, sans regarder les blancs.
fn manquants<'d>(legende: &str, demandes: &'d [String]) -> impl Iterator<Item = &'d String> {
    let presentes: BTreeSet<String> = legende.split('\n').map(ligne).collect();
    demandes.iter().filter(move |credit| credit.split('\n').map(ligne).any(|l| !l.is_empty() && !presentes.contains(&l)))
}

/// Les blancs de JavaScript, à deux signes près de ceux de Rust.
fn ligne(texte: &str) -> String {
    let blanc = |c: char| c == '\u{feff}' || c != '\u{85}' && c.is_whitespace();
    texte.split(blanc).filter(|mot| !mot.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les exemples de `credits.test.ts` : les deux côtés doivent toujours dire la même chose.
    #[test]
    fn un_credit_se_retrouve_comme_dans_l_ecran() {
        let (un, deux) = ("Matin, par Alba (CC BY 4.0)", "Pluie, par Noé (CC BY 4.0)");
        let y_est = |legende: &str, credit: &str| manquants(legende, &[credit.to_owned()]).next().is_none();
        assert!(y_est(&format!("Bonjour\n\n{un}"), un) && y_est("  Matin,  par Alba (CC BY 4.0) \nBonjour", un));
        assert!(!y_est("  Matin,  par Alba (CC BY 4.0) \nBonjour", deux) && !y_est("", &format!("{un}\n{deux}")));
        assert!(!y_est(un, &format!("{un}\n{deux}")) && y_est(&format!("{deux}\n{un}"), &format!("{un}\n\n{deux}")));
        let insecable = "Pluie fine\u{a0}: merci à  Noé";
        assert!(y_est("Pluie fine : merci à Noé", insecable) && y_est("\u{feff}Pluie fine : merci à Noé", insecable) && !y_est("Bonjour", insecable));
        assert!(!y_est(&format!("Avec {un}, et d'autres"), un));
        assert!(!y_est("Pluie\u{85}fine", "Pluie fine") && y_est("", " \n "));
    }
}
