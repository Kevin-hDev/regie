//! Revenir à une sauvegarde : tout ou rien, même coupé, et toujours défaisable.
#[cfg(unix)]
use super::plateau::*;
use super::sauvegardes::NOTES;
use super::*;
use crate::ecriture::coupure;
use regie_formats::{CodeErreur, Evenement, MotifSauvegarde};

fn revenir(banc: &Banc, nom: &str) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "revenir_a_sauvegarde", "nom": nom }))
}

/// Une sauvegarde de trois fiches, puis une fiche renommée, une retirée, une idée de plus.
fn change() -> (Banc, String, Vec<Id>) {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    let faite = banc.sauvegarder();
    banc.ok(json!({ "type": "renommer", "video": ids[0], "titre": "Neuf" }));
    banc.ok(json!({ "type": "retirer_videos", "videos": [ids[1]] }));
    banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "idee", "phrase": "Le lac en hiver", "notes": "", "etiquettes": [], "lien": "" } }));
    (banc, faite, ids)
}

fn titres(banc: &Banc) -> Vec<String> {
    let mut titres: Vec<_> = banc.videos().into_iter().map(|v| v.titre).collect();
    titres.sort();
    titres
}

fn retours(banc: &Banc) -> Vec<String> {
    banc.sauvegardes().into_iter().filter(|s| s.motif == MotifSauvegarde::Retour).map(|s| s.nom).collect()
}

/// Refusé, il n'a rien écrit : ni dans l'atelier, ni une sauvegarde de plus.
fn refuse(banc: &Banc, nom: &str) -> CodeErreur {
    let avant = (banc.notes(), banc.photo("ordi/sauvegardes"), fs::read(banc.chemin("ordi/reglages.json")).unwrap());
    let code = code(revenir(banc, nom));
    assert_eq!((banc.notes(), banc.photo("ordi/sauvegardes"), fs::read(banc.chemin("ordi/reglages.json")).unwrap()), avant, "{nom}");
    code
}

#[test]
fn revenir_puis_annuler_ce_retour() {
    let (mut banc, faite, _) = change();
    let (avant, voulu) = (banc.notes(), banc.contenu(&banc.dossier_des_sauvegardes().join(&faite)));
    assert_ne!(avant, voulu);
    let recu = banc.ecouter();
    let Reponse::RevenirASauvegarde(vue) = revenir(&banc, &faite).unwrap() else { unreachable!() };
    assert!(vue.atelier.is_some() && vue.illisibles.is_empty() && vue.conflits.is_empty());
    let annonces: Vec<_> = recu.try_iter().collect();
    for attendue in [Evenement::Sauvegardes, Evenement::Atelier, Evenement::Videos { videos: None }] {
        assert!(annonces.contains(&attendue), "{attendue:?} dans {annonces:?}");
    }
    assert_eq!(banc.notes(), voulu);
    assert_eq!(titres(&banc), ["Vidéo 0", "Vidéo 1", "Vidéo 2"]);
    banc.relancer();
    assert_eq!((banc.notes(), titres(&banc).len()), (voulu, 3));

    let retour = retours(&banc).remove(0);
    revenir(&banc, &retour).unwrap();
    assert_eq!(banc.notes(), avant);
    assert_eq!(titres(&banc), ["Neuf", "Vidéo 2"]);
}

/// Un fichier que l'ordinateur ne laisse pas remplacer : le retour se refuse en entier, et Régie sert toujours.
#[cfg(unix)]
#[test]
fn un_dossier_en_lecture_seule_ne_bloque_pas_regie() {
    let (mut banc, faite, _) = change();
    let avant = banc.notes();
    let fiches = banc.chemin(NOTES).join("fiches");
    super::fabrique::droits(&fiches, 0o555);
    let rendu = code(revenir(&banc, &faite));
    let (apres, vus) = (banc.notes(), titres(&banc));
    banc.relancer();
    let rouverte = titres(&banc);
    super::fabrique::droits(&fiches, 0o755);
    assert_eq!(rendu, CodeErreur::Disque);
    assert_eq!(apres, avant);
    assert_eq!((vus, rouverte), (vec!["Neuf".to_owned(), "Vidéo 2".to_owned()], vec!["Neuf".to_owned(), "Vidéo 2".to_owned()]));
    revenir(&banc, &faite).unwrap();
    assert_eq!(titres(&banc).len(), 3);
}

/// Fini à l'ouverture suivante, le retour d'une IA se dit à l'utilisateur comme s'il n'avait pas été coupé.
#[test]
fn le_retour_d_une_ia_coupe_en_route_se_dit_encore() {
    let mut finis = 0;
    for pas in 0..300 {
        let (mut banc, faite, _) = change();
        coupure::apres(Some(pas));
        let ia = crate::auteur::au_nom_de_l_ia(None);
        drop(revenir(&banc, &faite));
        drop(ia);
        coupure::apres(None);
        if banc.regie.etat().unwrap().reglages.retour.is_none() {
            continue;
        }
        banc.relancer();
        assert!(banc.demarrage().retour_ia.is_some(), "tu au pas {pas}");
        finis += 1;
        if finis == 3 {
            return;
        }
    }
    panic!("trop peu de coupures en route : {finis}");
}

/// Coupé n'importe où : l'atelier est celui d'avant ou celui de la sauvegarde, jamais un mélange. Que Régie soit rouverte, ou que le disque réponde de nouveau.
#[test]
fn coupe_a_chaque_pas_il_se_finit() {
    for relancee in [true, false] {
        let mut repris = 0;
        for pas in 0.. {
            let (mut banc, faite, _) = change();
            let dossier = banc.dossier_des_sauvegardes();
            let (avant, voulu) = (banc.notes(), banc.contenu(&dossier.join(&faite)));
            coupure::apres(Some(pas));
            let rendu = revenir(&banc, &faite);
            coupure::apres(None);
            let en_route = banc.regie.etat().unwrap().reglages.retour.is_some();
            if relancee {
                banc.relancer();
            }
            let vus = titres(&banc).len();
            let (lu, retours) = (banc.notes(), retours(&banc));
            assert!(lu == avant && vus == 2 && rendu.is_err() || lu == voulu && vus == 3, "à moitié au pas {pas} : {vus} vidéos");
            assert!(!en_route || lu == voulu, "retour oublié au pas {pas}");
            repris += u32::from(en_route);
            // L'état d'avant est là, entier, dès que l'atelier a changé.
            assert!(lu == avant || retours.len() == 1 && banc.contenu(&dossier.join(&retours[0])) == avant, "état d'avant perdu au pas {pas}");
            assert!(banc.regie.etat().unwrap().reglages.retour.is_none());
            assert!(!fs::read_to_string(banc.chemin("ordi/reglages.json")).unwrap().contains("\"retour\""));
            if rendu.is_ok() {
                break;
            }
            assert!(pas < 300);
        }
        assert!(repris > 8, "trop peu de coupures en route : {repris}");
    }
}

/// Coupé avant que le premier fichier change, avec une sauvegarde qui disparaît ou s'abîme avant la reprise.
#[test]
fn celle_qu_on_reprenait_a_disparu_on_retrouve_l_etat_d_avant() {
    for abimee in [false, true] {
        let mut vus = 0;
        for pas in 0..60 {
            let (mut banc, faite, _) = change();
            let (dossier, avant) = (banc.dossier_des_sauvegardes(), banc.notes());
            coupure::apres(Some(pas));
            let rendu = revenir(&banc, &faite);
            coupure::apres(None);
            if rendu.is_ok() {
                break;
            }
            if banc.regie.etat().unwrap().reglages.retour.is_none() {
                continue;
            }
            vus += 1;
            if abimee {
                fs::write(dossier.join(&faite).join("atelier.json"), "{").unwrap();
            } else {
                fs::remove_dir_all(dossier.join(&faite)).unwrap();
            }
            banc.relancer();
            assert_eq!(banc.notes(), avant, "au pas {pas}");
        }
        assert!(vus > 3, "{vus}");
    }
}

/// Un autre ordinateur ouvre l'atelier partagé avant que celui-ci finisse son retour : ce qu'il ajoute n'est dans aucune sauvegarde.
#[test]
fn ce_qui_arrive_pendant_la_coupure_reste() {
    let mut vus = 0;
    for pas in 0..60 {
        let (mut banc, faite, ids) = change();
        let mut voulu = banc.contenu(&banc.dossier_des_sauvegardes().join(&faite));
        coupure::apres(Some(pas));
        let rendu = revenir(&banc, &faite);
        coupure::apres(None);
        if rendu.is_ok() {
            break;
        }
        if banc.regie.etat().unwrap().reglages.retour.is_none() {
            continue;
        }
        vus += 1;
        let venue = "0123456789abcdef0123456789abcdef";
        let fiche = fs::read_to_string(banc.fichier_fiche(&ids[2])).unwrap().replace(ids[2].as_str(), venue);
        banc.poser(&format!("{NOTES}/fiches/{venue}.json"), fiche, 1);
        banc.relancer();
        let mut lu = banc.notes();
        assert!(lu.remove(Path::new(&format!("fiches/{venue}.json"))).is_some(), "effacée au pas {pas}");
        voulu.retain(|chemin, _| lu.contains_key(chemin) || panic!("{chemin:?} manque au pas {pas}"));
        assert_eq!(lu, voulu, "au pas {pas}");
    }
    assert!(vus > 3, "{vus}");
}

#[test]
fn abimee_disparue_ou_fabriquee_elle_se_refuse_sans_rien_ecrire() {
    let (banc, faite, _) = change();
    let dossier = banc.dossier_des_sauvegardes();
    let absolu = dossier.join(&faite).to_str().unwrap().to_owned();
    for faux in ["", "..", "../2026-12-27T08-05-09-main", &format!("../x/{faite}"), &format!("{faite}/.."), &absolu, "atelier.json"] {
        assert_eq!(refuse(&banc, faux), CodeErreur::DemandeInvalide, "{faux}");
        // La forme passée, le moteur ne s'en remet qu'à la liste.
        assert_eq!(crate::sauvegardes::revenir(&banc.regie, faux).unwrap_err().code, CodeErreur::Introuvable, "{faux}");
    }
    assert_eq!(refuse(&banc, "2026-01-01T00-00-00-main"), CodeErreur::Introuvable);
    // La bonne forme, mais pas un vrai dossier.
    fs::write(dossier.join("2026-01-01T00-00-00-main"), "x").unwrap();
    assert_eq!(refuse(&banc, "2026-01-01T00-00-00-main"), CodeErreur::Introuvable);

    let principal = dossier.join(&faite).join("atelier.json");
    let sain = fs::read_to_string(&principal).unwrap();
    let id = banc.demarrage().atelier.unwrap().fiche.id;
    for mauvais in ["", "{", &sain[..sain.len() / 2], &sain.replace(id.as_str(), "autre")] {
        fs::write(&principal, mauvais).unwrap();
        assert_eq!(refuse(&banc, &faite), CodeErreur::FichierIllisible);
    }
    fs::remove_file(&principal).unwrap();
    assert_eq!(refuse(&banc, &faite), CodeErreur::FichierIllisible);
    fs::remove_dir_all(dossier.join(&faite)).unwrap();
    assert_eq!(refuse(&banc, &faite), CodeErreur::Introuvable);
}

#[test]
fn ce_qu_une_version_plus_recente_a_ecrit_ne_se_remplace_pas_et_ne_revient_pas() {
    let (banc, faite, ids) = change();
    let vieillir = |chemin: &Path| {
        let sain = fs::read_to_string(chemin).unwrap();
        let mut lu: Value = serde_json::from_str(&sain).unwrap();
        lu["version"] = json!(9999);
        fs::write(chemin, lu.to_string()).unwrap();
        sain
    };
    let sauvegarde = banc.dossier_des_sauvegardes().join(&faite);
    for chemin in [sauvegarde.join("atelier.json"), sauvegarde.join(format!("fiches/{}.json", ids[0])), banc.fichier_fiche(&ids[2])] {
        let sain = vieillir(&chemin);
        assert_eq!(refuse(&banc, &faite), CodeErreur::FichierIllisible, "{chemin:?}");
        fs::write(&chemin, sain).unwrap();
    }
    revenir(&banc, &faite).unwrap();
}

/// Un atelier du rangement d'avant, et une sauvegarde sans les champs venus depuis.
#[test]
fn un_atelier_d_une_version_d_avant_revient_entier() {
    let (mut banc, elements) = super::convertir::ancien();
    banc.relancer();
    let faite = banc.sauvegarder();
    let principal = banc.dossier_des_sauvegardes().join(&faite).join("atelier.json");
    let mut fiche: Value = serde_json::from_slice(&fs::read(&principal).unwrap()).unwrap();
    for depuis in ["comptes", "lecons"] {
        fiche.as_object_mut().unwrap().remove(depuis);
    }
    fs::write(&principal, fiche.to_string()).unwrap();
    let voulu = banc.contenu(principal.parent().unwrap());
    banc.ok(json!({ "type": "retirer_elements", "elements": elements }));
    revenir(&banc, &faite).unwrap();
    assert_eq!(banc.notes(), voulu);
    assert_eq!((banc.elements().len(), titres(&banc).len()), (3, 3));
}

/// Le fichier principal s'abîme pendant que Régie est ouverte : c'est justement à ça que sert une sauvegarde.
#[test]
fn un_atelier_abime_revient() {
    let (banc, faite, _) = change();
    let voulu = banc.contenu(&banc.dossier_des_sauvegardes().join(&faite));
    fs::write(banc.chemin(NOTES).join("atelier.json"), "{").unwrap();
    revenir(&banc, &faite).unwrap();
    assert_eq!((banc.notes(), titres(&banc).len()), (voulu, 3));
}

#[test]
fn deux_ateliers_ne_se_melangent_pas() {
    let (banc, faite, _) = change();
    let choisir = |lieu: &str| {
        let lieu = banc.autoriser(lieu);
        banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }))
    };
    let (avant, voulu) = (banc.notes(), banc.contenu(&banc.dossier_des_sauvegardes().join(&faite)));
    // Coupé en route, puis un autre atelier : le retour attend le sien.
    let mut pas = 20;
    while banc.regie.etat().unwrap().reglages.retour.is_none() {
        coupure::apres(Some(pas));
        assert!(revenir(&banc, &faite).is_err());
        coupure::apres(None);
        pas += 1;
    }
    // Recoupé pendant sa reprise, quelques fichiers plus loin.
    coupure::apres(Some(8));
    assert!(banc.agir(json!({ "type": "videos" })).is_err());
    coupure::apres(None);
    choisir("autre");
    assert!(banc.sauvegardes().is_empty());
    let autre = banc.contenu(&banc.chemin("autre"));
    assert_eq!(code(revenir(&banc, &faite)), CodeErreur::Introuvable);
    banc.sauvegarder();
    assert_eq!((banc.sauvegardes().len(), banc.contenu(&banc.chemin("autre"))), (1, autre));
    assert!(banc.notes() != avant && banc.notes() != voulu);
    choisir("Regie");
    assert_eq!((banc.notes(), titres(&banc).len()), (voulu, 3));
    assert!(banc.sauvegardes().iter().any(|s| s.nom == faite));
}

/// La seconde Régie n'ouvre pas l'atelier : elle ne peut ni le copier ni le ramener en arrière.
#[test]
fn deux_regie_une_seule_revient() {
    let (banc, faite, _) = change();
    let avant = banc.notes();
    let seconde = ouvrir(banc.dossier.path(), "ordi");
    for demande in [json!({ "type": "revenir_a_sauvegarde", "nom": faite }), json!({ "type": "sauvegarder" })] {
        assert_eq!(seconde.agir(action(demande)).unwrap_err().code, CodeErreur::Occupe);
    }
    assert_eq!((banc.notes(), retours(&banc).len()), (avant, 0));
    revenir(&banc, &faite).unwrap();
}

#[cfg(unix)]
#[test]
fn pendant_un_travail_il_attend() {
    let outils = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(outils.path());
    let banc = Banc::avec(programmes);
    banc.poser("clips/lac/film.mp4", media("film.mp4"), 1);
    banc.poser("clips/lac/couverture.jpg", media("couverture.jpg"), 1);
    banc.ajouter("clips", "dossier");
    let faite = banc.sauvegarder();
    let travail = banc.preparer("lac", "lac/film.mp4").unwrap();
    super::fabrique::attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    assert_eq!(refuse(&banc, &faite), CodeErreur::Occupe);
    // Sauvegarder, lui, ne gêne personne.
    banc.sauvegarder();
    banc.ok(json!({ "type": "arreter_travail", "travail": travail.id }));
    banc.fin(&travail.id);
    revenir(&banc, &faite).unwrap();
}

/// Une note retouchée à la main ne mène nulle part, et n'empêche pas d'ouvrir Régie.
#[test]
fn une_note_retouchee_a_la_main_ne_mene_pas_dehors() {
    let (mut banc, faite, _) = change();
    let (atelier, avant) = (banc.demarrage().atelier.unwrap().fiche.id, banc.notes());
    banc.poser("ordi/sauvegardes/dehors/atelier.json", "{}", 1);
    for note in [json!(3), json!({ "atelier": "../x", "vers": faite, "avant": faite }), json!({ "atelier": atelier, "vers": "../dehors", "avant": "" })] {
        banc.regie.fermer();
        let chemin = banc.chemin("ordi/reglages.json");
        let mut reglages: Value = serde_json::from_slice(&fs::read(&chemin).unwrap()).unwrap();
        reglages["retour"] = note.clone();
        fs::write(&chemin, reglages.to_string()).unwrap();
        banc.relancer();
        assert_eq!((banc.notes(), titres(&banc).len()), (avant.clone(), 2), "{note}");
        assert!(banc.regie.etat().unwrap().reglages.retour.is_none());
    }
}
