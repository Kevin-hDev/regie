//! Ce que Régie a le droit d'écrire à côté d'une vidéo, et ce qu'elle en sait ensuite.
use super::*;
use crate::cache::Cache;
use crate::ecriture::coupure;
use crate::fabriques::fraicheur::{etat_pose, reglages, Lecture};
use crate::fabriques::{EnCours, Fabrication, Neuve, COUVERTURE, FINALE, FINALE_SON};
use crate::reperes::empreinte;
use regie_formats::bornes::FABRIQUE_VERSIONS;
use regie_formats::{CodeErreur, EtatPose, Fabrique, Partie, Piste, PointVolume, Repere, Volume};
use std::sync::atomic::AtomicBool;

static JAMAIS: AtomicBool = AtomicBool::new(false);

/// Une source avec `films/été.mp4`, et la fiche telle que le disque la garderait.
struct Atelier {
    dossier: TempDir,
    fiche: Option<Fabrique>,
}

impl Atelier {
    fn nouveau() -> Self {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir(dossier.path().join("films")).unwrap();
        fs::write(dossier.path().join("films/été.mp4"), "départ").unwrap();
        Self { dossier, fiche: None }
    }

    fn racine(&self) -> PathBuf {
        dunce::canonicalize(self.dossier.path()).unwrap()
    }

    fn cache(&self) -> Cache {
        Cache::new(self.dossier.path().join("cache"), 1 << 20, crate::cache::HEURE)
    }

    /// `avant_de_poser` : ce qu'un autre programme fait entre la fiche écrite et le fichier posé.
    fn fabriquer(&mut self, contenu: &str, mut avant_de_poser: impl FnMut(&Path, &Fabrique)) -> Result<Fabrique, Erreur> {
        let (racine, ancienne) = (self.racine(), self.fiche.clone());
        let fabrication = Fabrication { racine: &racine, depart: "films/été.mp4", terminaison: FINALE, ancienne: ancienne.as_ref() };
        let en_cours = fabrication.commencer()?;
        fs::write(en_cours.chemin(), contenu).unwrap();
        let neuve = Neuve { empreinte: empreinte(contenu.as_bytes()), depart: Some("films/été.mp4".into()), reglages: contenu.into(), element: None };
        fabrication.installer(en_cours, neuve, &self.cache(), &JAMAIS, |fabrique| {
            avant_de_poser(&racine, &fabrique);
            self.fiche = Some(fabrique);
            Ok(())
        })
    }

    fn simple(&mut self, contenu: &str) -> Fabrique {
        self.fabriquer(contenu, |_, _| {}).unwrap()
    }

    fn lire(&self, nom: &str) -> String {
        fs::read_to_string(self.dossier.path().join("films").join(nom)).unwrap()
    }

    /// Ce qu'il y a à côté de la vidéo, sans elle.
    fn voisins(&self) -> Vec<String> {
        let mut noms: Vec<String> = fs::read_dir(self.dossier.path().join("films")).unwrap().map(|e| crate::reconnaitre::compose(&e.unwrap().file_name().into_string().unwrap()).into_owned()).filter(|n| n != "été.mp4").collect();
        noms.sort();
        noms
    }

    fn etat(&self, reglages: &str) -> EtatPose {
        etat_pose(self.fiche.as_ref().unwrap(), Some(&self.racine()), Some(reglages), &self.cache(), Lecture::Entiere)
    }
}

#[test]
fn la_version_de_regie_se_remplace_tant_qu_elle_est_intacte() {
    let mut atelier = Atelier::nouveau();
    assert_eq!(atelier.simple("un").chemin, "films/été-finale.mp4");
    let deux = atelier.simple("deux");
    assert_eq!((deux.chemin.as_str(), deux.empreintes.len()), ("films/été-finale.mp4", 2));
    assert_eq!(atelier.lire("été-finale.mp4"), "deux");
    // Une sauvegarde d'avant, remise par l'utilisateur : c'est encore une version de Régie.
    fs::write(atelier.dossier.path().join("films/été-finale.mp4"), "un").unwrap();
    atelier.simple("trois");
    assert_eq!((atelier.lire("été-finale.mp4"), atelier.voisins().len()), ("trois".into(), 1));
    // Effacée : son nom est libre, elle y revient.
    fs::remove_file(atelier.dossier.path().join("films/été-finale.mp4")).unwrap();
    assert_eq!(atelier.simple("quatre").chemin, "films/été-finale.mp4");
}

#[test]
fn un_fichier_de_l_utilisateur_n_est_jamais_remplace() {
    let mut atelier = Atelier::nouveau();
    let films = atelier.dossier.path().join("films");
    fs::write(films.join("été-finale.mp4"), "à moi").unwrap();
    assert_eq!(atelier.simple("un").chemin, "films/été-finale-2.mp4");
    // Retouchée dans un autre logiciel : elle est à l'utilisateur, la suivante prend un autre nom.
    fs::write(films.join("été-finale-2.mp4"), "retouché").unwrap();
    assert_eq!(atelier.simple("deux").chemin, "films/été-finale-3.mp4");
    // Un dossier, un lien, même mort : la place est prise.
    fs::create_dir(films.join("été-finale-4.mp4")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("nulle part", films.join("été-finale-5.mp4")).unwrap();
    // Sous Windows, poser un lien demande des droits que tout le monde n'a pas.
    #[cfg(windows)]
    fs::create_dir(films.join("été-finale-5.mp4")).unwrap();
    fs::write(films.join("été-finale-3.mp4"), "retouché aussi").unwrap();
    assert_eq!(atelier.simple("trois").chemin, "films/été-finale-6.mp4");
    let contenus = ["été-finale.mp4", "été-finale-2.mp4", "été-finale-3.mp4", "été-finale-6.mp4"].map(|n| atelier.lire(n));
    assert_eq!(contenus, ["à moi", "retouché", "retouché aussi", "trois"]);
}

#[test]
fn un_fichier_apparu_ou_change_pendant_le_travail_n_est_pas_remplace_non_plus() {
    let mut atelier = Atelier::nouveau();
    // Le nom était libre quand la fiche a été écrite ; un autre programme le prend juste avant.
    let un = atelier.fabriquer("un", |racine, f| if f.chemin == "films/été-finale.mp4" { fs::write(racine.join(&f.chemin), "à moi").unwrap() }).unwrap();
    assert_eq!((un.chemin.as_str(), atelier.lire("été-finale.mp4")), ("films/été-finale-2.mp4", "à moi".into()));
    // Reconnue comme une version de Régie, puis enregistrée par un autre logiciel juste avant le remplacement.
    let deux = atelier.fabriquer("deux", |racine, f| if f.chemin == "films/été-finale-2.mp4" { fs::write(racine.join(&f.chemin), "à moi aussi").unwrap() }).unwrap();
    assert_eq!((deux.chemin.as_str(), atelier.lire("été-finale-2.mp4")), ("films/été-finale-3.mp4", "à moi aussi".into()));
    assert_eq!(atelier.fiche.as_ref().map(|f| f.chemin.as_str()), Some("films/été-finale-3.mp4"));
    assert_eq!(atelier.voisins().len(), 3);
}

#[test]
fn une_coupure_ne_laisse_ni_fichier_inconnu_ni_fiche_qui_decrit_autre_chose() {
    let mut atelier = Atelier::nouveau();
    let couper = |atelier: &mut Atelier, contenu: &str| {
        coupure::apres(Some(0));
        let rendu = atelier.fabriquer(contenu, |_, _| {});
        coupure::apres(None);
        assert_eq!(rendu.unwrap_err().code, CodeErreur::Disque);
    };
    // Coupée avant la toute première : la fiche l'annonce, le fichier manque, et l'écran le dit.
    couper(&mut atelier, "un");
    assert_eq!((atelier.etat("un"), atelier.voisins()), (EtatPose::Perdue, vec![]));
    atelier.simple("un");
    assert_eq!(atelier.etat("un"), EtatPose::AJour);
    // Coupée au remplacement : le disque porte encore l'ancienne, que la fiche connaît toujours.
    couper(&mut atelier, "deux");
    assert_eq!((atelier.lire("été-finale.mp4"), atelier.etat("deux"), atelier.voisins().len()), ("un".into(), EtatPose::Depassee, 1));
    assert_eq!(atelier.simple("deux").chemin, "films/été-finale.mp4");
    assert_eq!(atelier.etat("deux"), EtatPose::AJour);
    // La fiche ne s'écrit pas : rien n'est posé.
    let racine = atelier.racine();
    let fabrication = Fabrication { racine: &racine, depart: "films/été.mp4", terminaison: COUVERTURE, ancienne: None };
    let en_cours = fabrication.commencer().unwrap();
    fs::write(en_cours.chemin(), "image").unwrap();
    let neuve = Neuve { empreinte: empreinte(b"image"), depart: None, reglages: String::new(), element: None };
    assert!(fabrication.installer(en_cours, neuve, &atelier.cache(), &JAMAIS, |_| Err(crate::erreurs::change_ailleurs())).is_err());
    assert_eq!(atelier.voisins(), ["été-finale.mp4"]);
}

#[test]
fn l_etat_se_lit_sur_le_disque_sans_relire_le_fichier_a_chaque_fois() {
    let mut atelier = Atelier::nouveau();
    atelier.simple("un");
    assert_eq!((atelier.etat("un"), atelier.etat("autre volume")), (EtatPose::AJour, EtatPose::Depassee));
    let place = atelier.dossier.path().join("films/été-finale.mp4");
    // Rendu illisible sans changer ni sa taille ni sa date : l'état tient encore, donc il ne l'a pas relu.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&place, fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(atelier.etat("un"), EtatPose::AJour);
        fs::set_permissions(&place, fs::Permissions::from_mode(0o644)).unwrap();
    }
    fs::write(&place, "retouché").unwrap();
    assert_eq!(atelier.etat("un"), EtatPose::Perdue);
    fs::remove_file(&place).unwrap();
    assert_eq!(atelier.etat("un"), EtatPose::Perdue);
    // Disque débranché : rien ne dit que le fichier est perdu.
    let etat = |reglages: &str| etat_pose(atelier.fiche.as_ref().unwrap(), None, Some(reglages), &atelier.cache(), Lecture::Entiere);
    assert_eq!((etat("un"), etat("deux")), (EtatPose::AJour, EtatPose::Depassee));
}

#[test]
fn les_versions_retenues_les_noms_longs_et_les_noms_pris_sont_bornes() {
    let mut atelier = Atelier::nouveau();
    atelier.simple("un");
    if let Some(fiche) = atelier.fiche.as_mut() {
        fiche.empreintes.splice(0..0, (0..FABRIQUE_VERSIONS).map(|i| format!("{i}")));
        fiche.sous_titres.push("srt".into());
    }
    let deux = atelier.simple("deux");
    assert_eq!((deux.empreintes.len(), deux.empreintes.last()), (FABRIQUE_VERSIONS, Some(&empreinte(b"deux"))));
    // Une musique posée refait la vidéo sans son `.srt` : il reste à Régie.
    assert_eq!(deux.sous_titres, ["srt"]);
    // Refaite à l'identique : une seule fois dans la liste, à la fin.
    assert_eq!(atelier.simple("un").empreintes.iter().filter(|e| **e == empreinte(b"un")).count(), 1);

    let racine = atelier.racine();
    let long = format!("films/{}.mp4", "é".repeat(125));
    fs::write(racine.join(&long), "départ").unwrap();
    let longue = Fabrication { racine: &racine, depart: &long, terminaison: FINALE, ancienne: None };
    let neuve = || Neuve { empreinte: empreinte(b"x"), depart: None, reglages: String::new(), element: None };
    let tenter = |fabrication: &Fabrication<'_>| {
        let en_cours: EnCours = fabrication.commencer()?;
        fs::write(en_cours.chemin(), "x").unwrap();
        fabrication.installer(en_cours, neuve(), &atelier.cache(), &JAMAIS, |_| Ok(()))
    };
    assert!(tenter(&longue).unwrap().chemin.ends_with("é-finale.mp4"));

    fs::create_dir(racine.join("plein")).unwrap();
    for nom in std::iter::once("a-finale.mp4".to_owned()).chain((2..=100).map(|i| format!("a-finale-{i}.mp4"))) {
        fs::write(racine.join("plein").join(nom), "à moi").unwrap();
    }
    let plein = Fabrication { racine: &racine, depart: "plein/a.mp4", terminaison: FINALE, ancienne: None };
    assert_eq!(tenter(&plein).unwrap_err().code, CodeErreur::DemandeInvalide);
    assert_eq!(fs::read_dir(racine.join("plein")).unwrap().count(), 100);
    // Un chemin venu d'une fiche ne sort pas de la source.
    assert_eq!(tenter(&Fabrication { racine: &racine, depart: "../a.mp4", terminaison: FINALE, ancienne: None }).unwrap_err().code, CodeErreur::HorsLimites);
}

#[test]
fn les_reglages_disent_ce_qui_change_le_son_et_rien_d_autre() {
    let id = |nom: &str| Id::try_from(nom.to_owned()).unwrap();
    let partie = Partie { id: id("p"), morceau: id("m"), debut_s: 0.1, depart_s: 0.0, duree_s: None, vitesse: 0.9, garder_hauteur: true, volume: Volume::Constant(-19.0), fondu_debut_s: 0.0, fondu_fin_s: 2.0, baisse_db: None };
    let piste = |id_piste: &str, coupee: bool, partie: Partie| Piste { id: id(id_piste), coupee, parties: vec![partie] };
    let repere = Repere { octets: 12, bouts: "ab".into() };
    let empreinte_de = |pistes: &[Piste]| reglages(&repere, pistes);
    let base = empreinte_de(&[piste("a", false, partie.clone())]);
    // Le même texte, tout le temps et partout : un autre ordinateur doit trouver la même chose.
    assert_eq!(base, "ad1ddd425f2a4ed6212ba45fb1b56c8d93d95e80f71b899455c4fba8f0d6c713");
    let coupee = |db: f64| piste("b", true, Partie { volume: Volume::Constant(db), ..partie.clone() });
    assert_eq!(base, empreinte_de(&[piste("a", false, partie.clone()), coupee(-3.0)]));
    assert_eq!(base, empreinte_de(&[coupee(-9.0), piste("autre", false, Partie { id: id("q"), ..partie.clone() })]));
    let changees = [
        Partie { morceau: id("n"), ..partie.clone() },
        Partie { debut_s: 0.2, ..partie.clone() },
        Partie { depart_s: 0.2, ..partie.clone() },
        Partie { duree_s: Some(3.0), ..partie.clone() },
        Partie { vitesse: 1.0, ..partie.clone() },
        Partie { garder_hauteur: false, ..partie.clone() },
        Partie { volume: Volume::Points(vec![PointVolume { t: 0.0, db: -19.0 }, PointVolume { t: 1.0, db: -19.0 }]), ..partie.clone() },
        Partie { fondu_debut_s: 1.0, ..partie.clone() },
        Partie { fondu_fin_s: 1.0, ..partie.clone() },
    ];
    for changee in changees {
        assert_ne!(base, empreinte_de(&[piste("a", false, changee)]));
    }
    assert_ne!(base, empreinte_de(&[piste("a", false, partie.clone()), piste("b", false, partie.clone())]));
    assert_ne!(base, reglages(&Repere { octets: 13, ..repere.clone() }, &[piste("a", false, partie)]));
}

#[test]
fn chaque_fichier_porte_le_nom_de_ce_qu_il_est() {
    let atelier = Atelier::nouveau();
    let racine = atelier.racine();
    for (depart, terminaison, attendu) in [("films/été.mp4", COUVERTURE, "films/été-couverture.jpg"), ("films/épisode.wav", FINALE_SON, "films/épisode-finale.m4a")] {
        let fabrication = Fabrication { racine: &racine, depart, terminaison, ancienne: None };
        let en_cours = fabrication.commencer().unwrap();
        fs::write(en_cours.chemin(), attendu).unwrap();
        let neuve = Neuve { empreinte: empreinte(attendu.as_bytes()), depart: None, reglages: String::new(), element: None };
        assert_eq!(fabrication.installer(en_cours, neuve, &atelier.cache(), &JAMAIS, |_| Ok(())).unwrap().chemin, attendu);
    }
}
