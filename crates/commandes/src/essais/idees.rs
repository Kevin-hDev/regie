//! Les idées et les accroches : gardées à part des vidéos, par la même porte que les fiches.
use super::historique::{basculer, dernier};
use super::*;
use regie_formats::bornes::{IDEES_MAX, IDEES_OCTETS};
use regie_formats::{CodeErreur, Evenement, Fait, Idee, IdeeVue};

const PARTIE: &str = "Cette idée n'est plus là.";

pub(super) fn note(genre: &str, phrase: &str) -> Value {
    json!({ "genre": genre, "phrase": phrase, "notes": "", "etiquettes": [], "lien": "" })
}

fn ecrire(idee: Option<&Id>, note: &Value) -> Value {
    json!({ "type": "ecrire_idee", "idee": idee, "note": note })
}

fn retirer(idees: &[&Id]) -> Value {
    json!({ "type": "retirer_idees", "idees": idees })
}

fn rattacher(video: &Id, idee: Option<&Id>, accroche: Option<&Id>) -> Value {
    json!({ "type": "rattacher", "video": video, "idee": idee, "accroche": accroche })
}

impl Banc {
    pub(super) fn idees(&self) -> Vec<IdeeVue> {
        let Reponse::Idees(vues) = self.ok(json!({ "type": "idees" })) else { unreachable!() };
        vues
    }

    pub(super) fn idee(&self, genre: &str, phrase: &str) -> Id {
        self.ok(ecrire(None, &note(genre, phrase)));
        self.idees()[0].idee.id.clone()
    }

    fn fichier_idee(&self, id: &Id) -> PathBuf {
        self.chemin(&format!("Regie/Données de Régie/idees/{id}.json"))
    }
}

fn phrases(banc: &Banc) -> Vec<String> {
    banc.idees().into_iter().map(|v| v.idee.note.phrase).collect()
}

fn refuse(banc: &Banc, demande: Value) {
    let avant = banc.photo("Regie");
    let refus = banc.agir(demande).unwrap_err();
    assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::Introuvable, PARTIE));
    assert_eq!(banc.photo("Regie"), avant);
}

#[test]
fn une_idee_s_ajoute_se_corrige_et_se_retrouve_apres_une_reouverture() {
    let mut banc = Banc::pret();
    assert!(banc.idees().is_empty());
    let id = banc.idee("idee", "Le lac en hiver");
    banc.idee("accroche", "Personne ne te le dira.");
    // Dans la même seconde, la dernière venue passe quand même devant.
    assert_eq!(phrases(&banc), ["Personne ne te le dira.", "Le lac en hiver"]);
    let corrigee = json!({ "genre": "idee", "phrase": "Le lac gelé", "notes": "À l'aube.", "etiquettes": ["lac"], "lien": "https://example.com/lac" });
    banc.ok(ecrire(Some(&id), &corrigee));
    banc.relancer();
    let vue = banc.idees().remove(1);
    assert_eq!((serde_json::to_value(&vue.idee.note).unwrap(), vue.idee.revision, vue.idee.id == id, vue.videos.len()), (corrigee, 2, true, 0));
    let lue: Idee = serde_json::from_slice(&fs::read(banc.fichier_idee(&id)).unwrap()).unwrap();
    assert_eq!(lue, vue.idee);
}

#[test]
fn une_idee_partie_se_refuse_partout() {
    let banc = Banc::pret();
    let video = banc.poser_fiches(1).remove(0);
    let (partie, reste) = (banc.idee("idee", "Partie"), banc.idee("idee", "Reste"));
    banc.ok(retirer(&[&partie]));
    refuse(&banc, ecrire(Some(&partie), &note("idee", "Autre")));
    // Toutes ou aucune.
    refuse(&banc, retirer(&[&reste, &partie]));
    refuse(&banc, rattacher(&video, Some(&partie), None));
    let accroche = banc.idee("accroche", "Une accroche");
    // Chacune à sa place : une accroche n'est pas une idée.
    refuse(&banc, rattacher(&video, Some(&accroche), None));
    refuse(&banc, rattacher(&video, None, Some(&reste)));
}

#[test]
fn chaque_geste_s_annule_se_retablit_s_annonce_et_ne_compte_pas_sans_effet() {
    let banc = Banc::pret();
    let recu = banc.ecouter();
    let id = banc.idee("idee", "Le lac");
    assert_eq!((recu.try_iter().collect::<Vec<_>>(), dernier(&banc).quoi.as_str()), (vec![Evenement::Idees], "Idée ajoutée"));
    basculer(&banc, "annuler");
    assert!(banc.idees().is_empty() && !banc.fichier_idee(&id).exists());
    assert!(recu.try_iter().any(|e| e == Evenement::Idees));
    basculer(&banc, "retablir");
    assert_eq!(phrases(&banc), ["Le lac"]);
    recu.try_iter().for_each(drop);

    let entrees = banc.historique().len();
    let Reponse::EcrireIdee(rien) = banc.ok(ecrire(Some(&id), &note("idee", "Le lac"))) else { unreachable!() };
    assert_eq!((rien, banc.historique().len(), recu.try_iter().count()), (Fait { action: None }, entrees, 0));

    banc.ok(ecrire(Some(&id), &note("idee", "La mer")));
    assert_eq!((recu.try_iter().collect::<Vec<_>>(), dernier(&banc).quoi.as_str()), (vec![Evenement::Idees], "Idée modifiée"));
    basculer(&banc, "annuler");
    assert_eq!(phrases(&banc), ["Le lac"]);

    let accroche = banc.idee("accroche", "Regarde ça.");
    recu.try_iter().for_each(drop);
    banc.ok(retirer(&[&id, &accroche]));
    assert_eq!((recu.try_iter().collect::<Vec<_>>(), dernier(&banc).quoi.as_str()), (vec![Evenement::Idees], "2 idées retirées"));
    assert!(banc.idees().is_empty());
    basculer(&banc, "annuler");
    assert_eq!(phrases(&banc), ["Regarde ça.", "Le lac"]);
    banc.ok(retirer(&[&accroche]));
    assert_eq!(dernier(&banc).quoi, "Accroche retirée");
}

#[test]
fn une_idee_montre_ses_videos_et_sa_disparition_ne_les_touche_pas() {
    let banc = Banc::pret();
    let videos = banc.poser_fiches(3);
    banc.ailleurs(&videos[1], |f| f.creee_le = "2026-01-01T00:00:00Z".into());
    let (idee, accroche) = (banc.idee("idee", "Le lac"), banc.idee("accroche", "Regarde ça."));
    let recu = banc.ecouter();
    banc.ok(rattacher(&videos[1], Some(&idee), Some(&accroche)));
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Idees, Evenement::Videos { videos: None }]);
    banc.ok(rattacher(&videos[0], Some(&idee), None));
    let videos_de = |id: &Id| banc.idees().into_iter().find(|v| v.idee.id == *id).unwrap().videos;
    // La plus récente d'abord.
    assert_eq!((videos_de(&idee), videos_de(&accroche)), (vec![videos[0].clone(), videos[1].clone()], vec![videos[1].clone()]));
    let entrees = banc.historique().len();
    let Reponse::Rattacher(rien) = banc.ok(rattacher(&videos[0], Some(&idee), None)) else { unreachable!() };
    assert_eq!((rien.action, banc.historique().len()), (None, entrees));

    let avant = videos.iter().map(|id| fs::read(banc.fichier_fiche(id)).unwrap()).collect::<Vec<_>>();
    banc.ok(retirer(&[&idee]));
    assert_eq!(videos.iter().map(|id| fs::read(banc.fichier_fiche(id)).unwrap()).collect::<Vec<_>>(), avant);
    // Restée notée, elle n'empêche pas de changer l'autre ; ailleurs, elle ne se choisit plus.
    banc.ok(rattacher(&videos[1], Some(&idee), None));
    refuse(&banc, rattacher(&videos[2], Some(&idee), None));
    basculer(&banc, "annuler");
    basculer(&banc, "annuler");
    assert_eq!(videos_de(&idee), videos[..2]);
    recu.try_iter().for_each(drop);
    basculer(&banc, "annuler");
    assert_eq!(videos_de(&idee), [videos[1].clone()]);
    assert!(recu.try_iter().any(|e| e == Evenement::Idees));
}

#[test]
fn un_nombre_et_un_poids_au_plus() {
    let banc = Banc::pret();
    let id = banc.idee("idee", "Le lac");
    let remplir = |nombre: usize, octets: u64| {
        let mut etat = banc.regie.etat().unwrap();
        let idees = &mut etat.atelier(&banc.regie.lieux.donnees).unwrap().idees;
        let modele = idees.par_id[&id].clone();
        while idees.par_id.len() < nombre {
            let neuve = Idee { id: nouvel_id(), ..modele.clone() };
            idees.par_id.insert(neuve.id.clone(), neuve);
        }
        idees.octets = octets;
    };
    let ajouter = || banc.agir(ecrire(None, &note("idee", "Une de trop"))).unwrap_err();
    remplir(1, IDEES_OCTETS);
    assert_eq!((ajouter().code, ajouter().message.contains("trop de texte")), (CodeErreur::Plein, true));
    remplir(IDEES_MAX, 1_000);
    assert_eq!((ajouter().code, ajouter().message.as_str()), (CodeErreur::Plein, "Régie garde 5 000 idées au plus. Retires-en, puis recommence."));
    // Pleine, elle laisse corriger et retirer.
    banc.ok(ecrire(Some(&id), &note("idee", "La mer")));
    banc.ok(retirer(&[&id]));
    banc.ok(ecrire(None, &note("idee", "Une de plus")));
}

#[test]
fn illisibles_en_conflit_ou_trop_recentes_elles_se_signalent_et_ne_s_ecrasent_pas() {
    let mut banc = Banc::pret();
    let id = banc.idee("idee", "Le lac");
    let texte = fs::read_to_string(banc.fichier_idee(&id)).unwrap();
    banc.poser("Regie/Données de Régie/idees/cassee.json", "{", 1);
    banc.poser("Regie/Données de Régie/idees/enorme.json", " ".repeat(300 * 1024), 1);
    banc.poser(&format!("Regie/Données de Régie/idees/{id} (copie en conflit).json"), &texte, 1);
    let recente = texte.replace("\"version\": 1", "\"version\": 2");
    assert_ne!(recente, texte);
    fs::write(banc.fichier_idee(&id), &recente).unwrap();
    banc.relancer();
    let depart = banc.demarrage();
    assert_eq!((depart.illisibles, depart.conflits), (vec!["cassee.json".to_owned(), "enorme.json".into()], vec![format!("{id} (copie en conflit).json")]));
    // Plus récente, elle se lit et ne se change pas.
    assert_eq!(phrases(&banc), ["Le lac"]);
    for demande in [ecrire(Some(&id), &note("idee", "La mer")), retirer(&[&id])] {
        let refus = banc.agir(demande).unwrap_err();
        assert!(refus.code == CodeErreur::FichierIllisible && refus.message.contains("version plus récente"), "{refus}");
    }
    assert_eq!(fs::read_to_string(banc.fichier_idee(&id)).unwrap(), recente);
}

#[test]
fn deux_ordinateurs_changent_la_meme_idee() {
    let banc = Banc::pret();
    let id = banc.idee("idee", "Le lac");
    let ailleurs = |champ: &str, valeur: &str| {
        let mut lue: Value = serde_json::from_slice(&fs::read(banc.fichier_idee(&id)).unwrap()).unwrap();
        (lue["note"][champ], lue["revision"]) = (json!(valeur), json!(lue["revision"].as_u64().unwrap() + 1));
        fs::write(banc.fichier_idee(&id), lue.to_string()).unwrap();
    };
    // Autre chose : réuni.
    ailleurs("notes", "À l'aube.");
    banc.ok(ecrire(Some(&id), &note("idee", "La mer")));
    let vue = banc.idees().remove(0).idee.note;
    assert_eq!((vue.phrase.as_str(), vue.notes.as_str()), ("La mer", "À l'aube."));
    // La même chose : refusé, puis repris sur ce qu'on voit maintenant.
    ailleurs("phrase", "Le glacier");
    assert_eq!(code(banc.agir(ecrire(Some(&id), &note("idee", "Le port")))), CodeErreur::ChangeAilleurs);
    assert_eq!(phrases(&banc), ["Le glacier"]);
}

#[test]
fn une_idee_se_retire_tout_ou_rien() {
    let preparer = || {
        let banc = Banc::pret();
        let ids = [banc.idee("idee", "a"), banc.idee("idee", "b")];
        (banc, retirer(&ids.each_ref()))
    };
    super::coupures::couper(preparer, phrases, |_, _| {});
}

/// Coupée après avoir été notée, l'idée s'écrit à l'action suivante : l'écran, qui l'a vue refusée, doit la relire.
#[test]
fn une_idee_finie_apres_une_coupure_s_annonce() {
    let mut reprises = 0;
    for pas in 0..12 {
        let banc = Banc::pret();
        let recu = banc.ecouter();
        crate::ecriture::coupure::apres(Some(pas));
        let rendu = banc.agir(ecrire(None, &note("idee", "Le lac")));
        crate::ecriture::coupure::apres(None);
        recu.try_iter().for_each(drop);
        if rendu.is_err() && banc.idees().len() == 1 {
            assert!(recu.try_iter().any(|e| e == Evenement::Idees), "{pas}");
            reprises += 1;
        }
    }
    assert!(reprises > 0);
}
