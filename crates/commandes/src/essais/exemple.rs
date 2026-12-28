//! Entrer dans l'exemple, s'en servir, en sortir : l'atelier de l'utilisateur n'en sait rien.
use super::fabrique::chemin_de;
#[cfg(unix)]
use super::plateau::{ffmpeg_sans_fin, vivant};
use super::*;
use crate::sources::PENDANT;
use regie_formats::Exigence::{AucunRetour, Couverture, Legende, Musique};
use regie_formats::{AtelierVu, ChoixMusique, CodeErreur, Demarrage, EtatFichier, EtatRetour, Evenement, GenreIdee, Reseau, Role};
use std::collections::BTreeMap;
use std::sync::Arc;

impl Banc {
    pub(super) fn essayer(&self) -> Result<AtelierVu, Erreur> {
        match self.agir(json!({ "type": "essayer_exemple" }))? {
            Reponse::EssayerExemple(vu) => Ok(vu),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn quitter(&self) -> Demarrage {
        let Reponse::QuitterExemple(d) = self.ok(json!({ "type": "quitter_exemple" })) else { unreachable!() };
        d
    }

    pub(super) fn demarrage(&self) -> Demarrage {
        let Reponse::Demarrage(d) = self.ok(json!({ "type": "demarrage" })) else { unreachable!() };
        d
    }

    fn etapes(&self) -> BTreeMap<String, String> {
        let nom = |e: Etape| match e {
            Etape::EnCours { etape, .. } => etape.to_string(),
            autre => format!("{autre:?}"),
        };
        self.videos().into_iter().map(|v| (v.titre, nom(v.etape))).collect()
    }
}

#[test]
fn l_exemple_montre_huit_videos_a_plusieurs_etapes() {
    let banc = Banc::nu();
    let vu = banc.essayer().unwrap();
    assert!(vu.exemple && vu.sources.len() == 1 && vu.sources[0].presente);
    assert_eq!((vu.sources[0].nom.as_str(), vu.sources[0].videos), ("Potager au balcon", 8));
    let attendues = [
        ("Arroser au bon moment", "finition"), ("Basilic qui repart", "Publiee"), ("Fraises suspendues", "ATrier"), ("La menthe à part", "finition"),
        ("Partir une semaine sans arroser", "tournage-montage"), ("Radis en 25 jours", "prete"), ("Semis en boîte à œufs", "idee"), ("Tomates cerises en pot", "finition"),
    ];
    assert_eq!(banc.etapes(), attendues.map(|(t, e)| (t.to_owned(), e.to_owned())).into());

    let tomates = banc.detail("Tomates cerises en pot");
    assert!(chemin_de(&tomates.fiche, Role::Regarder).unwrap().ends_with("final.mp4"));
    assert_eq!(tomates.fiche.pieces.len(), 5, "{:?}", tomates.fiche.pieces);
    assert_eq!(tomates.fichiers.len(), 6);
    let retours = &tomates.fiche.retours;
    assert!(retours.iter().any(|r| r.etat == EtatRetour::Fait) && retours.iter().any(|r| r.etat == EtatRetour::Ouvert && r.point.is_some()));
    assert!(banc.detail("Arroser au bon moment").fiche.retours.iter().any(|r| r.reponse.is_some()));
    assert_eq!(banc.vue("Semis en boîte à œufs").fichier, EtatFichier::Aucun);
    // Chaque vidéo en finition attend autre chose, et ce qui est prêt ou publié a déjà sa musique.
    let manque = |titre: &str| banc.vue(titre).manque.into_iter().filter(|m| m.maintenant).map(|m| m.quoi).collect::<Vec<_>>();
    assert_eq!(manque("Tomates cerises en pot"), [AucunRetour]);
    assert_eq!(manque("La menthe à part"), [Legende]);
    assert_eq!(manque("Arroser au bon moment"), [Musique, Couverture, Legende, AucunRetour]);
    for titre in ["Radis en 25 jours", "Basilic qui repart"] {
        assert_eq!(banc.detail(titre).fiche.musique.choix, ChoixMusique::DejaDedans);
    }
    // Le calendrier, les chiffres et les idées ont déjà de quoi montrer.
    let sorties = |titre: &str| banc.detail(titre).fiche.sorties;
    assert!(sorties("Radis en 25 jours").values().all(|s| s.sortie_le.is_none() && s.prevue_le.as_deref() > Some(maintenant().as_str())));
    assert_eq!(sorties("Radis en 25 jours").len(), 2);
    let publiee = sorties("Basilic qui repart");
    assert!(publiee.len() == 1 && publiee.values().all(|s| s.releves.len() == 2 && s.sortie_le.as_deref().is_some_and(|le| le < s.releves[0].le.as_str())));
    let idees = banc.idees();
    let genres = [GenreIdee::Idee, GenreIdee::Accroche].map(|genre| idees.iter().filter(|i| i.idee.note.genre == genre).count());
    assert_eq!((genres, idees.iter().flat_map(|i| &i.videos).collect::<Vec<_>>()), ([2, 1], vec![&banc.vue("Radis en 25 jours").id]));
    let depart = banc.demarrage().atelier.unwrap();
    assert!(depart.exemple);
    let [compte] = &depart.fiche.comptes[..] else { unreachable!() };
    assert_eq!(compte.reseaux.keys().copied().collect::<Vec<_>>(), [Reseau::Tiktok, Reseau::Instagram]);
}

/// Rien n'y est à retrouver, et une annulation n'y défait jamais ce que l'utilisateur n'a pas fait.
#[test]
fn l_exemple_arrive_fini_et_sans_historique() {
    let banc = Banc::nu();
    banc.essayer().unwrap();
    assert!(banc.historique().is_empty());
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::Introuvable);
    let avant = banc.etapes();
    let bilan = banc.relire();
    assert_eq!((bilan.ajoutees, bilan.retrouvees, bilan.introuvables), (0, 0, 0));
    assert_eq!(banc.etapes(), avant);
}

#[test]
fn rappele_ou_rouvert_il_garde_ce_qu_on_y_a_fait() {
    let mut banc = Banc::nu();
    let premier = banc.essayer().unwrap();
    let id = banc.vue("Fraises suspendues").id;
    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Mes fraises" }));
    assert_eq!(banc.essayer().unwrap().fiche.id, premier.fiche.id);
    assert_eq!(banc.vue("Mes fraises").id, id);
    banc.relancer();
    let rouvert = banc.demarrage().atelier.unwrap();
    assert!(rouvert.exemple && rouvert.fiche.id == premier.fiche.id && rouvert.sources[0].presente);
    assert_eq!(banc.vue("Mes fraises").id, id);
}

#[test]
fn quitter_au_premier_lancement_y_revient_et_n_en_laisse_rien() {
    let banc = Banc::nu();
    let recu = banc.ecouter();
    banc.essayer().unwrap();
    let adresse = banc.detail("Tomates cerises en pot").fichiers.into_iter().find_map(|f| f.adresse).unwrap();
    assert!(banc.regie.media(&adresse).is_ok());
    let apres = banc.quitter();
    assert!(apres.atelier.is_none() && apres.atelier_perdu.is_none());
    assert!(!banc.chemin("ordi/exemple").exists());
    assert_eq!(code(banc.regie.media(&adresse).map(|_| Reponse::Travaux(Vec::new()))), CodeErreur::Introuvable);
    let annonces: Vec<Evenement> = recu.try_iter().filter(|e| !matches!(e, Evenement::Travail { .. })).collect();
    let tout = [Evenement::Atelier, Evenement::Videos { videos: None }];
    assert_eq!(annonces, [tout.clone(), tout].concat());
    // Hors de l'exemple, quitter ne fait rien.
    assert!(banc.quitter().atelier.is_none());
}

#[test]
fn l_atelier_de_l_utilisateur_n_en_sait_rien() {
    let mut banc = Banc::pret();
    banc.poser_fiches(2);
    fs::write(banc.chemin("videos/v0/film.mp4"), "film").unwrap();
    let photos = |banc: &Banc| (banc.photo("Regie"), banc.photo("videos"), fs::read_to_string(banc.chemin("ordi/reglages.json")).unwrap());
    let avant = photos(&banc);
    let lieu = banc.demarrage().atelier.unwrap().lieu;

    banc.essayer().unwrap();
    // Son propre dossier ne s'y ajoute pas : quitter effacerait les anciennes versions de ses vrais textes.
    let videos = banc.autoriser("videos");
    for demande in [json!({ "type": "examiner_source", "lieu": videos, "decoupe": null }), json!({ "type": "ajouter_source", "lieu": videos, "nom": "Films", "decoupe": "dossier" })] {
        assert_eq!(code(banc.agir(demande)), CodeErreur::DemandeInvalide);
    }
    let sienne = banc.demarrage().atelier.unwrap().sources[0].id.clone();
    assert_eq!(code(banc.agir(json!({ "type": "retrouver_source", "source": sienne, "lieu": videos }))), CodeErreur::DemandeInvalide);
    banc.relancer();
    assert_eq!(banc.videos().len(), 8);
    let apres = banc.quitter();
    assert!(apres.atelier.as_ref().is_some_and(|a| !a.exemple && a.lieu == lieu && a.sources[0].presente));
    assert_eq!(photos(&banc), avant);
    assert_eq!(banc.videos().len(), 2);
}

#[test]
fn efface_a_la_main_pendant_qu_on_y_est_il_se_refait() {
    let mut banc = Banc::sans_source();
    banc.essayer().unwrap();
    fs::remove_dir_all(banc.chemin("ordi/exemple/Regie")).unwrap();
    // Refait pendant qu'un écran relit la liste : il ne s'ouvre jamais à moitié.
    std::thread::scope(|fils| {
        let refait = fils.spawn(|| banc.essayer().unwrap());
        while !refait.is_finished() {
            // Tant que rien n'a commencé, la liste dit qu'il n'y a plus d'atelier.
            if let Ok(Reponse::Videos(videos)) = banc.agir(json!({ "type": "videos" })) {
                assert!([0, 8].contains(&videos.len()), "{}", videos.len());
            }
        }
        assert_eq!(refait.join().unwrap().sources[0].videos, 8);
    });
    fs::remove_dir_all(banc.chemin("ordi/exemple")).unwrap();
    assert!(banc.demarrage().atelier.is_some_and(|a| !a.exemple));
    banc.relancer();
    assert!(banc.quitter().atelier.is_some_and(|a| !a.exemple));
}

/// Écrits avant que l'exemple existe.
#[test]
fn les_reglages_d_une_version_sans_exemple_se_lisent() {
    let mut banc = Banc::pret();
    let texte = fs::read_to_string(banc.chemin("ordi/reglages.json")).unwrap();
    assert!(!texte.contains("exemple"), "{texte}");
    banc.relancer();
    assert!(banc.demarrage().atelier.is_some_and(|a| !a.exemple));
}

#[test]
fn choisir_son_dossier_fait_sortir_de_l_exemple() {
    let mut banc = Banc::nu();
    banc.essayer().unwrap();
    // Dans l'exemple, il partirait avec lui.
    let dedans = banc.autoriser("ordi/exemple/a-moi");
    assert_eq!(code(banc.agir(json!({ "type": "choisir_atelier", "lieu": dedans, "modele": "vide" }))), CodeErreur::DemandeInvalide);
    let lieu = banc.autoriser("Regie");
    // Le disque refuse de noter le choix : on est toujours dans l'exemple. L'atelier, lui, est créé et servira.
    banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    banc.essayer().unwrap();
    crate::ecriture::coupure::apres(Some(0));
    let rate = banc.agir(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" }));
    crate::ecriture::coupure::apres(None);
    assert!(rate.is_err() && banc.videos().len() == 8);
    let Reponse::ChoisirAtelier(vu) = banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "vide" })) else { unreachable!() };
    assert!(!vu.exemple && vu.sources.is_empty());
    banc.relancer();
    assert!(banc.demarrage().atelier.is_some_and(|a| a.lieu == lieu));
    assert!(!banc.chemin("ordi/exemple").exists());
}

/// Un grand dossier met du temps à se lire : on a pu entrer dans l'exemple entre-temps.
#[test]
fn un_dossier_de_l_utilisateur_n_arrive_pas_dans_l_exemple() {
    let banc = Banc::sans_source();
    banc.poser("films/un/film.mp4", "film", 1);
    let Banc { dossier, regie } = banc;
    let regie = Arc::new(regie);
    let autre = Arc::clone(&regie);
    PENDANT.set(Some(Box::new(move || {
        autre.agir(action(json!({ "type": "essayer_exemple" }))).unwrap();
    })));
    let lieu = regie.autoriser(&[dunce::canonicalize(dossier.path()).unwrap().join("films")]).unwrap().remove(0);
    let rendu = regie.agir(action(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Films", "decoupe": "dossier" })));
    assert_eq!(code(rendu), CodeErreur::DemandeInvalide);
    let Reponse::Demarrage(d) = regie.agir(action(json!({ "type": "demarrage" }))).unwrap() else { unreachable!() };
    assert!(d.atelier.is_some_and(|a| a.exemple && a.sources.len() == 1));
}

/// Ou ouvrir un autre dossier de Régie : ce qu'on ajoutait au premier n'arrive pas dans le second.
#[test]
fn un_dossier_n_arrive_pas_dans_l_atelier_ouvert_entre_temps() {
    let banc = Banc::sans_source();
    banc.poser("films/un/film.mp4", "film", 1);
    let (lieu, second) = (banc.autoriser("films"), banc.autoriser("Second"));
    let Banc { dossier: _dossier, regie } = banc;
    let regie = Arc::new(regie);
    let (autre, la) = (Arc::clone(&regie), second.clone());
    PENDANT.set(Some(Box::new(move || {
        autre.agir(action(json!({ "type": "choisir_atelier", "lieu": la, "modele": "vide" }))).unwrap();
    })));
    let rendu = regie.agir(action(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Films", "decoupe": "dossier" })));
    assert_eq!(code(rendu), CodeErreur::ChangeAilleurs);
    let Reponse::Demarrage(d) = regie.agir(action(json!({ "type": "demarrage" }))).unwrap() else { unreachable!() };
    assert!(d.atelier.is_some_and(|a| a.lieu == second && a.sources.is_empty()));
}

#[cfg(unix)]
#[test]
fn quitter_arrete_ce_qui_tourne_sur_l_exemple() {
    let dossier = tempfile::tempdir().unwrap();
    let (programmes, numero) = ffmpeg_sans_fin(dossier.path());
    let banc = Banc::avec(programmes);
    banc.essayer().unwrap();
    let chemin = chemin_de(&banc.detail("Fraises suspendues").fiche, Role::Regarder).unwrap().to_owned();
    let travail = banc.preparer("Fraises suspendues", &chemin).unwrap();
    fabrique::attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
    banc.quitter();
    assert!(!vivant(&numero));
    assert_eq!(banc.fin(&travail.id), regie_formats::EtatTravail::Arrete);
    assert!(!banc.chemin("ordi/exemple").exists());
}
