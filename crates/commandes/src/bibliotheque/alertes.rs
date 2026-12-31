//! Ce qu'il faut savoir avant de se servir d'un élément.
use super::credit::credit;
use crate::horloge::maintenant;
use regie_formats::bornes::EXPIRATION_JOURS;
use regie_formats::{Alerte, ContentId, Element, Licence, LicenceNotee, Rayon, Reglee};
use time::format_description::well_known::Iso8601;
use time::Date;

/// ponytail: le jour en temps universel. À une ou deux heures près en France ; l'heure d'ici demanderait une brique de plus.
pub(crate) fn aujourd_hui() -> Option<Date> {
    jour(&maintenant())
}

/// Une date seule, ou suivie d'une heure.
fn jour(texte: &str) -> Option<Date> {
    Date::parse(texte.get(..10)?, &Iso8601::DEFAULT).ok()
}

/// `la` : son fichier est dans l'atelier, entier.
pub(crate) fn alertes(element: &Element, la: bool, aujourd_hui: Option<Date>) -> Vec<Alerte> {
    let mut alertes = Vec::new();
    if !la {
        alertes.push(Alerte::FichierAbsent);
    }
    match &element.licence {
        None if element.rayon == Rayon::Voix => {}
        None => alertes.push(Alerte::LicenceACompleter),
        Some(notee) => de_la_licence(element, notee, aujourd_hui, &mut alertes),
    }
    if element.content_id == ContentId::Oui {
        alertes.push(Alerte::ContentId);
    }
    if element.reclamations.iter().any(|r| !r.reglee) {
        alertes.push(Alerte::ReclamationOuverte);
    }
    alertes
}

fn de_la_licence(element: &Element, notee: &LicenceNotee, aujourd_hui: Option<Date>, alertes: &mut Vec<Alerte>) {
    let connue = notee.licence.connue();
    if let Some(fin) = &notee.fin {
        match jour(fin).zip(aujourd_hui).map(|(dernier, ce_jour)| (dernier - ce_jour).whole_days()) {
            // Écrite par un autre programme : on ne sait pas quand elle finit, on le dit.
            None => alertes.push(Alerte::LicenceACompleter),
            // Le jour noté est encore couvert.
            Some(restants) if restants < 0 => alertes.push(Alerte::Expiree { le: fin.clone() }),
            Some(restants) if restants < i64::from(EXPIRATION_JOURS) => alertes.push(Alerte::ExpireBientot { le: fin.clone(), jours: restants as u32 }),
            Some(_) => {}
        }
    }
    if matches!(notee.licence, Licence::Achat | Licence::Abonnement | Licence::AccordEcrit) && element.preuves.is_empty() {
        alertes.push(Alerte::SansPreuve);
    }
    if connue.citer == Reglee::Oui && credit(element, false).is_none() {
        alertes.push(Alerte::CreditIncomplet);
    }
    if connue.commercial == Reglee::Non {
        alertes.push(Alerte::NonCommercial);
    }
    if connue.modifier == Reglee::Non {
        alertes.push(Alerte::ModificationInterdite);
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::essais::element_type;
    use regie_formats::{Id, Preuve, Reclamation};

    fn note(licence: Licence) -> Element {
        Element { licence: Some(LicenceNotee { licence, version_cc: Default::default(), precision: String::new(), fin: None }), auteur: "Quelqu'un".into(), lien: "https://exemple.test".into(), ..element_type() }
    }

    fn le(texte: &str) -> Option<Date> {
        Some(jour(texte).unwrap())
    }

    fn id(texte: &str) -> Id {
        Id::try_from(texte.to_owned()).unwrap()
    }

    /// Critère 6.
    #[test]
    fn les_dix_alertes_une_par_une() {
        let ce_jour = le("2026-12-25");
        assert_eq!(alertes(&note(Licence::CcBy), true, ce_jour), []);
        assert_eq!(alertes(&note(Licence::CcBy), false, ce_jour), [Alerte::FichierAbsent]);
        assert_eq!(alertes(&Element { licence: None, ..note(Licence::CcBy) }, true, ce_jour), [Alerte::LicenceACompleter]);
        assert_eq!(alertes(&Element { content_id: ContentId::Oui, ..note(Licence::CcBy) }, true, ce_jour), [Alerte::ContentId]);
        assert_eq!(alertes(&Element { content_id: ContentId::Non, ..note(Licence::CcBy) }, true, ce_jour), []);
        assert_eq!(alertes(&note(Licence::CcByNc), true, ce_jour), [Alerte::NonCommercial]);
        assert_eq!(alertes(&note(Licence::CcByNd), true, ce_jour), [Alerte::ModificationInterdite]);
        assert_eq!(alertes(&note(Licence::CcByNcNd), true, ce_jour), [Alerte::NonCommercial, Alerte::ModificationInterdite]);
        for sans in [Element { auteur: String::new(), ..note(Licence::CcBySa) }, Element { lien: String::new(), ..note(Licence::CcBySa) }, note(Licence::YoutubeAttribution)] {
            assert_eq!(alertes(&sans, true, ce_jour), [Alerte::CreditIncomplet]);
            assert_eq!(alertes(&Element { credit: "Collé de YouTube".into(), ..sans }, true, ce_jour), []);
        }
        for licence in Licence::TOUTES {
            let a_prouver = matches!(licence, Licence::Achat | Licence::Abonnement | Licence::AccordEcrit);
            assert_eq!(alertes(&note(licence), true, ce_jour).contains(&Alerte::SansPreuve), a_prouver, "{licence:?}");
        }
        let preuve = Preuve { id: id("p"), nom: "a".into(), fichier: "a".into(), empreinte: String::new(), octets: 1, ajoutee_le: String::new() };
        assert_eq!(alertes(&Element { preuves: vec![preuve], ..note(Licence::Achat) }, true, ce_jour), []);
        let plainte = |reglee| Reclamation { id: id("r"), texte: "x".into(), video: None, reseau: None, reglee, cree_le: String::new() };
        assert_eq!(alertes(&Element { reclamations: vec![plainte(true), plainte(false)], ..note(Licence::CcBy) }, true, ce_jour), [Alerte::ReclamationOuverte]);
        assert_eq!(alertes(&Element { reclamations: vec![plainte(true)], ..note(Licence::CcBy) }, true, ce_jour), []);
    }

    /// Critère 6.
    #[test]
    fn une_licence_finit_a_la_fin_du_jour_note() {
        let jusqu_au = |fin: &str| Element { licence: Some(LicenceNotee { fin: Some(fin.into()), ..note(Licence::CreeeParMoi).licence.unwrap() }), ..element_type() };
        let bientot = |jours| vec![Alerte::ExpireBientot { le: "2027-03-01".into(), jours }];
        let expiree = vec![Alerte::Expiree { le: "2027-03-01".into() }];
        for (ce_jour, attendu) in [("2027-01-30", vec![]), ("2027-01-31", bientot(29)), ("2027-02-28", bientot(1)), ("2027-03-01", bientot(0)), ("2027-03-02", expiree.clone()), ("2030-01-01", expiree)] {
            assert_eq!(alertes(&jusqu_au("2027-03-01"), true, le(ce_jour)), attendu, "{ce_jour}");
        }
        // Un 29 février, et des dates qu'un autre programme aurait écrites.
        assert_eq!(alertes(&jusqu_au("2028-02-29"), true, le("2028-03-01")), [Alerte::Expiree { le: "2028-02-29".into() }]);
        for forgee in ["", "demain", "2027-02-30", "0000-00-00", "é2027-01-01", "99999-01-01"] {
            assert_eq!(alertes(&jusqu_au(forgee), true, le("2026-12-25")), [Alerte::LicenceACompleter], "{forgee}");
        }
    }
}
