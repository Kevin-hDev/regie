//! Les sous-titres écrits d'après la voix : le vrai FFmpeg sur de vrais sons, et le faux whisper des paroles.
use super::preparer::Atelier;
use super::*;
use crate::essais::fabrique::attendre;
use crate::essais::historique::{actions, basculer};
use crate::essais::paroles::{attendu, contenu_du_modele, resultat, Segment, NOM, WHISPER};
use crate::essais::plateau::{programmes, script};
use regie_formats::bornes::SOUS_TITRES_MAX;
use regie_formats::{CodeErreur, EtatTravail, Evenement, GenreTravail, MotDit, Phrase, PhrasesMedia, Travail};

pub(super) const FINI: EtatTravail = EtatTravail::Fini { adresse: None };

pub(super) struct Dictee {
    pub atelier: Atelier,
    faux: tempfile::TempDir,
}

pub(super) fn phrase(id: &str, debut_s: f64, fin_s: f64, texte: &str, corrigee: bool) -> Phrase {
    Phrase { id: Id::try_from(id.to_owned()).unwrap(), debut_s, fin_s, mots: vec![MotDit { debut_s, fin_s, texte: texte.into() }], corrigee }
}

fn un(id: &str, media: &str, debut_s: f64, suite: Value) -> Value {
    json!({ "quoi": "poser_plan", "plan": avec(avec(plan(id, debut_s, 2.0), json!({ "media": media })), suite), "rang": null })
}

fn dit(piste: &str, id: &str, depart_s: f64, duree_s: f64, debut_s: f64) -> Value {
    json!({ "quoi": "poser_son", "piste": piste, "son": avec(partie(id, "voix"), json!({ "depart_s": depart_s, "duree_s": duree_s, "debut_s": debut_s })) })
}

impl Dictee {
    /// « prise », dix secondes avec du son : on en voit de 1 à 3 s, puis de 6 à 8,5 s, accéléré. « voix », vingt secondes : on en entend
    /// de 2 à 3 s, puis de 12 à 14 s. Le reste ne s'entend pas, ou ne parle pas.
    pub(super) fn neuve() -> Self {
        Self::avec(|_| ())
    }

    /// Le film de l'atelier, et de quoi écouter.
    pub(super) fn prete(retirer: impl FnOnce(&mut Programmes)) -> Self {
        let faux = tempfile::tempdir().unwrap();
        let mut avec_whisper = Programmes { whisper: Some(script(&faux.path().join("whisper-cli"), &WHISPER.replace("{faux}", faux.path().to_str().unwrap()))), ..programmes() };
        retirer(&mut avec_whisper);
        let Atelier { scene: Scene { banc: Banc { dossier: ici, regie }, id }, dossier } = Atelier::neuf(avec_whisper);
        let atelier = Atelier { scene: Scene { banc: Banc { dossier: ici, regie: regie.avec_modele(attendu()) }, id }, dossier };
        fs::create_dir_all(atelier.scene.banc.chemin("ordi/modeles")).unwrap();
        fs::write(atelier.scene.banc.chemin(&format!("ordi/modeles/{NOM}")), contenu_du_modele()).unwrap();
        Self { atelier, faux }
    }

    fn avec(retirer: impl FnOnce(&mut Programmes)) -> Self {
        let dictee = Self::prete(retirer);
        let atelier = &dictee.atelier;
        atelier.ajouter("prise", "prise.mp4", Genre::Video, "-f lavfi -i color=gray:s=64x64:r=25:d=10 -f lavfi -i sine=d=10 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac");
        atelier.ajouter("voix", "voix.wav", Genre::Son, "-f lavfi -i sine=d=20");
        let depart = atelier.scene.montage().plans[0].clone();
        atelier.scene.changer("ajouter", json!([
            { "quoi": "poser_plan", "plan": avec(serde_json::to_value(&depart).unwrap(), json!({ "muet": true })), "rang": null },
            un("a", "prise", 1.0, json!({})), un("b", "prise", 6.0, json!({ "vitesse": 1.25 })),
            poser_piste("voix", "voix"), dit("voix", "un", 2.0, 1.0, 0.0), dit("voix", "deux", 12.0, 2.0, 1.0),
            poser_piste("musique", "musique"), dit("musique", "trois", 5.0, 1.0, 0.0),
            { "quoi": "poser_piste", "id": "coupee", "sorte": "voix", "coupee": true }, dit("coupee", "quatre", 17.0, 1.0, 0.0),
        ])).unwrap();
        dictee
    }

    pub(super) fn scene(&self) -> &Scene {
        &self.atelier.scene
    }

    pub(super) fn faux(&self, nom: &str) -> PathBuf {
        self.faux.path().join(nom)
    }

    /// Ce que whisper entend à cette écoute-là, à partir de 1 ; en millisecondes depuis le début de ce qu'il écoute.
    pub(super) fn entendra(&self, rang: usize, phrases: &[(i64, i64, &str)]) {
        let jetons: Vec<[(&[u8], i64, i64); 1]> = phrases.iter().map(|(de, a, texte)| [(texte.as_bytes(), *de, *a)]).collect();
        let segments: Vec<Segment<'_>> = phrases.iter().zip(&jetons).map(|((de, a, _), jetons)| (*de, *a, &jetons[..])).collect();
        fs::write(self.faux(&format!("{rang}.json")), resultat("fr", &segments)).unwrap();
    }

    /// Une phrase au moins par passage.
    pub(super) fn parlante() -> Self {
        let dictee = Self::neuve();
        dictee.entendra(1, &[(500, 1500, " Les semis"), (5500, 7000, " au jardin")]);
        dictee.entendra(2, &[(100, 900, " Arrose")]);
        dictee.entendra(3, &[(0, 1500, " Récolte")]);
        dictee
    }

    pub(super) fn ecrire(&self, garder_corrigees: bool) -> Result<Travail, Erreur> {
        match self.scene().banc.agir(json!({ "type": "ecrire_sous_titres", "video": self.scene().id, "garder_corrigees": garder_corrigees }))? {
            Reponse::EcrireSousTitres(travail) => Ok(travail),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn fin(&self, travail: &Travail) -> EtatTravail {
        self.scene().banc.fin(&travail.id)
    }

    /// Le faux whisper recommence à la première écoute.
    fn reecrire(&self, garder_corrigees: bool) {
        drop(fs::remove_file(self.faux("ecoutes")));
        assert_eq!(self.fin(&self.ecrire(garder_corrigees).unwrap()), FINI);
    }

    pub(super) fn phrases(&self, media: &str) -> Vec<(f64, f64, String)> {
        self.scene().montage().sous_titres.medias.into_iter().filter(|m| m.media.as_str() == media).flat_map(|m| m.phrases).map(|p| (p.debut_s, p.fin_s, p.texte())).collect()
    }

    fn deja(&self, media: &str, phrases: Vec<Phrase>) {
        let media = Id::try_from(media.to_owned()).unwrap();
        self.scene().poser_sans_page(|montage| montage.sous_titres.medias.push(PhrasesMedia { media, phrases })).unwrap();
    }

    /// Le faux whisper est lancé, et retenu.
    pub(super) fn en_route(&self) -> Travail {
        fs::write(self.faux("bloque"), "").unwrap();
        let travail = self.ecrire(true).unwrap();
        attendre("whisper", || fs::read_to_string(self.faux("numero")).ok().filter(|n| n.ends_with('\n')));
        travail
    }

    pub(super) fn laisser_finir(&self) {
        fs::remove_file(self.faux("bloque")).unwrap();
    }

    pub(super) fn rangement(&self) -> Vec<String> {
        fs::read_dir(self.scene().banc.chemin("ordi/modeles")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }
}

fn voulues(phrases: &[(f64, f64, &str)]) -> Vec<(f64, f64, String)> {
    phrases.iter().map(|(de, a, texte)| (*de, *a, (*texte).to_owned())).collect()
}

#[test]
fn chaque_passage_entendu_donne_ses_sous_titres_dans_le_temps_de_son_fichier() {
    let dictee = Dictee::parlante();
    let (banc, avant) = (&dictee.scene().banc, dictee.scene().montage());
    let annonces = banc.ecouter();
    let travail = dictee.ecrire(false).unwrap();
    assert_eq!((travail.genre, &travail.video), (GenreTravail::SousTitres, &Some(dictee.scene().id.clone())));
    assert_eq!(dictee.fin(&travail), FINI);
    assert_eq!(dictee.phrases("prise"), voulues(&[(1.5, 2.5, "Les semis"), (6.5, 8.0, "au jardin")]));
    assert_eq!(dictee.phrases("voix"), voulues(&[(2.1, 2.9, "Arrose"), (12.0, 13.5, "Récolte")]));
    // Les deux plans d'un coup, malgré le bout sauté ; puis les deux sons, trop loin l'un de l'autre. Ni la musique, ni ce qui est coupé.
    let ecoutees: Vec<f64> = (1..=3).map(|rang| fs::metadata(dictee.faux(&format!("{rang}.wav"))).unwrap().len() as f64 / 32_000.0).collect();
    assert!([7.5, 1.0, 2.0].iter().zip(&ecoutees).all(|(voulu, eu)| (voulu - eu).abs() < 0.05), "{ecoutees:?}");
    assert!(!dictee.faux("4.wav").exists());
    assert_eq!(dictee.rangement(), [NOM]);
    // Un seul geste, annoncé, qui s'annule d'un coup.
    assert!(annonces.try_iter().any(|e| matches!(e, Evenement::Videos { videos: Some(v) } if v == [dictee.scene().id.clone()])));
    assert_eq!((dictee.scene().montage().revision, actions(banc, Some(&dictee.scene().id))[0].quoi.as_str()), (avant.revision + 1, "Sous-titres changés"));
    basculer(banc, "annuler");
    assert_eq!(nu(dictee.scene().montage()), nu(avant));
}

#[test]
fn une_phrase_corrigee_reste_si_on_le_demande_et_ce_qui_n_est_pas_reecoute_toujours() {
    for garder in [true, false] {
        let dictee = Dictee::parlante();
        let hors_du_passage = phrase("c", 9.0, 9.5, "ailleurs", false);
        dictee.deja("prise", vec![phrase("a", 2.4, 2.8, "Mes semis", true), phrase("b", 6.6, 7.0, "au jardon", false), hors_du_passage]);
        dictee.reecrire(garder);
        let debut = if garder { (2.4, 2.8, "Mes semis") } else { (1.5, 2.5, "Les semis") };
        assert_eq!(dictee.phrases("prise"), voulues(&[debut, (6.5, 8.0, "au jardin"), (9.0, 9.5, "ailleurs")]), "{garder}");
        // Refait, tout est pareil : seules les phrases neuves ont changé de nom.
        dictee.reecrire(garder);
        assert_eq!(dictee.phrases("prise").len(), 3);
    }
}

#[test]
fn sans_aucune_parole_il_finit_et_rien_ne_reste_de_ce_qu_il_a_reecoute() {
    let dictee = Dictee::neuve();
    (1..=3).for_each(|rang| dictee.entendra(rang, &[]));
    let avant = dictee.scene().octets();
    dictee.reecrire(false);
    // Rien n'a changé : ni révision, ni ligne dans l'historique.
    assert_eq!(dictee.scene().octets(), avant);
    dictee.deja("prise", vec![phrase("a", 2.0, 3.0, "Merci", false)]);
    dictee.reecrire(false);
    assert!(dictee.scene().montage().sous_titres.medias.is_empty());
}

/// Des instants négatifs, ou d'une minute et demie après la fin : ils reviennent dans la seconde écoutée.
#[test]
fn ce_que_whisper_date_hors_du_passage_y_revient() {
    let dictee = Dictee::neuve();
    [1, 3].iter().for_each(|rang| dictee.entendra(*rang, &[]));
    dictee.entendra(2, &[(-500, 99_000, " Arrose")]);
    dictee.reecrire(false);
    assert_eq!(dictee.phrases("voix"), voulues(&[(2.0, 3.0, "Arrose")]));
}

#[test]
fn ce_qui_manque_se_dit_avant_de_lancer() {
    let refus = |dictee: &Dictee, code: CodeErreur, phrase: &str| {
        dictee.scene().refuse(json!({ "type": "ecrire_sous_titres", "video": dictee.scene().id, "garder_corrigees": true }), code, phrase);
        assert!(dictee.scene().banc.travaux().iter().all(|t| t.genre != GenreTravail::SousTitres));
    };
    let sans_whisper = Dictee::avec(|p| p.whisper = None);
    assert!(sans_whisper.ecrire(true).is_err());
    let dictee = Dictee::neuve();
    let voix = dictee.scene().banc.chemin("videos/film/voix.wav");
    fs::remove_file(&voix).unwrap();
    refus(&dictee, CodeErreur::Introuvable, "Il manque « voix.wav ». Retrouve-le dans le montage, puis recommence.");
    let taire = json!([{ "quoi": "plans_muets", "muets": true }, { "quoi": "poser_piste", "id": "voix", "sorte": "voix", "coupee": true }]);
    dictee.scene().changer("silence", taire).unwrap();
    refus(&dictee, CodeErreur::DemandeInvalide, "Il n'y a rien à écouter dans ce montage : aucun plan n'a de son, et aucune voix n'y est posée.");
    fs::remove_file(dictee.scene().banc.chemin(&format!("ordi/modeles/{NOM}"))).unwrap();
    assert!(dictee.ecrire(true).unwrap_err().message.contains("modèle"));
}

/// Trois de trop, et rien n'est posé : ni une partie, ni un montage qu'on ne pourrait plus garder.
#[test]
fn trop_de_sous_titres_se_dit_et_le_montage_reste_comme_il_est() {
    let dictee = Dictee::parlante();
    let film = dictee.scene().montage().medias[0].id.clone();
    dictee.deja(film.as_str(), (0..SOUS_TITRES_MAX - 1).map(|rang| phrase(&format!("p{rang}"), 0.0, 1.0, "a", false)).collect());
    let avant = dictee.scene().octets();
    let fin = dictee.fin(&dictee.ecrire(true).unwrap());
    assert_eq!(fin, EtatTravail::Echec { message: format!("Un montage porte au plus {SOUS_TITRES_MAX} sous-titres.") });
    assert_eq!(dictee.scene().octets(), avant);
}
