//! Le calendrier et les chiffres : ce que l'utilisateur en note, ce qui se refuse, et ce qui s'annule.
use super::historique::{basculer, dernier, nu};
use super::*;
use crate::horloge::{date, millis};
use regie_formats::bornes::RELEVES_MAX;
use regie_formats::{Auteur, Chiffres, CodeErreur, Evenement, Fait, LigneChiffres, Releve, Reseau, Sortie};

const LUNDI: &str = "2026-01-05T17:00:00Z";
const MARDI: &str = "2026-01-06T17:00:00Z";
const JEUDI: &str = "2026-01-08T17:00:00Z";

fn planifier(id: &Id, reseaux: &[&str], le: Option<&str>) -> Value {
    json!({ "type": "planifier", "video": id, "reseaux": reseaux, "le": le })
}

fn constater(id: &Id, reseau: &str, le: Option<&str>) -> Value {
    json!({ "type": "constater", "video": id, "le": le, "liens": { reseau: "" } })
}

fn noter(id: &Id, releve: Option<&Id>, le: &str, vues: u64) -> Value {
    json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "releve": releve, "le": le, "chiffres": { "vues": vues } })
}

fn retirer(id: &Id, releve: &Id) -> Value {
    json!({ "type": "retirer_chiffres", "video": id, "reseau": "tiktok", "releve": releve })
}

fn pret() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    (banc, id)
}

fn sortie(banc: &Banc, id: &Id, reseau: Reseau) -> Option<Sortie> {
    banc.fiche(id).sorties.remove(&reseau)
}

fn releves(banc: &Banc, id: &Id) -> Vec<Releve> {
    sortie(banc, id, Reseau::Tiktok).unwrap().releves
}

fn vues(banc: &Banc, id: &Id) -> Vec<Option<u64>> {
    releves(banc, id).iter().map(|r| r.chiffres.vues).collect()
}

fn chiffres(banc: &Banc) -> Vec<LigneChiffres> {
    let Reponse::Chiffres(lignes) = banc.ok(json!({ "type": "chiffres" })) else { unreachable!() };
    lignes
}

/// Refusée mot pour mot, et rien n'a bougé.
fn refuse(banc: &Banc, id: &Id, demande: Value, code: CodeErreur, phrase: &str) {
    let avant = banc.photo("Regie");
    let refus = banc.agir(demande).unwrap_err();
    assert_eq!((refus.code, refus.message.as_str()), (code, phrase));
    assert_eq!(banc.photo("Regie"), avant, "{id}");
}

#[test]
fn une_sortie_prevue_se_pose_se_change_et_se_retire() {
    let (banc, id) = pret();
    banc.ok(planifier(&id, &["tiktok", "instagram"], Some(LUNDI)));
    let prevue = |le: &str| Some(Sortie { prevue_le: Some(le.into()), ..Default::default() });
    assert_eq!((sortie(&banc, &id, Reseau::Tiktok), sortie(&banc, &id, Reseau::Instagram)), (prevue(LUNDI), prevue(LUNDI)));
    banc.ok(planifier(&id, &["tiktok"], Some(MARDI)));
    assert_eq!((sortie(&banc, &id, Reseau::Tiktok), sortie(&banc, &id, Reseau::Instagram)), (prevue(MARDI), prevue(LUNDI)));
    // Vide, elle quitte la fiche.
    banc.ok(planifier(&id, &["tiktok", "instagram"], None));
    assert!(banc.fiche(&id).sorties.is_empty());
}

#[test]
fn planifier_vaut_pour_tous_les_reseaux_ou_pour_aucun() {
    let (banc, id) = pret();
    banc.ok(constater(&id, "instagram", Some(LUNDI)));
    let phrase = "Cette vidéo est déjà en ligne sur l'un de ces réseaux. Corrige plutôt sa date de sortie.";
    for le in [Some(MARDI), None] {
        refuse(&banc, &id, planifier(&id, &["tiktok", "instagram"], le), CodeErreur::DemandeInvalide, phrase);
    }
    banc.ok(planifier(&id, &["tiktok"], Some(MARDI)));
}

#[test]
fn une_sortie_constatee_garde_la_date_prevue_et_ne_change_pas_l_etape() {
    let (banc, id) = pret();
    banc.ok(planifier(&id, &["tiktok"], Some(LUNDI)));
    let etape = banc.fiche(&id).etape;
    let lien = "https://example.com/1";
    banc.ok(json!({ "type": "constater", "video": id, "le": MARDI, "liens": { "tiktok": lien } }));
    let attendue = Sortie { prevue_le: Some(LUNDI.into()), sortie_le: Some(MARDI.into()), lien: lien.into(), releves: Vec::new() };
    assert_eq!((sortie(&banc, &id, Reseau::Tiktok), banc.fiche(&id).etape), (Some(attendue), etape));
    // Notée par erreur : elle redevient prévue.
    banc.ok(constater(&id, "tiktok", None));
    assert_eq!(sortie(&banc, &id, Reseau::Tiktok), Some(Sortie { prevue_le: Some(LUNDI.into()), ..Default::default() }));
    banc.ok(constater(&id, "youtube", Some(MARDI)));
    banc.ok(constater(&id, "youtube", None));
    assert_eq!(sortie(&banc, &id, Reseau::Youtube), None);
}

#[test]
fn ce_qui_n_est_pas_encore_arrive_ne_se_constate_pas() {
    let (banc, id) = pret();
    let dans = |ms: u64| date(millis() + ms);
    refuse(&banc, &id, constater(&id, "tiktok", Some(&dans(120_000))), CodeErreur::DemandeInvalide, "Cette date n'est pas encore passée. Note-la comme une sortie prévue.");
    // Deux horloges ne s'accordent jamais tout à fait.
    banc.ok(constater(&id, "tiktok", Some(&dans(30_000))));
    refuse(&banc, &id, noter(&id, None, &dans(120_000), 10), CodeErreur::DemandeInvalide, "Ce relevé est daté dans le futur. Vérifie sa date.");
    banc.ok(noter(&id, None, &dans(30_000), 10));
}

#[test]
fn des_chiffres_demandent_une_video_en_ligne_et_la_retiennent() {
    let (banc, id) = pret();
    let pas_en_ligne = "Dis d'abord que la vidéo est en ligne sur ce réseau.";
    refuse(&banc, &id, noter(&id, None, LUNDI, 10), CodeErreur::DemandeInvalide, pas_en_ligne);
    banc.ok(planifier(&id, &["tiktok"], Some(LUNDI)));
    refuse(&banc, &id, noter(&id, None, LUNDI, 10), CodeErreur::DemandeInvalide, pas_en_ligne);
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    banc.ok(noter(&id, None, MARDI, 10));
    refuse(&banc, &id, constater(&id, "tiktok", None), CodeErreur::DemandeInvalide, "Des chiffres sont notés pour cette sortie. Retire-les d'abord.");
    // Corriger la date ou le lien reste permis.
    banc.ok(constater(&id, "tiktok", Some(MARDI)));
    assert_eq!(vues(&banc, &id), [Some(10)]);
}

#[test]
fn les_releves_se_rangent_se_corrigent_et_se_retirent() {
    let (banc, id) = pret();
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    banc.ok(noter(&id, None, JEUDI, 300));
    banc.ok(noter(&id, None, LUNDI, 100));
    banc.ok(noter(&id, None, MARDI, 200));
    assert_eq!(vues(&banc, &id), [Some(100), Some(200), Some(300)]);
    // Ce qui n'a pas été noté n'est pas zéro.
    let premier = releves(&banc, &id).remove(0);
    assert_eq!((premier.chiffres, premier.par), (Chiffres { vues: Some(100), ..Default::default() }, Auteur::Utilisateur));
    // Corrigé, il garde son identifiant et reprend sa place.
    banc.ok(noter(&id, Some(&premier.id), "2026-01-09T17:00:00Z", 400));
    assert_eq!(vues(&banc, &id), [Some(200), Some(300), Some(400)]);
    assert_eq!(releves(&banc, &id)[2].id, premier.id);
    banc.ok(retirer(&id, &premier.id));
    assert_eq!(vues(&banc, &id), [Some(200), Some(300)]);
    for demande in [retirer(&id, &premier.id), noter(&id, Some(&premier.id), MARDI, 1)] {
        refuse(&banc, &id, demande, CodeErreur::Introuvable, "Ce relevé n'est plus là.");
    }
    let jamais_sortie = json!({ "type": "retirer_chiffres", "video": id, "reseau": "youtube", "releve": premier.id });
    refuse(&banc, &id, jamais_sortie, CodeErreur::Introuvable, "Ce relevé n'est plus là.");
}

#[test]
fn deux_cents_releves_au_plus() {
    let (mut banc, id) = pret();
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    let releve = |_| Releve { id: nouvel_id(), le: MARDI.into(), chiffres: Chiffres { vues: Some(1), ..Default::default() }, par: Auteur::Utilisateur };
    banc.ailleurs(&id, |f| f.sorties.get_mut(&Reseau::Tiktok).unwrap().releves = (0..RELEVES_MAX).map(releve).collect());
    banc.relancer();
    refuse(&banc, &id, noter(&id, None, MARDI, 2), CodeErreur::Plein, "Cette sortie a déjà 200 relevés. Retires-en, puis recommence.");
    // Corriger n'en ajoute pas.
    let connu = releves(&banc, &id)[7].id.clone();
    banc.ok(noter(&id, Some(&connu), MARDI, 2));
    assert_eq!(releves(&banc, &id).len(), RELEVES_MAX);
}

#[test]
fn les_chiffres_de_toutes_les_videos_la_sortie_la_plus_recente_d_abord() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    assert!(chiffres(&banc).is_empty());
    banc.ok(constater(&ids[0], "tiktok", Some(LUNDI)));
    banc.ok(noter(&ids[0], None, JEUDI, 300));
    banc.ok(noter(&ids[0], None, MARDI, 200));
    banc.ok(constater(&ids[0], "instagram", Some(JEUDI)));
    banc.ok(constater(&ids[1], "youtube", Some(MARDI)));
    banc.ok(planifier(&ids[2], &["tiktok"], Some(LUNDI)));
    let lignes = chiffres(&banc);
    let resume: Vec<_> = lignes.iter().map(|l| (&l.video, l.reseau, l.sortie_le.as_str(), l.dernier.as_ref().and_then(|r| r.chiffres.vues), l.releves)).collect();
    assert_eq!(resume, [(&ids[0], Reseau::Instagram, JEUDI, None, 0), (&ids[1], Reseau::Youtube, MARDI, None, 0), (&ids[0], Reseau::Tiktok, LUNDI, Some(300), 2)]);
}

/// Un relevé où seuls les J'aime sont notés ne fait pas oublier les vues d'avant.
#[test]
fn chaque_mesure_garde_sa_derniere_valeur_notee() {
    let (banc, id) = pret();
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    banc.ok(noter(&id, None, LUNDI, 100));
    banc.ok(noter(&id, None, MARDI, 12_400));
    banc.ok(json!({ "type": "noter_chiffres", "video": id, "reseau": "tiktok", "releve": null, "le": JEUDI, "chiffres": { "jaime": 310 } }));
    let ligne = chiffres(&banc).remove(0);
    assert_eq!(ligne.chiffres, Chiffres { vues: Some(12_400), jaime: Some(310), ..Default::default() });
    // Le dernier relevé reste tel qu'il a été noté.
    let dernier = ligne.dernier.unwrap();
    assert_eq!((dernier.le.as_str(), dernier.chiffres.vues), (JEUDI, None));
}

/// Une fiche retouchée à la main : la date impossible s'oublie, et tout le reste se lit.
#[test]
fn une_date_qui_n_existe_pas_s_oublie_sans_perdre_la_fiche() {
    let (mut banc, id) = pret();
    banc.ok(planifier(&id, &["instagram", "youtube"], Some(LUNDI)));
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    banc.ok(noter(&id, None, MARDI, 100));
    banc.ok(noter(&id, None, JEUDI, 200));
    banc.ailleurs(&id, |f| {
        f.sorties.get_mut(&Reseau::Instagram).unwrap().prevue_le = Some("2026-13-45".into());
        f.sorties.get_mut(&Reseau::Tiktok).unwrap().releves[0].le = "hier".into();
        // Une vraie date écrite autrement reste.
        f.sorties.get_mut(&Reseau::Youtube).unwrap().prevue_le = Some("2026-01-05T18:00:00.250+01:00".into());
    });
    banc.relancer();
    let au_calendrier: Vec<_> = banc.videos()[0].sorties.iter().map(|s| (s.reseau, s.prevue_le.clone())).collect();
    assert_eq!(au_calendrier, [(Reseau::Tiktok, None), (Reseau::Youtube, Some(LUNDI.into()))]);
    let ligne = chiffres(&banc).remove(0);
    assert_eq!((ligne.releves, ligne.chiffres.vues), (1, Some(200)));
    // Et la fiche se change encore.
    banc.ok(planifier(&id, &["instagram"], Some(MARDI)));
    assert_eq!(sortie(&banc, &id, Reseau::Instagram).unwrap().prevue_le.as_deref(), Some(MARDI));
    assert_eq!(vues(&banc, &id), [Some(200)]);
}

/// Un seul geste sur plusieurs réseaux : une seule entrée dans l'historique, et tout passe ou rien.
#[test]
fn une_mise_en_ligne_sur_plusieurs_reseaux_est_un_seul_geste() {
    let (banc, id) = pret();
    let partout = |le: &str| json!({ "type": "constater", "video": id, "le": le, "liens": { "tiktok": "https://example.com/1", "instagram": "" } });
    let avant = banc.historique().len();
    banc.ok(partout(LUNDI));
    assert_eq!(banc.historique().len(), avant + 1);
    let lien = |reseau| sortie(&banc, &id, reseau).map(|s| (s.sortie_le.unwrap(), s.lien));
    assert_eq!((lien(Reseau::Tiktok), lien(Reseau::Instagram)), (Some((LUNDI.into(), "https://example.com/1".into())), Some((LUNDI.into(), String::new()))));
    basculer(&banc, "annuler");
    assert!(banc.fiche(&id).sorties.is_empty());
    basculer(&banc, "retablir");
    // Des chiffres notés sur l'un retiennent les deux.
    banc.ok(noter(&id, None, MARDI, 10));
    let retirer_partout = json!({ "type": "constater", "video": id, "le": null, "liens": { "instagram": "", "tiktok": "" } });
    refuse(&banc, &id, retirer_partout, CodeErreur::DemandeInvalide, "Des chiffres sont notés pour cette sortie. Retire-les d'abord.");
}

/// Chaque action, faite, défaite, refaite ; refaite à l'identique, elle ne laisse rien dans l'historique.
#[test]
fn chaque_action_s_annule_se_retablit_et_ne_compte_pas_sans_effet() {
    let (banc, id) = pret();
    let etapes: [(&str, &dyn Fn() -> Value); 7] = [
        ("Sortie prévue", &|| planifier(&id, &["tiktok"], Some(LUNDI))),
        ("Mise en ligne notée", &|| constater(&id, "tiktok", Some(LUNDI))),
        ("Mise en ligne retirée", &|| constater(&id, "tiktok", None)),
        ("Sortie retirée du calendrier", &|| planifier(&id, &["tiktok"], None)),
        ("Mise en ligne notée", &|| constater(&id, "tiktok", Some(MARDI))),
        ("Chiffres notés", &|| noter(&id, None, MARDI, 10)),
        ("Chiffres corrigés", &|| noter(&id, Some(&releves(&banc, &id)[0].id), MARDI, 20)),
    ];
    let recu = banc.ecouter();
    for (quoi, demande) in etapes {
        let avant = nu(&banc, &id);
        banc.ok(demande());
        assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Videos { videos: None }], "{quoi}");
        let apres = nu(&banc, &id);
        assert_ne!(avant, apres);
        assert_eq!((dernier(&banc).quoi.as_str(), dernier(&banc).video.as_ref()), (quoi, Some(&id)));
        basculer(&banc, "annuler");
        assert_eq!(nu(&banc, &id), avant, "{quoi}");
        basculer(&banc, "retablir");
        assert_eq!(nu(&banc, &id), apres, "{quoi}");
        recu.try_iter().for_each(drop);
        if quoi != "Chiffres notés" {
            let entrees = banc.historique().len();
            let (Reponse::Planifier(rien) | Reponse::Constater(rien) | Reponse::NoterChiffres(rien)) = banc.ok(demande()) else { unreachable!() };
            assert_eq!((rien, banc.historique().len(), recu.try_iter().count()), (Fait { action: None }, entrees, 0), "{quoi}");
        }
    }
    let releve = releves(&banc, &id).remove(0);
    banc.ok(retirer(&id, &releve.id));
    assert_eq!(dernier(&banc).quoi, "Chiffres retirés");
    basculer(&banc, "annuler");
    assert_eq!(releves(&banc, &id), [releve]);
}

/// Annuler le titre d'il y a un mois ne doit pas faire oublier les chiffres de la semaine.
#[test]
fn annuler_une_action_ancienne_n_efface_pas_ce_qui_a_ete_note_depuis() {
    let (banc, id) = pret();
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Neuf" }));
    let titre = dernier(&banc).id;
    banc.ok(planifier(&id, &["tiktok"], Some(LUNDI)));
    let prevue = dernier(&banc).id;
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    banc.ok(noter(&id, None, MARDI, 10));
    let avant = nu(&banc, &id);
    for ancienne in [&titre, &prevue] {
        assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": ancienne }))), CodeErreur::ChangeAilleurs);
        assert_eq!(nu(&banc, &id), avant);
    }
    // Dans l'ordre, tout se défait.
    (0..4).for_each(|_| drop(basculer(&banc, "annuler")));
    assert_eq!((banc.fiche(&id).titre.as_str(), banc.fiche(&id).sorties.len()), ("Vidéo 0", 0));
}

/// Un relevé noté sur chaque ordinateur : les deux restent, dans l'ordre du temps.
#[test]
fn deux_ordinateurs_notent_chacun_un_releve() {
    let (banc, id) = pret();
    banc.ok(constater(&id, "tiktok", Some(LUNDI)));
    let la_bas = Releve { id: nouvel_id(), le: JEUDI.into(), chiffres: Chiffres { vues: Some(300), ..Default::default() }, par: Auteur::Utilisateur };
    banc.ailleurs(&id, |f| f.sorties.get_mut(&Reseau::Tiktok).unwrap().releves.push(la_bas));
    banc.ok(noter(&id, None, MARDI, 200));
    assert_eq!(vues(&banc, &id), [Some(200), Some(300)]);
}

#[test]
fn une_sortie_se_note_tout_ou_rien() {
    let preparer = || {
        let (banc, id) = pret();
        (banc, planifier(&id, &["tiktok", "instagram"], Some(LUNDI)))
    };
    super::coupures::couper(preparer, |banc| banc.videos()[0].sorties.len(), |_, _| {});
}
