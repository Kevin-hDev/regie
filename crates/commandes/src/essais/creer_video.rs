//! Une vidéo créée avant ses images : son dossier, son script, puis le film qu'on y dépose.
use super::historique::{basculer, dernier};
use super::idees::note;
use super::*;
use regie_formats::{CodeErreur, Decoupe, EtatFichier, Evenement, Role, VideoCreee};

fn liste(banc: &Banc) -> (Id, Etape) {
    let liste = banc.demarrage().atelier.unwrap().fiche.listes.remove(0);
    let etape = Etape::EnCours { liste: liste.id.clone(), etape: liste.etapes[0].id.clone() };
    (liste.id, etape)
}

pub(super) fn demande(banc: &Banc, titre: &str) -> Value {
    json!({ "type": "creer_video", "titre": titre, "liste": liste(banc).0, "idee": null, "accroche": null, "source": null })
}

fn avec(mut demande: Value, champ: &str, valeur: Value) -> Value {
    demande[champ] = valeur;
    demande
}

pub(super) fn creee(reponse: Reponse) -> VideoCreee {
    let Reponse::CreerVideo(creee) = reponse else { unreachable!("{reponse:?}") };
    creee
}

pub(super) fn creer(banc: &Banc, titre: &str) -> Id {
    creee(banc.ok(demande(banc, titre))).video
}

fn script(banc: &Banc, dossier: &str) -> String {
    fs::read_to_string(banc.chemin(&format!("Regie/Mes vidéos/{dossier}/1 Script/script.txt"))).unwrap()
}

/// Refusée, et rien n'est créé.
fn refuse(banc: &Banc, demande: Value, code: CodeErreur, phrase: &str) {
    let avant = (banc.photo("Regie"), banc.photo("videos"));
    let refus = banc.agir(demande).unwrap_err();
    assert_eq!((refus.code, refus.message.as_str()), (code, phrase));
    assert_eq!((banc.photo("Regie"), banc.photo("videos")), avant);
}

#[test]
fn elle_nait_avec_son_dossier_son_script_et_ce_dont_elle_vient() {
    let banc = Banc::sans_source();
    let (idee, accroche) = (banc.idee("idee", "Le lac en hiver"), banc.idee("accroche", "Personne ne te le dira."));
    let recu = banc.ecouter();
    let neuve = creee(banc.ok(avec(avec(demande(&banc, "Le lac gelé"), "idee", json!(idee)), "accroche", json!(accroche))));
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Atelier, Evenement::Idees, Evenement::Videos { videos: None }]);
    let fiche = banc.fiche(&neuve.video);
    assert_eq!((fiche.titre.as_str(), fiche.dossier.as_str(), &fiche.etape), ("Le lac gelé", "Le lac gelé", &liste(&banc).1));
    assert_eq!((fiche.idee.as_ref(), fiche.accroche.as_ref()), (Some(&idee), Some(&accroche)));
    let piece = &fiche.pieces[&Role::Script];
    assert_eq!((piece.chemin.as_str(), piece.choisi, fiche.pieces.len()), ("Le lac gelé/1 Script/script.txt", true, 1));
    assert_eq!(script(&banc, "Le lac gelé"), "Personne ne te le dira.");
    let mut dedans: Vec<_> = fs::read_dir(banc.chemin("Regie/Mes vidéos/Le lac gelé")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    dedans.sort();
    assert_eq!(dedans, ["1 Script", "2 Images", "3 Clips", "4 Voix et sons", "5 Montage", "6 Publication"]);
    assert_eq!((dernier(&banc).id, dernier(&banc).quoi.as_str()), (neuve.action, "Vidéo créée"));
    assert_eq!(banc.idees().iter().filter(|v| v.videos == [neuve.video.clone()]).count(), 2);
    let sources = banc.sources();
    assert_eq!((sources.len(), sources[0].nom.as_str(), sources[0].decoupe), (1, "Mes vidéos", Decoupe::Dossier));
    // La suivante va dans la même source ; sans accroche, son script est vide.
    creer(&banc, "La mer");
    assert_eq!((banc.sources().len(), script(&banc, "La mer").as_str()), (1, ""));
}

#[test]
fn son_dossier_a_un_nom_permis_partout_et_jamais_celui_d_un_autre() {
    let banc = Banc::sans_source();
    let dossier = |titre: &str| banc.fiche(&creer(&banc, titre)).dossier;
    assert_eq!(dossier("Pourquoi ? 1/2 : le \"vrai\""), "Pourquoi _ 1_2 _ le _vrai_");
    assert_eq!(dossier("CON"), "_CON");
    // Un nom que la relecture sauterait : le film déposé là ne se verrait jamais.
    assert_eq!(dossier("Ma vie.app"), "Ma vie.app 2");
    banc.poser("Regie/Mes vidéos/Le lac/1 Script/script.txt", "à moi", 1);
    assert_eq!(dossier("Le lac"), "Le lac 2");
    let trois = creer(&banc, "Le lac");
    assert_eq!((banc.fiche(&trois).dossier.as_str(), script(&banc, "Le lac").as_str()), ("Le lac 3", "à moi"));
    // Parti du disque, ou d'une vidéo retirée : ces vidéos peuvent revenir, leur place leur reste.
    fs::remove_dir_all(banc.chemin("Regie/Mes vidéos/Le lac 2")).unwrap();
    banc.ok(json!({ "type": "retirer_videos", "videos": [trois] }));
    fs::remove_dir_all(banc.chemin("Regie/Mes vidéos/Le lac 3")).unwrap();
    assert_eq!((dossier("LE LAC 2"), dossier("LE LAC 3")), ("LE LAC 2 2".into(), "LE LAC 3 2".into()));
}

#[test]
fn ce_qui_manque_se_dit_avant_de_rien_creer() {
    let banc = Banc::pret();
    let (idee, accroche) = (banc.idee("idee", "Le lac"), banc.idee("accroche", "Regarde ça."));
    let base = demande(&banc, "Le lac");
    refuse(&banc, avec(base.clone(), "liste", json!("absente")), CodeErreur::Introuvable, "Cette liste d'étapes n'existe plus.");
    for (champ, id) in [("idee", json!("absente")), ("accroche", json!("absente")), ("idee", json!(accroche)), ("accroche", json!(idee))] {
        refuse(&banc, avec(base.clone(), champ, id), CodeErreur::Introuvable, "Cette idée n'est plus là.");
    }
    refuse(&banc, avec(base.clone(), "source", json!("absente")), CodeErreur::Introuvable, "Ce dossier de vidéos n'est plus dans la liste.");
    banc.poser("vrac/a.mp4", "a", 1);
    banc.ajouter("vrac", "fichier");
    let vrac = banc.sources().pop().unwrap().id;
    refuse(&banc, avec(base.clone(), "source", json!(vrac)), CodeErreur::DemandeInvalide, "Choisis un dossier où chaque sous-dossier est une vidéo.");
    assert_eq!(fs::read_dir(banc.chemin("vrac")).unwrap().count(), 1);
    fs::rename(banc.chemin("videos"), banc.chemin("debranche")).unwrap();
    assert_eq!(code(banc.agir(avec(base, "source", json!("s")))), CodeErreur::SourceAbsente);
    assert!(!banc.chemin("videos").exists());
}

#[test]
fn elle_peut_naitre_dans_un_dossier_deja_suivi() {
    let banc = Banc::pret();
    let neuve = creee(banc.ok(avec(demande(&banc, "Le lac"), "source", json!("s"))));
    assert!(banc.chemin("videos/Vidéos de Régie/Le lac/script.txt").is_file() && fs::read_dir(banc.chemin("Regie/Mes vidéos")).unwrap().count() == 0);
    assert_eq!((banc.fiche(&neuve.video).source.as_str(), banc.sources().len()), ("s", 1));
}

/// Le film arrive des jours plus tard : c'est la même vidéo, pas une seconde.
#[test]
fn un_film_depose_plus_tard_rejoint_sa_fiche() {
    let mut banc = Banc::sans_source();
    let id = creer(&banc, "Le lac");
    assert_eq!((banc.relire().ajoutees, banc.videos().remove(0).fichier), (0, EtatFichier::Aucun));
    banc.relancer();
    banc.poser("Regie/Mes vidéos/Le lac/5 Montage/export final.mp4", "film", 1);
    banc.poser("Regie/Mes vidéos/Le lac/1 Script/autre script.txt", "pas celui-là", 1);
    let bilan = banc.relire();
    let vues = banc.videos();
    assert_eq!((bilan.ajoutees, vues.len(), &vues[0].id, vues[0].fichier), (0, 1, &id, EtatFichier::Present));
    let pieces = banc.fiche(&id).pieces;
    assert_eq!((pieces[&Role::Regarder].chemin.as_str(), pieces[&Role::Script].chemin.as_str()), ("Le lac/5 Montage/export final.mp4", "Le lac/1 Script/script.txt"));
}

#[test]
fn annuler_retire_la_fiche_et_laisse_les_fichiers() {
    let banc = Banc::sans_source();
    let id = creer(&banc, "Le lac");
    let action = dernier(&banc).id;
    banc.ok(json!({ "type": "annuler", "action": action }));
    assert_eq!((banc.videos().len(), banc.sources().len(), script(&banc, "Le lac").as_str()), (0, 1, ""));
    assert_eq!(banc.relire().ajoutees, 0);
    basculer(&banc, "retablir");
    assert_eq!((banc.videos()[0].id.clone(), banc.sources().len()), (id, 1));
    // La première s'annule encore, une seconde vidéo venue et une étape renommée entre-temps.
    let seconde = creer(&banc, "La mer");
    let mut listes = banc.demarrage().atelier.unwrap().fiche.listes;
    listes[0].etapes[0].nom = "Au brouillon".into();
    banc.ok(json!({ "type": "changer_listes", "listes": listes }));
    banc.ok(json!({ "type": "annuler", "action": action }));
    assert!(banc.videos().iter().map(|v| &v.id).eq([&seconde]) && banc.relire().ajoutees == 0);
    // Puis tout, un geste après l'autre : l'étape, la seconde, et le dossier suivi.
    (0..3).for_each(|_| drop(basculer(&banc, "annuler")));
    assert_eq!((banc.videos().len(), banc.sources().len()), (0, 0));
    // Son dossier suivi n'y est plus : elle ne revient pas toute seule.
    assert_eq!(code(banc.agir(json!({ "type": "retablir", "action": action }))), CodeErreur::ChangeAilleurs);
    // Son dossier est toujours là : la prochaine du même titre en prend un autre.
    assert_eq!(banc.fiche(&creer(&banc, "Le lac")).dossier, "Le lac 2");
}

/// « Mes vidéos » ajouté à la main, avec un seul film en vrac dedans : la découpe se devinerait par fichier, et plus rien ne s'y créerait.
#[test]
fn mes_videos_ajoute_a_la_main_recoit_encore_des_videos() {
    let banc = Banc::sans_source();
    banc.poser("Regie/Mes vidéos/film.mp4", "film", 1);
    let lieu = banc.autoriser("Regie/Mes vidéos");
    for voulue in [Value::Null, json!("fichier")] {
        let Reponse::ExaminerSource(vue) = banc.ok(json!({ "type": "examiner_source", "lieu": lieu, "decoupe": voulue })) else { unreachable!() };
        assert_eq!(vue.decoupe, Decoupe::Dossier);
    }
    banc.ok(json!({ "type": "ajouter_source", "lieu": lieu, "nom": "Mes vidéos", "decoupe": "fichier", "ignores": [] }));
    creer(&banc, "Le lac");
    assert_eq!((banc.videos().len(), banc.sources().len()), (1, 1));
}

#[test]
fn un_second_ordinateur_cree_dans_la_meme_source() {
    let banc = Banc::sans_source();
    creer(&banc, "Le lac");
    banc.regie.fermer();
    let banc = Banc { regie: ouvrir(banc.dossier.path(), "portable"), dossier: banc.dossier };
    let lieu = banc.autoriser("Regie");
    banc.ok(json!({ "type": "choisir_atelier", "lieu": lieu, "modele": "video_courte" }));
    creer(&banc, "La mer");
    banc.poser("Regie/Mes vidéos/Le lac/6 Publication/film.mp4", "film", 1);
    assert_eq!((banc.sources().len(), banc.relire().ajoutees, banc.videos().len()), (1, 0, 2));
}

/// Coupée n'importe où : une fiche a toujours son script entier, et un dossier resté seul ne gêne pas la suivante.
#[test]
fn coupee_elle_ne_laisse_ni_fiche_sans_dossier_ni_script_recouvert() {
    let preparer = || {
        let banc = Banc::sans_source();
        let accroche = banc.ok(json!({ "type": "ecrire_idee", "idee": null, "note": note("accroche", "Regarde ça.") }));
        assert!(matches!(accroche, Reponse::EcrireIdee(_)));
        banc.poser("Regie/Mes vidéos/Le lac/1 Script/script.txt", "à moi", 1);
        let demande = avec(demande(&banc, "Le lac"), "accroche", json!(banc.idees()[0].idee.id));
        (banc, demande)
    };
    // Coupée entre les deux, « Mes vidéos » est suivi sans la vidéo : la création suivante s'en sert.
    let pas = super::coupures::couper(preparer, |banc| banc.videos().len(), |banc, faite| {
        assert_eq!(script(banc, "Le lac"), "à moi");
        if faite {
            assert_eq!((banc.videos()[0].titre.as_str(), script(banc, "Le lac 2").as_str()), ("Le lac", "Regarde ça."));
        }
        assert_eq!(banc.relire().ajoutees, 0);
        let suivante = banc.fiche(&creer(banc, "Le lac"));
        assert_eq!(script(banc, &suivante.dossier), "");
        assert!(banc.videos().iter().all(|v| v.titre == "Le lac") && banc.sources().len() == 1);
    });
    assert!(pas >= 10, "trop peu de pas coupés : {pas}");
}

/// « Mes vidéos » venu d'un autre ordinateur se reconnaît à ses fichiers, jamais à un fichier d'ailleurs qu'une fiche citerait.
#[test]
fn une_fiche_qui_cite_dehors_ne_fait_pas_reconnaitre_mes_videos() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    banc.poser("perso/journal.txt", "à moi", 1);
    let venue = Id::try_from("venue".to_owned()).unwrap();
    banc.poser_source("venue", crate::atelier::MES_VIDEOS);
    {
        let mut etat = banc.regie.etat().unwrap();
        etat.reglages.sources.remove(&venue);
        crate::reglages::ecrire_reglages(&banc.regie.lieux.donnees, &etat.reglages).unwrap();
    }
    banc.ailleurs(&id, |f| {
        f.source = venue.clone();
        f.pieces.insert(Role::Script, super::menage::piece(banc.chemin("perso/journal.txt").to_str().unwrap()));
    });
    banc.relancer();
    let creee = creer(&banc, "Le lac");
    assert_ne!(banc.fiche(&creee).source, venue);
}
