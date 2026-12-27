//! La phrase d'attribution d'un élément, à recopier dans une légende.
use regie_langues::dit;
use regie_formats::{Element, LicenceNotee};

/// `modifie` : posée sous une voix, coupée ou recadrée, l'œuvre l'est, et Creative Commons demande de le dire.
/// Celle que l'utilisateur a écrite passe telle quelle. `None` : rien à citer, ou il manque de quoi le faire.
pub(crate) fn credit(element: &Element, modifie: bool) -> Option<String> {
    if !element.credit.trim().is_empty() {
        return Some(element.credit.clone());
    }
    let notee = element.licence.as_ref()?;
    let code = notee.licence.code_cc()?;
    if element.auteur.is_empty() || element.lien.is_empty() {
        return None;
    }
    let (titre, auteur, lien, numero) = (&element.titre, &element.auteur, &element.lien, notee.version_cc.numero());
    let suite = if modifie { dit!(", modifié") } else { "" };
    Some(dit!("« {titre} » de {auteur} ({lien}), licence CC {} {numero} ({}){suite}", code.to_uppercase(), texte_de_la_licence(notee)?))
}

/// La page de la licence notée, dans sa version à elle. `None` : elle n'a pas de page connue.
pub(super) fn texte_de_la_licence(notee: &LicenceNotee) -> Option<String> {
    match notee.licence.code_cc() {
        Some(code) => Some(format!("https://creativecommons.org/licenses/{code}/{}/deed.fr", notee.version_cc.numero())),
        None => notee.licence.connue().lien.map(|lien| lien.to_string()),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::essais::element_type;
    use regie_formats::{Licence, VersionCc};

    fn note(licence: Licence, version_cc: VersionCc) -> Element {
        Element { titre: "Le lac".into(), auteur: "Une autrice".into(), lien: "https://exemple.test/lac".into(), licence: Some(LicenceNotee { licence, version_cc, precision: String::new(), fin: None }), ..element_type() }
    }

    /// Critère 7.
    #[test]
    fn le_credit_des_seize_licences_et_des_quatre_versions() {
        let versions = [(VersionCc::Deux, "2.0"), (VersionCc::DeuxCinq, "2.5"), (VersionCc::Trois, "3.0"), (VersionCc::Quatre, "4.0")];
        let cc = [(Licence::CcBy, "by"), (Licence::CcBySa, "by-sa"), (Licence::CcByNc, "by-nc"), (Licence::CcByNcSa, "by-nc-sa"), (Licence::CcByNd, "by-nd"), (Licence::CcByNcNd, "by-nc-nd")];
        for licence in Licence::TOUTES {
            for (version, numero) in versions {
                let attendu = cc.iter().find(|(l, _)| *l == licence).map(|(_, code)| {
                    format!("« Le lac » de Une autrice (https://exemple.test/lac), licence CC {} {numero} (https://creativecommons.org/licenses/{code}/{numero}/deed.fr)", code.to_uppercase())
                });
                let element = note(licence, version);
                assert_eq!(credit(&element, false), attendu, "{licence:?} {numero}");
                assert_eq!(credit(&element, true), attendu.map(|a| a + ", modifié"), "{licence:?} {numero}");
            }
        }
        assert_eq!(cc.len(), Licence::TOUTES.iter().filter(|l| credit(&note(**l, VersionCc::Quatre), false).is_some()).count());
    }

    #[test]
    fn la_phrase_de_l_utilisateur_passe_telle_quelle_et_rien_ne_s_invente() {
        for licence in Licence::TOUTES {
            let element = Element { credit: "Merci à elle".into(), ..note(licence, VersionCc::Quatre) };
            assert_eq!(credit(&element, true).as_deref(), Some("Merci à elle"));
        }
        for sans in [Element { auteur: String::new(), ..note(Licence::CcBy, VersionCc::Quatre) }, Element { lien: String::new(), ..note(Licence::CcBy, VersionCc::Quatre) }, Element { licence: None, ..note(Licence::CcBy, VersionCc::Quatre) }] {
            assert_eq!(credit(&sans, false), None);
        }
    }
}
