//! « Ajouter » : ce qui entre dans un montage, désigné ou copié, et ce qui est refusé. Avec le vrai FFmpeg.
use super::preparer::Atelier;
use super::*;
use crate::essais::plateau::{fabriquer, media, programmes};
use regie_formats::{CodeErreur, EtatTravail, GenreTravail, Travail};
use std::fs;

pub(super) const TOURNEE: &str = "-display_rotation 90 -f lavfi -i testsrc2=s=640x360:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p";

impl Atelier {
    pub(super) fn source(&self) -> Id {
        self.scene.banc.sources().remove(0).id
    }

    /// Un fichier fabriqué dans le dossier de la vidéo, désigné comme le fait l'écran.
    pub(super) fn poser_dedans(&self, nom: &str, recette: &str) -> Value {
        let sortie = self.dossier.path().join(nom);
        match recette.strip_prefix("aplats ") {
            Some(transfert) => super::preparer::aplats(&sortie, transfert),
            None => fabriquer(&sortie, recette),
        }
        self.scene.banc.poser(&format!("videos/film/{nom}"), fs::read(&sortie).unwrap(), 0);
        json!({ "type": "fichier", "source": self.source(), "chemin": format!("film/{nom}") })
    }

    /// Un fichier venu d'ailleurs, choisi par l'utilisateur.
    pub(super) fn dehors(&self, nom: &str, contenu: Vec<u8>) -> Value {
        self.scene.banc.poser(&format!("perso/{nom}"), contenu, 30);
        json!({ "type": "lieu", "lieu": self.scene.banc.autoriser(&format!("perso/{nom}")) })
    }

    pub(super) fn demander(&self, ajouts: Value, copier: bool, a_s: Option<f64>, remplace: Option<&Id>) -> Result<Travail, Erreur> {
        let demande = json!({ "type": "ajouter_au_montage", "video": self.scene.id, "ajouts": ajouts, "copier": copier, "a_s": a_s, "remplace": remplace });
        self.scene.banc.agir(demande).map(|reponse| {
            let Reponse::AjouterAuMontage(travail) = reponse else { unreachable!() };
            travail
        })
    }

    /// Ajoute, attend la préparation qui suit, et rend le montage.
    pub(super) fn entrer(&self, ajouts: Value, copier: bool, a_s: Option<f64>, remplace: Option<&Id>) -> MontageVu {
        let travail = self.demander(ajouts, copier, a_s, remplace).unwrap();
        let fin = self.scene.banc.fin(&travail.id);
        assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
        self.attendre_les_copies();
        self.scene.vu()
    }

    pub(super) fn attendre_les_copies(&self) {
        let Reponse::Travaux(travaux) = self.scene.banc.ok(json!({ "type": "travaux" })) else { unreachable!() };
        for travail in travaux.iter().filter(|t| t.genre == GenreTravail::PreparerMontage) {
            let fin = self.scene.banc.fin(&travail.id);
            assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
        }
    }
}

fn le_media<'m>(vu: &'m MontageVu, nom: &str) -> &'m MediaMontage {
    vu.montage.medias.iter().find(|m| m.nom == nom).unwrap_or_else(|| unreachable!("pas de {nom} : {:?}", vu.montage.medias))
}

#[test]
fn trois_videos_et_un_son_entrent_d_un_geste_et_se_preparent_seuls() {
    let atelier = Atelier::neuf(programmes());
    let avant = atelier.scene.montage();
    let ordinaire = atelier.poser_dedans("plan.mp4", "-f lavfi -i testsrc2=s=640x360:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    atelier.poser_dedans("debout.mp4", TOURNEE);
    let tournee = json!({ "type": "lieu", "lieu": atelier.scene.banc.autoriser("videos/film/debout.mp4") });
    let hlg = atelier.poser_dedans("hlg.mp4", "aplats arib-std-b67");
    let air = atelier.poser_dedans("air.m4a", "-f lavfi -i sine=d=2 -c:a aac");
    let vu = atelier.entrer(json!([ordinaire, tournee, hlg, air]), false, Some(100.0), None);
    assert_eq!((vu.a_preparer, vu.montage.medias.len()), (0, 5));
    // Les images vont à la coupe la plus proche, dans l'ordre donné, aux valeurs de départ.
    let posees: Vec<&Id> = vu.montage.plans.iter().skip(1).map(|p| &p.media).collect();
    assert_eq!(posees, ["plan.mp4", "debout.mp4", "hlg.mp4"].map(|nom| &le_media(&vu, nom).id));
    assert_eq!((vu.montage.plans[1].duree_s, &vu.montage.plans[1].volume), (1.0, &regie_formats::Volume::Constant(0.0)));
    let son = vu.montage.sons().next().unwrap();
    assert_eq!((vu.montage.pistes[0].sorte, son.debut_s, &son.volume, son.fondu_fin_s), (Rayon::Musique, 100.0, &regie_formats::Volume::Constant(-19.0), 1.5));
    assert!(!atelier.scene.banc.chemin("videos/film/médias").exists());
    let copies = atelier.copies();
    atelier.preparer();
    assert_eq!(atelier.copies(), copies);
    atelier.scene.banc.ok(json!({ "type": "annuler", "action": null }));
    let apres = atelier.scene.montage();
    assert_eq!((apres.medias, apres.plans, apres.pistes), (avant.medias, avant.plans, avant.pistes));
}

#[test]
fn deux_ajouts_a_la_fin_gardent_leur_ordre() {
    let atelier = Atelier::neuf(programmes());
    for nom in ["un.mp4", "deux.mp4"] {
        let film = atelier.poser_dedans(nom, "-f lavfi -i testsrc2=s=64x36:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
        atelier.entrer(json!([film]), false, Some(regie_formats::bornes::MONTAGE_MAX_S), None);
    }
    let vu = atelier.scene.vu();
    let plans: Vec<&Id> = vu.montage.plans.iter().skip(1).map(|p| &p.media).collect();
    assert_eq!(plans, ["un.mp4", "deux.mp4"].map(|nom| &le_media(&vu, nom).id));
}

#[test]
fn les_pistes_se_partagent_et_la_bibliotheque_garde_son_rayon() {
    let atelier = Atelier::neuf(programmes());
    atelier.scene.banc.poser("perso/pas.m4a", media("son.m4a"), 0);
    let lieu = atelier.scene.banc.autoriser("perso/pas.m4a");
    let Reponse::AjouterElements(ajoutes) = atelier.scene.banc.ok(json!({ "type": "ajouter_elements", "rayon": "bruitage", "lieux": [lieu] })) else { unreachable!() };
    let element = json!({ "type": "element", "element": ajoutes.ajoutes[0] });
    let vu = atelier.entrer(json!([element]), false, Some(0.0), None);
    let vu_apres = atelier.entrer(json!([element]), false, Some(0.5), None);
    // Le second chevauche le premier : une autre piste, mais le même média.
    assert_eq!((vu.montage.pistes.len(), vu_apres.montage.pistes.len(), vu_apres.montage.medias.len()), (1, 2, 2));
    assert_eq!(vu_apres.montage.sons().next().unwrap().volume, regie_formats::Volume::Constant(-12.0));
    let plus_loin = atelier.entrer(json!([element]), false, Some(1.5), None);
    assert_eq!((plus_loin.montage.pistes.len(), plus_loin.montage.pistes[0].parties.len()), (2, 2));
}

#[test]
fn d_ailleurs_le_fichier_est_refuse_sans_copier_et_copie_a_cote_de_la_video_avec() {
    let atelier = Atelier::neuf(programmes());
    let dehors = atelier.dehors("ail%leurs.mp4", media("film.mp4"));
    let original = atelier.scene.banc.chemin("perso/ail%leurs.mp4");
    let lecture = |p: &std::path::Path| (crate::reperes::empreinte(&fs::read(p).unwrap()), p.metadata().unwrap().modified().unwrap());
    let avant = (lecture(&original), atelier.scene.banc.photo("Regie"), atelier.scene.banc.photo("videos"));
    let refus = atelier.demander(json!([dehors]), false, None, None).unwrap_err();
    assert_eq!(refus.message, "Ce fichier n'est pas dans un dossier de Régie. Copie-le, ou ajoute son dossier.");
    assert_eq!((lecture(&original), atelier.scene.banc.photo("Regie"), atelier.scene.banc.photo("videos")), avant);
    // Une original en lecture seule se copie aussi.
    let mut droits = original.metadata().unwrap().permissions();
    droits.set_readonly(true);
    fs::set_permissions(&original, droits).unwrap();
    let photo = atelier.dehors("couverture.jpg", media("couverture.jpg"));
    let vu = atelier.entrer(json!([dehors, photo]), true, Some(0.0), None);
    let copie = atelier.scene.banc.chemin("videos/film/médias/ail_leurs.mp4");
    assert_eq!(lecture(&copie), lecture(&original));
    assert_eq!(lecture(&original), avant.0);
    assert!(atelier.scene.banc.chemin("videos/film/médias/.regie-medias").is_file());
    let OrigineMedia::Fichier { chemin, .. } = &le_media(&vu, "ail_leurs.mp4").origine else { unreachable!() };
    assert_eq!(chemin, "film/médias/ail_leurs.mp4");
    let de_la_photo = vu.montage.plans.iter().find(|p| p.media == le_media(&vu, "couverture.jpg").id).unwrap();
    assert_eq!((vu.montage.plans.len(), de_la_photo.duree_s, vu.a_preparer), (3, 3.0, 0));
    // À l'instant 0, ils vont devant le film.
    assert_eq!(vu.montage.plans[0].media, le_media(&vu, "ail_leurs.mp4").id);
}

#[test]
fn le_releve_saute_le_dossier_medias_de_regie_et_lui_seul() {
    let atelier = Atelier::neuf(programmes());
    for place in ["videos/a/médias/x.mp4", "videos/b/médias/y.mp4"] {
        atelier.scene.banc.poser(place, "x", 0);
    }
    atelier.scene.banc.poser("videos/a/médias/.regie-medias", "", 0);
    let videos = atelier.scene.banc.chemin("videos");
    let releve = crate::sources::relever(&videos, &videos, 10, 1000).unwrap();
    let vus: Vec<&str> = releve.fichiers.iter().map(|f| f.chemin.as_str()).filter(|c| c.ends_with("x.mp4") || c.ends_with("y.mp4")).collect();
    assert_eq!(vus, ["b/médias/y.mp4"]);
}

#[test]
fn retrouver_le_fichier_garde_l_identifiant_et_refuse_un_autre_genre_ou_plus_court() {
    let atelier = Atelier::neuf(programmes());
    let film = atelier.scene.montage().medias[0].id.clone();
    let long = atelier.poser_dedans("long.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=4 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let court = atelier.poser_dedans("court.mp4", "-f lavfi -i testsrc2=s=320x180:r=25:d=1 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let son = atelier.poser_dedans("air.m4a", "-f lavfi -i sine=d=4 -c:a aac");
    let avant = atelier.scene.montage();
    for (ajout, phrase) in [
        (court, "Ce fichier est plus court que ce que le montage en utilise. Choisis-en un plus long."),
        (son, "Choisis un fichier du même genre que celui qu'il remplace."),
    ] {
        let travail = atelier.demander(json!([ajout]), false, None, Some(&film)).unwrap();
        assert_eq!(atelier.scene.banc.fin(&travail.id), EtatTravail::Echec { message: phrase.into() });
        assert_eq!(atelier.scene.montage(), avant);
    }
    let vu = atelier.entrer(json!([long]), false, None, Some(&film));
    let media = le_media(&vu, "long.mp4");
    assert_eq!((&media.id, vu.montage.medias.len(), &vu.montage.plans), (&film, 1, &avant.plans));
    atelier.scene.banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(atelier.scene.montage().medias, avant.medias);
}

#[test]
fn une_demande_fautive_est_refusee_sans_rien_toucher() {
    let atelier = Atelier::neuf(programmes());
    let (banc, source) = (&atelier.scene.banc, atelier.source());
    banc.poser("videos/film/notes.txt", "x", 0);
    banc.poser("videos/film/dossier.mp4/x", "x", 0);
    banc.poser("perso/secret.mp4", media("film.mp4"), 0);
    #[cfg(unix)]
    std::os::unix::fs::symlink(banc.chemin("perso/secret.mp4"), banc.chemin("videos/film/raccourci.mp4")).unwrap();
    let dedans = |chemin: &str| json!({ "type": "fichier", "source": source, "chemin": chemin });
    let son = atelier.dehors("air.m4a", media("son.m4a"));
    let element = json!({ "type": "element", "element": "absent" });
    let film = atelier.scene.montage().medias[0].id.clone();
    let avant = (banc.photo("Regie"), banc.photo("videos"));
    let refuse = |ajouts: Value, a_s: Option<f64>, remplace: Option<&Id>, code: CodeErreur| {
        let refus = atelier.demander(ajouts.clone(), true, a_s, remplace).unwrap_err();
        assert_eq!(refus.code, code, "{ajouts} : {}", refus.message);
        assert_eq!((banc.photo("Regie"), banc.photo("videos")), avant, "{ajouts}");
    };
    refuse(json!([]), None, None, CodeErreur::DemandeInvalide);
    refuse(json!([dedans("film/film.mp4")]), Some(-1.0), None, CodeErreur::DemandeInvalide);
    refuse(json!([dedans("film/film.mp4"), dedans("film/film.mp4")]), None, Some(&film), CodeErreur::DemandeInvalide);
    refuse(json!([dedans("../perso/secret.mp4")]), None, None, CodeErreur::HorsLimites);
    #[cfg(unix)]
    refuse(json!([dedans("film/raccourci.mp4")]), None, None, CodeErreur::HorsLimites);
    refuse(json!([dedans("film/notes.txt")]), None, None, CodeErreur::DemandeInvalide);
    refuse(json!([dedans("film/dossier.mp4")]), None, None, CodeErreur::DemandeInvalide);
    refuse(json!([dedans("film/absent.mp4")]), None, None, CodeErreur::Introuvable);
    refuse(json!([{ "type": "fichier", "source": "inconnue", "chemin": "film/film.mp4" }]), None, None, CodeErreur::SourceAbsente);
    refuse(json!([{ "type": "lieu", "lieu": banc.chemin("perso/secret.mp4") }]), None, None, CodeErreur::HorsLimites);
    refuse(json!([son]), Some(0.0), None, CodeErreur::DemandeInvalide);
    refuse(json!([element]), None, None, CodeErreur::DemandeInvalide);
    refuse(json!([element]), Some(0.0), None, CodeErreur::Introuvable);
}

#[test]
fn un_dossier_medias_a_l_utilisateur_n_est_pas_pris() {
    let atelier = Atelier::neuf(programmes());
    atelier.scene.banc.poser("videos/film/médias/a_moi.txt", "x", 0);
    let dehors = atelier.dehors("plan.mp4", media("film.mp4"));
    let avant = atelier.scene.banc.photo("videos");
    let refus = atelier.demander(json!([dehors]), true, None, None).unwrap_err();
    assert_eq!(refus.message, "Il y a déjà un dossier « médias » à toi à côté de cette vidéo. Renomme-le, puis recommence.");
    assert_eq!(atelier.scene.banc.photo("videos"), avant);
}

#[test]
fn un_fichier_de_plus_de_quatre_heures_est_refuse() {
    let atelier = Atelier::neuf(programmes());
    let long = atelier.poser_dedans("long.mp4", "-f lavfi -i color=s=16x16:r=0.01 -t 14500 -c:v libx264 -preset ultrafast -pix_fmt yuv420p");
    let avant = atelier.scene.montage();
    let travail = atelier.demander(json!([long]), false, None, None).unwrap();
    assert_eq!(atelier.scene.banc.fin(&travail.id), EtatTravail::Echec { message: "Ce fichier dure plus de quatre heures. Coupe-le d'abord.".into() });
    assert_eq!(atelier.scene.montage(), avant);
}
