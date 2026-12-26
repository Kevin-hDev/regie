//! Critère 9 : une annulation, un rétablissement, une action qui en oublie d'autres, coupés à chaque pas durable puis rouverts.
use super::coupures::couper;
use super::couvertures::{fabriquer, LIEU};
use super::historique::{actions, basculer};
use super::*;
use crate::ecriture::coupure;
use crate::reperes::empreinte;
use std::collections::BTreeSet;

/// Ce que l'utilisateur voit de sa vidéo : la fiche, ses fichiers, ses actions annulées ou non. Sans rien qui change d'un essai à l'autre.
fn etat(banc: &Banc) -> (String, Vec<(String, String)>, Vec<bool>) {
    let fiche = banc.fiche(&banc.videos()[0].id);
    let fabriques: Vec<_> = fiche.fabriques.values().map(|f| (&f.empreintes, &f.element)).collect();
    let vue = format!("{} {:?} {fabriques:?} {:?}", fiche.titre, fiche.pieces, fiche.retours.iter().map(|r| &r.texte).collect::<Vec<_>>());
    let mut fichiers: Vec<_> = fs::read_dir(banc.chemin("videos/v0")).unwrap().map(|e| e.unwrap()).map(|e| (e.file_name().into_string().unwrap(), fs::read_to_string(e.path()).unwrap())).collect();
    fichiers.sort();
    (vue, fichiers, actions(banc, None).iter().map(|a| a.annulee).collect())
}

/// Tout ce qui a été écrit un jour se retrouve, à sa place ou parmi ce que Régie garde.
fn rien_de_perdu(banc: &Banc, attendus: &[&str]) {
    let lieux = ["videos/v0", "Regie/Données de Régie/textes", "Regie/Données de Régie/couvertures"].map(|d| banc.chemin(d));
    let fichiers = lieux.iter().flat_map(walkdir::WalkDir::new).filter_map(Result::ok).filter(|e| e.file_type().is_file());
    let trouves: BTreeSet<String> = fichiers.map(|e| fs::read_to_string(e.path()).unwrap()).collect();
    assert!(attendus.iter().all(|a| trouves.contains(*a)), "perdu : {trouves:?}");
}

/// Le même banc, dans un autre dossier. Le refaire action par action attendrait le disque des centaines de fois.
fn copie(modele: &Banc) -> Banc {
    let dossier = tempfile::tempdir().unwrap();
    let [de, vers] = [modele.dossier.path(), dossier.path()].map(|d| dunce::canonicalize(d).unwrap());
    for entree in walkdir::WalkDir::new(&de).min_depth(1).into_iter().map(Result::unwrap) {
        let place = vers.join(entree.path().strip_prefix(&de).unwrap());
        if entree.file_type().is_dir() {
            fs::create_dir(place).unwrap();
        } else {
            fs::copy(entree.path(), place).unwrap();
        }
    }
    let reglages = vers.join("ordi/reglages.json");
    let texte = fs::read_to_string(&reglages).unwrap();
    // Comme le fichier les écrit : les barres d'un chemin de Windows y sont doublées.
    let [de, vers] = [&de, &vers].map(|d| serde_json::to_string(d).unwrap().trim_matches('"').to_owned());
    assert!(texte.contains(&de));
    fs::write(&reglages, texte.replace(&de, &vers)).unwrap();
    let regie = ouvrir(dossier.path(), "ordi");
    let banc = Banc { dossier, regie };
    banc.ok(json!({ "type": "demarrage" }));
    banc
}

fn aller_retour(geste: impl Fn(&Banc, &Id), attendus: &[&str]) {
    let mut modele = Banc::pret();
    let id = modele.poser_fiches(1).remove(0);
    geste(&modele, &id);
    let mut pas = Vec::new();
    for sens in ["annuler", "retablir"] {
        modele.relancer();
        pas.push(couper(|| (copie(&modele), json!({ "type": sens, "action": null })), etat, |banc, _| rien_de_perdu(banc, attendus)));
        basculer(&modele, sens);
    }
    // Windows n'a pas de troisième pas par écriture, celui qui rend le nom durable.
    let moins = if cfg!(windows) { 4 } else { 6 };
    assert!(pas.iter().all(|pas| *pas >= moins), "trop peu de pas coupés : {pas:?}");
}

#[test]
fn un_titre() {
    aller_retour(|banc, id| drop(banc.ok(json!({ "type": "renommer", "video": id, "titre": "Neuf" }))), &[]);
}

#[test]
fn un_texte_ecrit() {
    let ecrire = |banc: &Banc, id: &Id| {
        fs::write(banc.chemin("videos/v0/s.txt"), "avant").unwrap();
        banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": empreinte(b"avant") }));
    };
    aller_retour(ecrire, &["avant", "après"]);
}

#[test]
fn un_texte_cree() {
    aller_retour(|banc, id| drop(banc.ok(json!({ "type": "creer_texte", "video": id, "nom": "notes", "role": "script" }))), &[]);
}

#[test]
fn une_couverture_la_premiere_puis_la_suivante() {
    aller_retour(|banc, id| fabriquer(banc, id, "image une", Some("photo")), &["image une"]);
    let deux = |banc: &Banc, id: &Id| {
        fabriquer(banc, id, "image une", Some("photo"));
        fabriquer(banc, id, "image deux", None);
        assert_eq!(fs::read_to_string(banc.chemin("videos").join(LIEU)).unwrap(), "image deux");
    };
    aller_retour(deux, &["image une", "image deux"]);
}

fn trois_titres() -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    for titre in ["1", "2", "3"] {
        banc.ok(json!({ "type": "renommer", "video": id, "titre": titre }));
    }
    (banc, id)
}

#[test]
fn une_nouvelle_action_et_l_oubli_des_annulees_ne_font_qu_un() {
    let (modele, id) = trois_titres();
    basculer(&modele, "annuler");
    basculer(&modele, "annuler");
    let preparer = || (copie(&modele), json!({ "type": "ajouter_retour", "video": id, "instant_s": 1.0, "texte": "neuf", "point": null }));
    couper(preparer, etat, |banc, faite| {
        let annulees: Vec<bool> = actions(banc, Some(&banc.videos()[0].id)).iter().map(|a| a.annulee).collect();
        assert_eq!(annulees, if faite { vec![false, false] } else { vec![true, true, false] });
    });
}

/// Trois bascules de suite : la coupure peut tomber entre deux, jamais au milieu d'une.
#[test]
fn revenir_a_un_moment_s_arrete_toujours_sur_un_moment() {
    let (mut arrets, (modele, id)) = (BTreeSet::new(), trois_titres());
    for pas in 0..200 {
        let mut banc = copie(&modele);
        coupure::apres(Some(pas));
        let rendu = banc.agir(json!({ "type": "revenir_a", "video": id, "action": null }));
        coupure::apres(None);
        banc.relancer();
        let faites = actions(&banc, Some(&id)).iter().filter(|a| !a.annulee).count();
        let titre = banc.fiche(&id).titre;
        assert_eq!(titre, if faites == 0 { "Vidéo 0".into() } else { faites.to_string() }, "pas {pas}");
        arrets.insert(faites);
        if rendu.is_ok() {
            assert_eq!((faites, arrets.len()), (0, 4));
            return;
        }
    }
    unreachable!("jamais fini");
}

/// Coupe `action` une fois notée, avant sa première écriture.
fn couper_juste_notee(banc: &Banc, action: &Value) {
    let notee = |banc: &Banc| fs::read_dir(banc.chemin("ordi")).unwrap().any(|e| crate::historique::est_une_intention(&e.unwrap().file_name().to_string_lossy()));
    let couper = |banc: &Banc, pas| {
        coupure::apres(Some(pas));
        let rendu = banc.agir(action.clone());
        coupure::apres(None);
        rendu.is_err() && notee(banc)
    };
    let pas = (0..50).find(|pas| couper(&copie(banc), *pas)).unwrap();
    assert!(couper(banc, pas));
}

/// Entre la coupure et la réouverture, l'utilisateur a repris son fichier : la reprise le lui laisse.
#[test]
fn un_fichier_change_apres_la_coupure_reste_a_l_utilisateur() {
    let annuler = json!({ "type": "annuler", "action": null });
    let reprendre = |mut banc: Banc, lieu: &str| {
        let fichier = banc.chemin("videos").join(lieu);
        couper_juste_notee(&banc, &annuler);
        fs::write(&fichier, "à moi").unwrap();
        banc.relancer();
        assert_eq!(fs::read_to_string(&fichier).unwrap(), "à moi", "{lieu}");
        assert!(actions(&banc, None).iter().all(|a| !a.annulee), "{lieu}");
    };
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fabriquer(&banc, &id, "image une", None);
    fabriquer(&banc, &id, "image deux", None);
    reprendre(banc, LIEU);
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin("videos/v0/s.txt"), "avant").unwrap();
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": empreinte(b"avant") }));
    reprendre(banc, "v0/s.txt");
}

/// Sans rouvrir : ce qu'un second ordinateur lit dans le dossier partagé pendant que celui-ci est coupé.
#[test]
fn a_aucun_moment_une_fiche_ne_designe_une_couverture_disparue() {
    let modele = Banc::pret();
    let id = modele.poser_fiches(1).remove(0);
    fabriquer(&modele, &id, "image une", None);
    let mut vus = BTreeSet::new();
    for sens in ["annuler", "retablir"] {
        for pas in 0..200 {
            let banc = copie(&modele);
            coupure::apres(Some(pas));
            let rendu = banc.agir(json!({ "type": sens, "action": null }));
            coupure::apres(None);
            let fiche: Fiche = crate::fiches::lire(&banc.chemin("Regie/Données de Régie"), &id).unwrap().unwrap();
            let (designee, presente) = (fiche.pieces.contains_key(&regie_formats::Role::Couverture), banc.chemin("videos").join(LIEU).exists());
            assert!(presente || !designee, "{sens}, pas {pas}");
            vus.insert((sens, designee, presente));
            if rendu.is_ok() {
                break;
            }
        }
        basculer(&modele, sens);
    }
    // Les deux sens passent par le fichier présent que la fiche ne désigne pas encore, ou plus.
    assert!(["annuler", "retablir"].iter().all(|sens| vus.contains(&(*sens, false, true))), "{vus:?}");
}

/// Rendre un texte écrit dans le dossier de l'utilisateur : s'il ne se laisse pas faire, rien d'autre n'a changé.
#[cfg(unix)]
#[test]
fn un_dossier_de_videos_protege_ou_debranche_ne_bloque_ni_l_historique_ni_l_atelier() {
    use std::os::unix::fs::PermissionsExt;
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let texte = banc.chemin("videos/v0/s.txt");
    fs::write(&texte, "avant").unwrap();
    banc.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": "après", "empreinte": empreinte(b"avant") }));
    let annuler = json!({ "type": "annuler", "action": null });
    let proteger = |banc: &Banc, droits: u32| fs::set_permissions(banc.chemin("videos/v0"), fs::Permissions::from_mode(droits)).unwrap();
    let faite = etat(&banc);
    proteger(&banc, 0o555);
    let refus = banc.agir(annuler.clone());
    proteger(&banc, 0o755);
    assert_eq!((code(refus), etat(&banc)), (regie_formats::CodeErreur::Disque, faite));
    // Coupée une fois notée, puis le dossier n'est plus là : l'atelier s'ouvre, et l'annulation n'a pas eu lieu.
    couper_juste_notee(&banc, &annuler);
    fs::rename(banc.chemin("videos"), banc.chemin("ailleurs")).unwrap();
    banc.relancer();
    assert_eq!(actions(&banc, None).iter().map(|a| a.annulee).collect::<Vec<_>>(), [false, false]);
    fs::rename(banc.chemin("ailleurs"), banc.chemin("videos")).unwrap();
    assert_eq!(fs::read_to_string(&texte).unwrap(), "après");
    basculer(&banc, "annuler");
    assert_eq!(fs::read_to_string(&texte).unwrap(), "avant");
}
