//! Critères 2, 4 et 5 : la musique posée pour de vrai, puis ce que la fiche en dit quand un réglage change.
use super::bibliotheque::changer;
use super::historique::{basculer, dernier};
use super::musique::{avec, partie, piste};
use super::plateau::{media, programmes};
use super::*;
use regie_formats::{CodeErreur, EtatPose, EtatTravail, Role, Travail};

pub(super) const DEPART: &str = "videos/film/film.mp4";
pub(super) const FINALE: &str = "videos/film/film-finale.mp4";

/// Un morceau de la bibliothèque, avec un vrai son dans le dossier de Régie.
pub(super) fn ranger(banc: &Banc, id: &str) {
    changer(banc, id, |e| (e.titre, e.fichier) = (format!("Titre {id}"), "son.m4a".into())).unwrap();
    let dossier = banc.chemin("Regie/bibliotheque").join(id);
    fs::create_dir_all(&dossier).unwrap();
    fs::write(dossier.join("son.m4a"), media("son.m4a")).unwrap();
}

/// Le même morceau, à ce volume.
pub(super) fn a(db: f64) -> Value {
    json!([piste("p", vec![avec(partie("a", "calme"), json!({ "volume": db }))])])
}

/// La vidéo « film », et un morceau réglé dessus.
pub(super) fn regle(programmes: Programmes) -> (Banc, Id) {
    let banc = Banc::avec(programmes);
    banc.poser(DEPART, media("film.mp4"), 0);
    banc.ajouter("videos", "dossier");
    ranger(&banc, "calme");
    let id = banc.fiches()["film"].id.clone();
    banc.regler(&id, "ajouter", a(-19.0)).unwrap();
    (banc, id)
}

impl Banc {
    pub(super) fn lancer_la_pose(&self, video: &Id) -> Result<Travail, Erreur> {
        match self.agir(json!({ "type": "poser_musique", "video": video }))? {
            Reponse::PoserMusique(travail) => Ok(travail),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn poser_la_musique(&self, video: &Id) {
        let travail = self.lancer_la_pose(video).unwrap();
        assert_eq!(self.fin(&travail.id), EtatTravail::Fini { adresse: None });
    }

    pub(super) fn pose(&self) -> EtatPose {
        self.detail("film").musique.pose
    }

    fn refuse_de_poser(&self, video: &Id, code: CodeErreur, phrase: &str) {
        let avant = (self.photo("videos"), self.travaux().len());
        let refus = self.lancer_la_pose(video).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (code, phrase));
        assert_eq!((self.photo("videos"), self.travaux().len()), avant);
    }
}

#[test]
fn posee_puis_depassee_puis_a_jour_sans_la_reposer() {
    let (banc, id) = regle(programmes());
    let historique = banc.historique();
    let avant = banc.detail("film");
    assert_eq!((avant.musique.pose, avant.musique.depart.as_deref()), (EtatPose::Jamais, Some("film/film.mp4")));
    banc.poser_la_musique(&id);
    assert_eq!(banc.pose(), EtatPose::AJour);
    let fiche = banc.fiche(&id);
    let finale = &fiche.pieces[&Role::Finale];
    assert_eq!((finale.chemin.as_str(), finale.choisi), ("film/film-finale.mp4", false));
    assert_eq!(finale.repere, crate::reperes::repere(&banc.chemin(FINALE)).unwrap());
    // Rien n'est à annuler, et ce qui se regarde ne change pas.
    assert_eq!((banc.historique(), &fiche.pieces[&Role::Regarder]), (historique, &avant.fiche.pieces[&Role::Regarder]));
    banc.refuse_de_poser(&id, CodeErreur::DemandeInvalide, "Cette musique est déjà posée, avec ces réglages. Change quelque chose avant de la reposer.");

    banc.regler(&id, "volume", a(-12.0)).unwrap();
    assert_eq!(banc.pose(), EtatPose::Depassee);
    basculer(&banc, "annuler");
    assert_eq!(banc.pose(), EtatPose::AJour);
    basculer(&banc, "retablir");
    let premiere = banc.photo("videos");
    banc.poser_la_musique(&id);
    assert_eq!(banc.pose(), EtatPose::AJour);
    let seconde = banc.photo("videos");
    // Le même fichier, refait à sa place.
    assert!(premiere.keys().eq(seconde.keys()) && premiere != seconde);
    assert_eq!(banc.fiche(&id).fabriques[&Role::Finale].empreintes.len(), 2);
    basculer(&banc, "annuler");
    assert_eq!(banc.pose(), EtatPose::Depassee);
}

#[test]
fn chaque_refus_dit_pourquoi_avant_de_lancer_quoi_que_ce_soit() {
    let (banc, id) = regle(programmes());
    let refuse = |code, phrase: &str| banc.refuse_de_poser(&id, code, phrase);
    let coupee = json!([avec(a(-19.0)[0].clone(), json!({ "coupee": true }))]);
    banc.regler(&id, "silence", coupee).unwrap();
    refuse(CodeErreur::DemandeInvalide, "Toutes les pistes sont coupées : il n'y a rien à poser. Rallumes-en une, puis recommence.");
    banc.regler(&id, "retirer", json!([])).unwrap();
    refuse(CodeErreur::DemandeInvalide, "La musique de cette vidéo est encore à choisir. Ajoute un morceau, puis recommence.");
    banc.decider(&id, "sans", &[]).unwrap();
    refuse(CodeErreur::DemandeInvalide, "Tu as choisi de laisser cette vidéo sans musique. Ajoute un morceau, puis recommence.");
    banc.decider(&id, "deja_dedans", &[]).unwrap();
    refuse(CodeErreur::DemandeInvalide, "Cette vidéo a déjà sa musique : une seconde se mélangerait à elle. Dis d'abord qu'elle n'en a pas.");
    banc.decider(&id, "a_choisir", &[]).unwrap();
    banc.regler(&id, "ajouter", a(-19.0)).unwrap();

    let son = banc.chemin("Regie/bibliotheque/calme/son.m4a");
    fs::rename(&son, banc.chemin("ailleurs.m4a")).unwrap();
    refuse(CodeErreur::Introuvable, "« Titre calme » : le fichier de ce morceau n'est plus là. Remplace-le, puis recommence.");
    // Un lien vers un autre fichier de l'ordinateur n'est pas ce morceau.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(banc.chemin("ailleurs.m4a"), &son).unwrap();
        assert_eq!(banc.lancer_la_pose(&id).unwrap_err().code, CodeErreur::HorsLimites);
        fs::remove_file(&son).unwrap();
    }
    fs::rename(banc.chemin("ailleurs.m4a"), &son).unwrap();
    fs::rename(banc.chemin(DEPART), banc.chemin("film.mp4")).unwrap();
    refuse(CodeErreur::Introuvable, "Ce fichier n'est plus là. Vérifie qu'il n'a pas été déplacé, puis recommence.");
    fs::rename(banc.chemin("videos"), banc.chemin("debranche")).unwrap();
    assert_eq!(banc.lancer_la_pose(&id).unwrap_err().code, CodeErreur::SourceAbsente);
    fs::rename(banc.chemin("debranche"), banc.chemin("videos")).unwrap();
    banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": null }));
    let refus = banc.lancer_la_pose(&id).unwrap_err();
    assert_eq!(refus.message, "Régie ne sait pas quelle vidéo prendre. Désigne d'abord la vidéo à regarder.");
}

#[test]
fn un_programme_absent_se_dit_tout_de_suite() {
    let (banc, id) = regle(Programmes { ffmpeg: None, ffprobe: None });
    assert_eq!(banc.lancer_la_pose(&id).unwrap_err().code, CodeErreur::ProgrammeAbsent);
    assert_eq!(banc.travaux().len(), 0);
}

/// Critère 4, et la pose part toujours de la vidéo sans musique, même quand c'est la version finale qui se regarde.
#[test]
fn dix_poses_ne_touchent_jamais_a_la_video_de_depart() {
    let (banc, id) = regle(programmes());
    let photo = || banc.photo("videos").into_iter().map(|(chemin, empreinte)| (chemin.file_name().unwrap().to_string_lossy().into_owned(), empreinte)).collect::<Vec<_>>();
    let depart = photo();
    banc.poser_la_musique(&id);
    banc.ok(json!({ "type": "designer", "video": id, "role": "regarder", "chemin": "film/film-finale.mp4" }));
    assert_eq!((banc.pose(), banc.detail("film").musique.depart.as_deref()), (EtatPose::AJour, Some("film/film.mp4")));
    for fois in 2..=10 {
        banc.regler(&id, "volume", a(-20.0 - f64::from(fois))).unwrap();
        assert_eq!(banc.pose(), EtatPose::Depassee);
        banc.poser_la_musique(&id);
        assert_eq!(banc.pose(), EtatPose::AJour);
        let apres = photo();
        assert_eq!((apres.len(), &apres[1]), (2, &depart[0]));
    }
    let fabrique = banc.fiche(&id).fabriques.remove(&Role::Finale).unwrap();
    assert_eq!((fabrique.depart.as_deref(), fabrique.empreintes.len()), (Some("film/film.mp4"), 10));
}

/// Critère 5.
#[test]
fn une_version_finale_choisie_par_l_utilisateur_revient_par_annuler() {
    let (banc, id) = regle(programmes());
    banc.poser("videos/film/la mienne.mp4", "ma version", 0);
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "film/la mienne.mp4" }));
    let choisie = banc.fiche(&id).pieces[&Role::Finale].clone();
    banc.poser_la_musique(&id);
    let finale = || banc.fiche(&id).pieces[&Role::Finale].clone();
    assert_eq!((finale().chemin.as_str(), finale().choisi), ("film/film-finale.mp4", false));
    assert_eq!((dernier(&banc).quoi.as_str(), dernier(&banc).video.as_ref()), ("Musique posée à la place de ta version finale", Some(&id)));
    let posee = banc.photo("videos");
    basculer(&banc, "annuler");
    assert_eq!((finale(), banc.photo("videos")), (choisie.clone(), posee.clone()));
    basculer(&banc, "retablir");
    assert_eq!((finale().chemin.as_str(), banc.photo("videos")), ("film/film-finale.mp4", posee));
    basculer(&banc, "annuler");
    // Le fichier posé est à jour, mais ce n'est plus lui, la version finale : la reposer a un sens.
    banc.poser_la_musique(&id);
    assert_eq!(finale().chemin, "film/film-finale.mp4");
    // Choisie par l'utilisateur, la version de Régie le reste quand elle est refaite.
    banc.ok(json!({ "type": "designer", "video": id, "role": "finale", "chemin": "film/film-finale.mp4" }));
    banc.regler(&id, "volume", a(-12.0)).unwrap();
    let historique = banc.historique();
    banc.poser_la_musique(&id);
    assert_eq!((finale().choisi, banc.historique(), banc.pose()), (true, historique, EtatPose::AJour));
}
