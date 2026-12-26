//! Les automations notées dans Régie, à la main ou par une IA.
use super::*;
use regie_formats::{AutomationVue, CodeErreur, EtatAutomation, Fait, OrigineAutomation};

pub(super) fn liste(banc: &Banc) -> Vec<AutomationVue> {
    let Reponse::Automations(vues) = banc.ok(json!({ "type": "automations" })) else { unreachable!() };
    vues.liste
}

pub(super) fn contenu(nom: &str) -> Value {
    json!({ "nom": nom, "outil": "ManyChat", "etat": "en_service", "declencheurs": [{ "genre": "commentaire", "mots": ["guide"] }],
        "messages": [{ "texte": "Voici le lien", "boutons": [{ "texte": "Ouvrir", "lien": "https://exemple.test/guide" }] }] })
}

fn noter(banc: &Banc, contenu: Value) -> Result<Fait, Erreur> {
    match banc.agir(json!({ "type": "noter_automation", "automation": null, "contenu": contenu }))? {
        Reponse::NoterAutomation(fait) => Ok(fait),
        _ => unreachable!(),
    }
}

#[test]
fn une_automation_se_note_se_retrouve_et_s_annule() {
    let mut banc = Banc::pret();
    noter(&banc, contenu("Le guide")).unwrap();
    banc.relancer();
    let vues = liste(&banc);
    assert_eq!((vues.len(), vues[0].contenu.nom.as_str(), vues[0].contenu.etat), (1, "Le guide", EtatAutomation::EnService));
    // Ce qui n'est pas noté se dit « pas noté », jamais zéro.
    assert_eq!((vues[0].contenu.envoyes, vues[0].contenu.abonnes_seulement), (None, None));
    banc.ok(json!({ "type": "annuler" }));
    assert!(liste(&banc).is_empty());
    banc.ok(json!({ "type": "retablir" }));
    assert_eq!(liste(&banc).len(), 1);
}

#[test]
fn la_meme_notee_deux_fois_ne_se_dedouble_pas() {
    let banc = Banc::pret();
    noter(&banc, contenu("Le guide")).unwrap();
    assert!(noter(&banc, contenu("Le guide")).unwrap().action.is_none());
    let mut coupee = contenu(" le GUIDE ");
    coupee["etat"] = json!("coupee");
    assert!(noter(&banc, coupee).unwrap().action.is_some());
    let vues = liste(&banc);
    assert_eq!((vues.len(), vues[0].contenu.etat), (1, EtatAutomation::Coupee));
    // Un autre compte : une autre automation.
    let mut ailleurs = contenu("Le guide");
    ailleurs["compte"] = json!("@un.autre");
    noter(&banc, ailleurs).unwrap();
    assert_eq!(liste(&banc).len(), 2);
}

#[test]
fn celles_en_service_viennent_d_abord() {
    let banc = Banc::pret();
    for (nom, etat) in [("Abricot", "coupee"), ("Zeste", "en_service"), ("Banane", "brouillon"), ("Citron", "en_service")] {
        let mut c = contenu(nom);
        c["etat"] = json!(etat);
        noter(&banc, c).unwrap();
    }
    assert_eq!(liste(&banc).iter().map(|v| v.contenu.nom.clone()).collect::<Vec<_>>(), ["Citron", "Zeste", "Abricot", "Banane"]);
}

#[test]
fn retirer_plusieurs_se_defait_d_un_coup() {
    let banc = Banc::pret();
    for nom in ["Un", "Deux"] {
        noter(&banc, contenu(nom)).unwrap();
    }
    let ids: Vec<_> = liste(&banc).into_iter().map(|v| match v.origine { OrigineAutomation::Notee { automation, .. } => automation, _ => unreachable!() }).collect();
    banc.ok(json!({ "type": "retirer_automations", "automations": ids }));
    assert!(liste(&banc).is_empty());
    assert_eq!(banc.agir(json!({ "type": "retirer_automations", "automations": ids })).unwrap_err().code, CodeErreur::Introuvable);
    banc.ok(json!({ "type": "annuler" }));
    assert_eq!(liste(&banc).len(), 2);
}

#[test]
fn ce_qui_ne_tient_pas_est_refuse() {
    let banc = Banc::pret();
    let refusee = |champ: &str, valeur: Value| {
        let mut c = contenu("Le guide");
        c[champ] = valeur;
        noter(&banc, c).unwrap_err().code
    };
    for (champ, valeur) in [
        ("nom", json!(" ")),
        ("declencheurs", json!([])),
        ("declencheurs", json!([{ "genre": "commentaire", "mots": vec!["a"; 51] }])),
        ("messages", json!([{ "texte": "a".repeat(2_001) }])),
        ("messages", json!([{ "texte": "a", "boutons": [{ "texte": "Ouvrir", "lien": "javascript:alert(1)" }] }])),
        ("lien", json!("http://exemple.test")),
        ("creee_le", json!("2026-02-30")),
        ("envoyes", json!(2_000_000_000_000u64)),
    ] {
        assert_eq!(refusee(champ, valeur), CodeErreur::DemandeInvalide, "{champ}");
    }
    assert_eq!(refusee("video", json!("2026-01-01-000000-aaaa")), CodeErreur::Introuvable);
    assert!(liste(&banc).is_empty());
}
