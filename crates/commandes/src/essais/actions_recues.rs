//! Des actions que Régie n'a pas écrites, arrivées avec le dossier : elles ne se lisent pas sans fin et ne ferment pas le dossier.
use super::fabrique::creuser;
use super::historique::{actions, basculer, forger};
use super::*;
use crate::auteur::au_nom_de_l_ia;
use crate::historique::{derniere_d_une_ia, trace_atelier};
use crate::horloge::id_date;
use regie_formats::bornes::{ACTION_VALEURS, HISTORIQUE_OCTETS, NOM_CARACTERES};
use regie_formats::{CodeErreur, FicheAtelier, VERSION_ATELIER};

const DONNEES: &str = "Regie/Données de Régie";

fn noter_idee(banc: &Banc, phrase: &str) {
    banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "idee", "phrase": phrase, "notes": "", "etiquettes": [], "lien": "" } }));
}

#[test]
fn chercher_la_derniere_action_d_une_ia_s_arrete_a_la_limite_de_lecture() {
    let banc = Banc::pret();
    {
        let _ia = au_nom_de_l_ia(None);
        noter_idee(&banc, "de l'IA");
    }
    let vraie = actions(&banc, None).remove(0).id;
    let trouvee = || {
        let mut etat = banc.regie.etat().unwrap();
        derniere_d_une_ia(etat.atelier(&banc.regie.lieux.donnees).unwrap(), |e| e.id == vraie).unwrap().is_some()
    };
    assert!(trouvee());
    let id = id_date();
    let lieu = banc.chemin(&format!("{DONNEES}/historique/{id}.json"));
    fs::write(&lieu, format!(r#"{{"version":1,"id":"{id}","le":"2026-01-05T10:00:00Z","quoi":"Idée ajoutée","video":null,"par":"ia","defaire":["#)).unwrap();
    assert!(trouvee(), "illisible et légère, elle se passe");
    creuser(&lieu, HISTORIQUE_OCTETS + 1);
    assert!(!trouvee());
}

#[test]
fn une_action_aux_valeurs_sans_nombre_ne_se_lit_pas() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let texte = |avant: Value| json!([{ "type": "texte", "video": id, "chemin": "script.md", "version": "aaaa", "apres": "", "avant": avant }]);
    forger(&banc, &format!("{id}/zz1"), "zz1", texte(json!([""])));
    let montrees = || actions(&banc, None).iter().filter(|a| a.id.to_string().starts_with("zz")).count();
    assert_eq!(montrees(), 1);
    forger(&banc, &format!("{id}/zz2"), "zz2", texte(json!(["ICI"])));
    let lieu = banc.chemin(&format!("{DONNEES}/historique/{id}/zz2.json"));
    assert_eq!(montrees(), 2);
    let entree = fs::read_to_string(&lieu).unwrap().replace("\"ICI\"", &format!("{}\"\"", "\"\",".repeat(ACTION_VALEURS)));
    fs::write(&lieu, entree).unwrap();
    assert_eq!(montrees(), 1);
}

#[test]
fn annuler_ne_rend_pas_un_atelier_que_regie_ne_saurait_plus_ouvrir() {
    let banc = Banc::pret();
    let lieu = banc.chemin(&format!("{DONNEES}/atelier.json"));
    let avant = fs::read(&lieu).unwrap();
    let fiche: FicheAtelier = serde_json::from_slice(&avant).unwrap();
    let forgee = |changer: fn(&mut FicheAtelier)| {
        let mut rendue = fiche.clone();
        rendue.listes[0].nom = "Rendue".into();
        changer(&mut rendue);
        forger(&banc, "zz1", "zz1", json!([{ "type": "atelier", "avant": rendue, "apres": trace_atelier(&fiche).unwrap() }]));
    };
    let refusees: [fn(&mut FicheAtelier); 3] = [|f| f.version = VERSION_ATELIER + 1, |f| f.id = "autre".to_owned().try_into().unwrap(), |f| f.listes[0].nom = "é".repeat(NOM_CARACTERES + 1)];
    for refusee in refusees {
        forgee(refusee);
        assert!(!actions(&banc, None)[0].annulable);
        let refus = banc.agir(json!({ "type": "annuler", "action": "zz1" })).unwrap_err();
        assert_eq!(refus.code, CodeErreur::DemandeInvalide, "{refus:?}");
        assert_eq!(fs::read(&lieu).unwrap(), avant);
    }
    forgee(|_| ());
    basculer(&banc, "annuler");
    let rendue: FicheAtelier = serde_json::from_slice(&fs::read(&lieu).unwrap()).unwrap();
    assert_eq!(rendue.listes[0].nom, "Rendue");
}
