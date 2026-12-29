#![allow(clippy::unwrap_used)]
use regie_formats::*;
use serde_json::{from_value, json};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::{Config, TS};

fn noms(declaration: &str) -> BTreeSet<String> {
    declaration.split("\"type\": \"").skip(1).filter_map(|suite| suite.split('"').next()).map(String::from).collect()
}

#[test]
fn chaque_action_a_sa_reponse() {
    let config = Config::new();
    let (actions, reponses) = (noms(&Action::decl(&config)), noms(&Reponse::decl(&config)));
    assert!(actions.len() > 25, "la lecture des noms a changé : {actions:?}");
    assert_eq!(actions, reponses);
}

/// ts-rs ne traduit que des types : les limites dont les écrans se servent s'écrivent ici.
#[test]
fn les_ecrans_recoivent_les_memes_limites() {
    let entieres = [
        ("CHANGEMENTS_MAX", bornes::CHANGEMENTS_MAX),
        ("CHIFFRE_MAX", bornes::CHIFFRE_MAX as usize),
        ("COMPTES_MAX", bornes::COMPTES_MAX),
        ("COTE_MAX", bornes::COTE_MAX as usize),
        ("COTE_MIN", bornes::COTE_MIN as usize),
        ("DEBIT_SON", bornes::DEBIT_SON as usize),
        ("DEBIT_WAV", bornes::DEBIT_WAV as usize),
        ("ENVOI_FICHIERS", bornes::ENVOI_FICHIERS),
        ("ENVOI_OCTETS", bornes::ENVOI_OCTETS),
        ("ENVOI_S", bornes::ENVOI_S as usize),
        ("ETAPES_MIN", bornes::ETAPES_MIN),
        ("ETAPES_MAX", bornes::ETAPES_MAX),
        ("ETIQUETTES_MAX", bornes::ETIQUETTES_MAX),
        ("ETIQUETTE_CARACTERES", bornes::ETIQUETTE_CARACTERES),
        ("IA_ACTIONS_LOT", bornes::IA_ACTIONS_LOT),
        ("IDEE_NOTES_CARACTERES", bornes::IDEE_NOTES_CARACTERES),
        ("IMAGES_BANDE_PX", bornes::IMAGES_BANDE_PX as usize),
        ("IMAGES_DESSUS_MAX", bornes::IMAGES_DESSUS_MAX),
        ("JETER_MAX", bornes::JETER_MAX),
        ("LECONS_MAX", bornes::LECONS_MAX),
        ("LEGENDE_CARACTERES", bornes::LEGENDE_CARACTERES),
        ("LIEN_CARACTERES", bornes::LIEN_CARACTERES),
        ("LISTES_MAX", bornes::LISTES_MAX),
        ("NOM_CARACTERES", bornes::NOM_CARACTERES),
        ("ONDE_BARRES", bornes::ONDE_BARRES),
        ("OUBLIE_JOURS", bornes::OUBLIE_JOURS as usize),
        ("OUBLIE_OCTETS_MIN", bornes::OUBLIE_OCTETS_MIN as usize),
        ("OUTILS_FICHIERS", bornes::OUTILS_FICHIERS),
        ("MEDIAS_MAX", bornes::MEDIAS_MAX),
        ("MOTS_AFFICHES_MAX", bornes::MOTS_AFFICHES_MAX as usize),
        ("METRICOOL_RELU_S", bornes::METRICOOL_RELU_S as usize),
        ("VERSION_RELUE_S", bornes::VERSION_RELUE_S as usize),
        ("PANNE_CARACTERES", bornes::PANNE_CARACTERES),
        ("PARTIES_MAX", bornes::PARTIES_MAX),
        ("PHRASE_CARACTERES", bornes::PHRASE_CARACTERES),
        ("PISTES_MAX", bornes::PISTES_MAX),
        ("PLANCHE_IMAGES", bornes::PLANCHE_IMAGES),
        ("PLANS_MAX", bornes::PLANS_MAX),
        ("POINTS_VOLUME_MAX", bornes::POINTS_VOLUME_MAX),
        ("POINTS_VOLUME_MIN", bornes::POINTS_VOLUME_MIN),
        ("POLICES_MAX", bornes::POLICES_MAX),
        ("POLICE_OCTETS", bornes::POLICE_OCTETS as usize),
        ("PREUVES_MAX", bornes::PREUVES_MAX),
        ("PRISE_OCTETS", bornes::PRISE_OCTETS as usize),
        ("PRISE_S", bornes::PRISE_S as usize),
        ("RECHERCHE_CARACTERES", bornes::RECHERCHE_CARACTERES),
        ("RELEVES_MAX", bornes::RELEVES_MAX),
        ("RETOUR_CARACTERES", bornes::RETOUR_CARACTERES),
        ("SONS_MONTAGE_MAX", bornes::SONS_MONTAGE_MAX),
        ("SONS_PAGE", bornes::SONS_PAGE),
        ("SONS_TROUVES_MAX", bornes::SONS_TROUVES_MAX),
        ("SOUS_TITRES_MAX", bornes::SOUS_TITRES_MAX),
        ("SOUS_TITRE_CARACTERES", bornes::SOUS_TITRE_CARACTERES),
        ("TAILLE_MAX_OCTETS", bornes::TAILLE_MAX_OCTETS as usize),
        ("TAILLE_MIN_OCTETS", bornes::TAILLE_MIN_OCTETS as usize),
        ("TEXTES_MAX", bornes::TEXTES_MAX),
        ("TEXTE_MONTAGE_CARACTERES", bornes::TEXTE_MONTAGE_CARACTERES),
        ("TROUVAILLES_MAX", bornes::TROUVAILLES_MAX),
        ("VERTICAL_HAUTEUR", bornes::VERTICAL_HAUTEUR as usize),
        ("VERTICAL_LARGEUR", bornes::VERTICAL_LARGEUR as usize),
    ];
    let reelles = [
        ("ANIMATION_S", bornes::ANIMATION_S),
        ("ARRONDI_FOND", bornes::ARRONDI_FOND),
        ("ARRONDI_FOND_MAX", bornes::ARRONDI_FOND_MAX),
        ("BAISSE_DEPART_DB", bornes::BAISSE_DEPART_DB),
        ("BAISSE_MAX_DB", bornes::BAISSE_MAX_DB),
        ("BAISSE_MIN_DB", bornes::BAISSE_MIN_DB),
        ("CONTOUR_TEXTE_MAX", bornes::CONTOUR_TEXTE_MAX),
        ("COUPES_OPPOSEES_MAX", bornes::COUPES_OPPOSEES_MAX),
        ("COUPE_MAX", bornes::COUPE_MAX),
        ("CRETE_MAX_DB", bornes::CRETE_MAX_DB),
        ("CRETE_MIN_DB", bornes::CRETE_MIN_DB),
        ("DECALAGE_PLAN_MAX", bornes::DECALAGE_PLAN_MAX),
        ("FIGE_DEPART_S", FIGE_DEPART_S),
        ("FIGE_MAX_S", bornes::FIGE_MAX_S),
        ("FIGE_MIN_S", bornes::FIGE_MIN_S),
        ("FONDU_MAX_S", bornes::FONDU_MAX_S),
        ("INSTANT_MAX_S", bornes::INSTANT_MAX_S),
        ("INTERLETTRAGE_MAX", bornes::INTERLETTRAGE_MAX),
        ("INTERLETTRAGE_MIN", bornes::INTERLETTRAGE_MIN),
        ("LARGEUR_DESSUS_MAX", bornes::LARGEUR_DESSUS_MAX),
        ("LARGEUR_DESSUS_MIN", bornes::LARGEUR_DESSUS_MIN),
        ("LUFS_DEPART", LUFS_DEPART),
        ("LUFS_ECART_MAX", bornes::LUFS_ECART_MAX),
        ("LUFS_ECART_MIN", bornes::LUFS_ECART_MIN),
        ("LUFS_MAX", bornes::LUFS_MAX),
        ("LUFS_MIN", bornes::LUFS_MIN),
        ("MARGE_FOND", bornes::MARGE_FOND),
        ("MARGE_FOND_MAX", bornes::MARGE_FOND_MAX),
        ("MEDIA_MAX_S", bornes::MEDIA_MAX_S),
        ("MONTAGE_MAX_S", bornes::MONTAGE_MAX_S),
        ("MOUVEMENT_MAX", bornes::MOUVEMENT_MAX),
        ("OMBRE_TEXTE_MAX", bornes::OMBRE_TEXTE_MAX),
        ("OUTIL_LUFS_MAX", bornes::OUTIL_LUFS_MAX),
        ("PARTIE_MIN_S", bornes::PARTIE_MIN_S),
        ("PETIT_COTE", bornes::PETIT_COTE),
        ("PHOTO_S", bornes::PHOTO_S),
        ("ROTATION_PLAN_MAX", bornes::ROTATION_PLAN_MAX),
        ("TAILLE_TEXTE_MAX", bornes::TAILLE_TEXTE_MAX),
        ("TAILLE_TEXTE_MIN", bornes::TAILLE_TEXTE_MIN),
        ("TRANSITION_MAX_S", bornes::TRANSITION_MAX_S),
        ("TRANSITION_MIN_S", bornes::TRANSITION_MIN_S),
        ("VITESSE_MAX", bornes::VITESSE_MAX),
        ("VITESSE_MIN", bornes::VITESSE_MIN),
        ("VITESSE_PLAN_MAX", bornes::VITESSE_PLAN_MAX),
        ("VITESSE_PLAN_MIN", bornes::VITESSE_PLAN_MIN),
        ("VOLUME_MAX_DB", bornes::VOLUME_MAX_DB),
        ("VOLUME_MIN_DB", bornes::VOLUME_MIN_DB),
        ("ZOOM_PLAN_MAX", bornes::ZOOM_PLAN_MAX),
        ("ZOOM_PLAN_MIN", bornes::ZOOM_PLAN_MIN),
    ];
    let lignes = entieres.map(|(nom, valeur)| (nom, valeur.to_string())).into_iter().chain(reelles.map(|(nom, valeur)| (nom, valeur.to_string())));
    let lignes = lignes.chain([("CADENCES", format!("{:?}", bornes::CADENCES))]);
    let texte: String = lignes.map(|(nom, valeur)| format!("export const {nom} = {valeur};\n")).collect();
    let ici = Config::from_env().out_dir().join("bornes.ts");
    std::fs::write(ici, format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/bornes.rs. Ne se modifie pas à la main.\n{texte}")).unwrap();
}

/// La page annonce la taille et le poids d'un export avant de le demander : elle les lit ici, sans les recalculer.
#[test]
fn les_ecrans_recoivent_les_memes_tailles_d_export() {
    use Proportions::{Carre, Horizontal, Portrait, Vertical};
    let nom = |valeur: serde_json::Value| valeur.as_str().unwrap().to_owned();
    let cadres: BTreeMap<String, BTreeMap<String, (u32, u32)>> = TailleExport::TOUTES.iter().map(|t| (nom(json!(t)), [Vertical, Portrait, Carre, Horizontal].map(|p| (nom(json!(p)), t.cadre(p))).into())).collect();
    let debits: BTreeMap<String, BTreeMap<String, [u32; 2]>> = TailleExport::TOUTES.iter().map(|t| (nom(json!(t)), QualiteExport::TOUTES.map(|q| (nom(json!(q)), [t.debit(q, IMAGES_LENTES), t.debit(q, IMAGES_LENTES + 1)])).into())).collect();
    let texte = format!(
        "// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/export.rs. Ne se modifie pas à la main.\nimport type {{ Proportions }} from './Proportions.ts';\nimport type {{ QualiteExport }} from './QualiteExport.ts';\nimport type {{ TailleExport }} from './TailleExport.ts';\n\n/** Au-delà de tant d'images par seconde, c'est le second débit qui vaut. */\nexport const IMAGES_LENTES = {IMAGES_LENTES};\n\n/** [largeur, hauteur] */\nexport const CADRES: Record<TailleExport, Record<Proportions, [number, number]>> = {};\n\n/** [jusqu'à IMAGES_LENTES, au-delà], en bits par seconde. */\nexport const DEBITS: Record<TailleExport, Record<QualiteExport, [number, number]>> = {};\n",
        serde_json::to_string_pretty(&cadres).unwrap(),
        serde_json::to_string_pretty(&debits).unwrap()
    );
    std::fs::write(Config::from_env().out_dir().join("exports.ts"), texte).unwrap();
}

/// Une table de faits, pas un type : elle s'écrit comme les limites.
#[test]
fn les_ecrans_recoivent_la_meme_table_des_licences() {
    let table = serde_json::to_string_pretty(&Licence::TOUTES.map(Licence::connue)).unwrap();
    let texte = format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/licences.rs. Ne se modifie pas à la main.\nimport type {{ LicenceConnue }} from './LicenceConnue.ts';\n\nexport const LICENCES: LicenceConnue[] = {table};\n");
    std::fs::write(Config::from_env().out_dir().join("licences.ts"), texte).unwrap();
}

#[test]
fn les_ecrans_savent_quels_points_s_ecartent() {
    let sujets = noms(&Sujet::decl(&Config::new()));
    assert!(sujets.len() > 10, "la lecture des noms a changé : {sujets:?}");
    let table: BTreeMap<String, bool> = sujets.into_iter().map(|nom| (nom.clone(), from_value::<Sujet>(json!({ "type": nom, "lecon": "a" })).unwrap().s_ecarte())).collect();
    let texte = format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/controle.rs. Ne se modifie pas à la main.\nimport type {{ Sujet }} from './Sujet.ts';\n\nexport const S_ECARTE: Record<Sujet['type'], boolean> = {};\n", serde_json::to_string_pretty(&table).unwrap());
    std::fs::write(Config::from_env().out_dir().join("sujets.ts"), texte).unwrap();
}

#[test]
fn les_ecrans_recoivent_la_meme_table_des_reseaux() {
    let reseaux = serde_json::to_string_pretty(&Reseau::TOUS.map(Reseau::connu)).unwrap();
    let comptes = serde_json::to_string_pretty(&Modele::TOUS.map(CompteType::de)).unwrap();
    let texte = format!("// Fabriqué par `cargo test -p regie-formats` d'après crates/formats/src/reseaux.rs. Ne se modifie pas à la main.\nimport type {{ CompteType }} from './CompteType.ts';\nimport type {{ ReseauConnu }} from './ReseauConnu.ts';\n\nexport const RESEAUX: ReseauConnu[] = {reseaux};\n\nexport const COMPTES_TYPES: CompteType[] = {comptes};\n");
    std::fs::write(Config::from_env().out_dir().join("reseaux.ts"), texte).unwrap();
}

/// Un compte rempli d'avance doit pouvoir s'enregistrer tel quel.
#[test]
fn les_comptes_types_passent_leurs_propres_limites() {
    for modele in Modele::TOUS {
        let CompteType { reseaux, son, fige_s, .. } = CompteType::de(modele);
        let compte = Compte { id: Id::try_from("a".to_owned()).unwrap(), nom: "Mon compte".into(), reseaux, autre: String::new(), son, fige_s, heure: None };
        Action::ChangerComptes { comptes: vec![compte] }.verifier().unwrap();
    }
}

#[test]
fn ce_qu_on_laisse_dehors_reste_dans_le_dossier_ajoute() {
    let ajouter = |ignores: serde_json::Value| from_value::<Action>(json!({ "type": "ajouter_source", "lieu": "/Films", "nom": "Films", "decoupe": "dossier", "ignores": ignores })).unwrap().verifier();
    assert!(ajouter(json!([])).is_ok());
    assert!(ajouter(json!(["brouillons", "prises/un.mp4"])).is_ok());
    for refuse in ["", "..", "a/../b", "/Films/a", "a//b"] {
        assert!(ajouter(json!([refuse])).is_err(), "{refuse}");
    }
}

#[test]
fn le_controle_refuse_ce_qui_n_a_pas_de_sens() {
    let compte = |limites: serde_json::Value| json!({ "type": "changer_comptes", "comptes": [{ "id": "a", "nom": "Mon compte", "reseaux": { "tiktok": limites } }] });
    assert!(!refusee(compte(json!({}))));
    assert!(!refusee(compte(json!({ "taille": { "largeur": 1080, "hauteur": 1920 }, "duree_min_s": 3, "duree_max_s": 90, "legende_max": 2200 }))));
    assert!(refusee(compte(json!({ "taille": { "largeur": 0, "hauteur": 1920 } }))));
    assert!(refusee(compte(json!({ "duree_min_s": 90, "duree_max_s": 3 }))));
    assert!(refusee(compte(json!({ "legende_max": 0 }))));
    assert!(refusee(json!({ "type": "changer_comptes", "comptes": [{ "id": "a", "nom": "A", "reseaux": {} }, { "id": "a", "nom": "B", "reseaux": {} }] })));
    assert!(refusee(json!({ "type": "changer_comptes", "comptes": [{ "id": "a", "nom": "A", "reseaux": {}, "fige_s": 0.4 }] })));
    let a_l_heure = |heure: &str| json!({ "type": "changer_comptes", "comptes": [{ "id": "a", "nom": "A", "reseaux": {}, "heure": heure }] });
    assert!(["00:00", "18:30", "23:59"].iter().all(|h| !refusee(a_l_heure(h))));
    assert!(["24:00", "18:60", "8:30", "18h30", "18:3", "", "+1:30", "18:30:00"].iter().all(|h| refusee(a_l_heure(h))));

    let juger = |sujet: &str, verdict: &str, raison: Option<&str>| json!({ "type": "juger", "video": "a", "sujet": { "type": sujet }, "verdict": verdict, "raison": raison });
    assert!(!refusee(juger("zones", "bon", None)));
    assert!(!refusee(juger("volume", "ecarte", Some("Voulu plus fort"))));
    assert!(!refusee(juger("volume", "ecarte", Some(&"é\n".repeat(bornes::NOM_CARACTERES / 2)))), "la raison s'écrit sur plusieurs lignes");
    assert!(refusee(juger("volume", "ecarte", Some(&"é".repeat(bornes::NOM_CARACTERES + 1)))));
    assert!(refusee(juger("volume", "bon", None)), "un point mesuré ne se déclare pas bon");
    assert!(refusee(juger("compte", "ecarte", None)), "sans compte, rien n'est contrôlé");
    assert!(refusee(juger("zones", "bon", Some("une raison"))));

    let vouloir = |debut: f64, fin: f64| json!({ "type": "vouloir", "video": "a", "passage": { "debut_s": debut, "fin_s": fin }, "voulu": true });
    assert!(!refusee(vouloir(3.0, 5.0)));
    assert!(refusee(vouloir(5.0, 3.0)));

    let lecon = |phrase: &str, verification: serde_json::Value| json!({ "type": "ecrire_lecon", "lecon": null, "consigne": { "phrase": phrase, "verification": verification } });
    assert!(!refusee(lecon("Pas de texte sous les boutons", json!({ "type": "a_regarder" }))));
    assert!(refusee(lecon("  ", json!({ "type": "a_regarder" }))));
    assert!(refusee(lecon("Trop figé", json!({ "type": "fige", "des_s": 0.1 }))));
}

#[test]
fn une_phrase_se_corrige_et_se_vide_mais_reste_bornee() {
    let corriger = |texte: &str| json!({ "type": "corriger_phrase", "video": "a", "phrase": "p", "avant": "Bonjour", "texte": texte });
    assert!(!refusee(corriger("")), "vider une phrase la retire");
    assert!(!refusee(corriger(&"é".repeat(bornes::PHRASE_CARACTERES))));
    assert!(refusee(corriger(&"é".repeat(bornes::PHRASE_CARACTERES + 1))));
    assert!(refusee(json!({ "type": "exporter_sous_titres", "video": "a", "format": "srt", "lieu": "" })));
    assert!(from_value::<Action>(json!({ "type": "ecouter", "video": "a", "langue": "klingon" })).is_err());
}

#[test]
fn des_paroles_demesurees_ou_hors_du_temps_sont_refusees() {
    let paroles = |debut: f64, mots: usize| -> Paroles {
        let mots: Vec<_> = (0..mots).map(|_| json!({ "debut_s": debut, "fin_s": debut, "texte": "oui" })).collect();
        from_value(json!({ "version": 1, "revision": 1, "video": "a", "repere": { "octets": 1, "bouts": "b" }, "modele": "m", "ecoutees_le": "2026-12-25T03:00:00Z", "phrases": [{ "id": "p", "debut_s": debut, "fin_s": debut, "mots": mots }] })).unwrap()
    };
    assert_eq!(paroles(1.0, 2).phrases[0].texte(), "oui oui");
    paroles(1.0, 2).verifier().unwrap();
    assert!(paroles(-1.0, 2).verifier().is_err());
    assert!(paroles(bornes::INSTANT_MAX_S + 1.0, 2).verifier().is_err());
    assert!(paroles(1.0, bornes::PHRASE_CARACTERES).verifier().is_err());
}

#[test]
fn une_sortie_a_une_vraie_date_et_des_chiffres_possibles() {
    let planifier = |le: serde_json::Value, reseaux: serde_json::Value| json!({ "type": "planifier", "video": "a", "reseaux": reseaux, "le": le });
    for bon in ["2026-12-25T10:30:00Z", "2028-02-29T23:59:59Z"] {
        assert!(!refusee(planifier(json!(bon), json!(["tiktok", "youtube"]))), "{bon}");
    }
    assert!(!refusee(planifier(json!(null), json!(["tiktok"]))));
    assert!(refusee(planifier(json!(null), json!([]))));
    for faux in ["", "2026-12-25", "2026-12-25T10:30:00", "2026-12-25T10:30Z", "2027-02-29T10:00:00Z", "2026-12-25T24:00:00Z", "2026-12-25T10:60:00Z", "2026-12-25 10:30:00Z", "2026-12-25T10:30:00+01:00", "2026-12-25T+1:30:00Z", "é026-12-25T10:30:00Z", "2026-12-25T1é:30:00Z"] {
        assert!(refusee(planifier(json!(faux), json!(["tiktok"]))), "acceptée : {faux}");
    }

    let constater = |lien: &str| json!({ "type": "constater", "video": "a", "le": "2026-12-25T10:30:00Z", "liens": { "x": lien } });
    assert!(!refusee(constater("")) && !refusee(constater("https://exemple.fr/v/1")));
    assert!(refusee(constater("javascript:alert(1)")));
    assert!(refusee(json!({ "type": "constater", "video": "a", "le": null, "liens": {} })));

    let noter = |chiffres: serde_json::Value| json!({ "type": "noter_chiffres", "video": "a", "reseau": "x", "releve": null, "le": "2026-12-25T10:30:00Z", "chiffres": chiffres });
    assert!(!refusee(noter(json!({ "vues": 0 }))), "zéro est un chiffre");
    assert!(!refusee(noter(json!({ "vues": 1481, "temps_moyen_s": 12.7, "partis_avant_3_s": 34.9 }))));
    assert!(refusee(noter(json!({}))), "rien de noté");
    assert!(refusee(noter(json!({ "partis_avant_3_s": 100.1 }))));
    assert!(refusee(noter(json!({ "temps_moyen_s": -1 }))));
    assert!(refusee(noter(json!({ "vues": bornes::CHIFFRE_MAX + 1 }))));
    assert!(from_value::<Action>(noter(json!({ "vues": -1 }))).is_err());
}

#[test]
fn une_idee_a_une_phrase_et_des_notes_bornees() {
    let ecrire = |phrase: &str, notes: &str, lien: &str| json!({ "type": "ecrire_idee", "idee": null, "note": { "genre": "accroche", "phrase": phrase, "notes": notes, "lien": lien } });
    assert!(!refusee(ecrire("Tu arroses trop tes plantes", "", "")));
    assert!(!refusee(ecrire("Tu arroses trop tes plantes", "Deux\nlignes", "https://exemple.fr")));
    assert!(refusee(ecrire("  ", "", "")));
    assert!(refusee(ecrire("Arrosage", &"é".repeat(bornes::IDEE_NOTES_CARACTERES + 1), "")));
    assert!(refusee(ecrire("Arrosage", "", "http://exemple.fr")));
    assert!(refusee(json!({ "type": "retirer_idees", "idees": [] })));
    assert!(refusee(json!({ "type": "retirer_idees", "idees": ["a", "a"] })));
    assert!(refusee(json!({ "type": "creer_video", "titre": " ", "liste": "l", "idee": null, "accroche": null, "source": null })));
}

#[test]
fn chaque_langue_se_retrouve_par_son_code() {
    for langue in Langue::TOUTES {
        assert_eq!(Langue::du_code(langue.code()), Some(langue));
        assert_eq!(from_value::<Langue>(json!(langue.code())).unwrap(), langue);
    }
    assert_eq!(Langue::du_code("tlh"), None);
}

#[test]
fn une_demande_inconnue_ou_tordue_est_refusee() {
    for tordue in [
        json!({ "type": "effacer_tout" }),
        json!({ "type": "video", "video": "../secret" }),
        json!({ "type": "video", "video": "ABC" }),
        json!({ "type": "video", "video": "a", "en_plus": 1 }),
        json!({ "type": "videos", "en_plus": 1 }),
        json!({ "type": "renommer", "video": "a" }),
        json!({ "type": "designer", "video": "a", "role": "patron", "chemin": null }),
    ] {
        assert!(from_value::<Action>(tordue.clone()).is_err(), "acceptée : {tordue}");
    }
}

#[test]
fn une_question_et_sa_reponse_sont_courtes_et_ses_choix_differents() {
    let poser = |texte: &str, choix: serde_json::Value| json!({ "type": "poser_question", "texte": texte, "video": null, "choix": choix });
    assert!(!refusee(poser("On garde le début ?", json!([]))));
    assert!(!refusee(poser("On garde le début ?", json!(["Oui", "Non"]))));
    assert!(refusee(poser(" ", json!([]))));
    assert!(refusee(poser(&"é".repeat(bornes::QUESTION_CARACTERES + 1), json!([]))));
    assert!(refusee(poser("Laquelle ?", json!(["a", "a"]))));
    assert!(refusee(poser("Laquelle ?", json!(["a", "b", "c", "d", "e"]))));
    assert!(refusee(poser("Laquelle ?", json!(["a", " "]))));
    assert!(refusee(json!({ "type": "repondre_question", "question": "a", "reponse": " " })));
    assert!(refusee(json!({ "type": "retirer_questions", "questions": [] })));
    assert!(refusee(json!({ "type": "retirer_questions", "questions": ["a", "a"] })));
}

/// Six noms sont communs aux deux listes. Les autres actions passent par `agir`, où chacune se vérifie.
#[test]
fn une_ia_a_ses_demandes_courtes_et_toutes_les_actions_par_agir() {
    let connue = |nom: &str| !from_value::<DemandeIa>(json!({ "type": nom })).is_err_and(|e| e.to_string().contains("unknown variant"));
    let permises: Vec<String> = noms(&Action::decl(&Config::new())).into_iter().filter(|nom| connue(nom)).collect();
    assert_eq!(permises, ["creer_video", "ecrire_legende", "lire_montage", "lire_texte", "noter_chiffres", "poser_question"]);

    let demande = |d: serde_json::Value| from_value::<DemandeIa>(d);
    assert!(demande(json!({ "type": "agir", "quoi": "Ranger", "actions": [{ "type": "renommer" }] })).is_ok());
    assert!(demande(json!({ "type": "montrer_version", "video": "a", "chemin": "v2.mp4" })).is_ok());
    assert!(demande(json!({ "type": "lire_idees", "en_plus": 1 })).is_err());
    assert!(demande(json!({ "type": "lire_video", "video": "../secret" })).is_err());
    assert!(demande(json!({ "type": "noter_idee", "idee": "a", "note": { "genre": "idee", "phrase": "Une idée" } })).is_err(), "une idée existante ne se change pas");
    assert!(demande(json!({ "type": "noter_chiffres", "video": "a", "releve": "r", "reseau": "x", "le": "2026-12-25T10:30:00Z", "chiffres": {} })).is_err());
}

fn refusee(demande: serde_json::Value) -> bool {
    from_value::<Action>(demande).unwrap().verifier().is_err()
}

#[test]
fn les_bornes_tiennent() {
    let retour = |instant: f64, texte: &str, x: f64| json!({ "type": "ajouter_retour", "video": "a", "instant_s": instant, "texte": texte, "point": { "x": x, "y": 0.5 } });
    assert!(!refusee(retour(0.0, "Trop long ici", 1.0)));
    assert!(!refusee(retour(1.0, &"é".repeat(bornes::RETOUR_CARACTERES), 0.0)));
    assert!(refusee(retour(-0.1, "x", 0.5)));
    assert!(refusee(retour(bornes::INSTANT_MAX_S + 1.0, "x", 0.5)));
    assert!(refusee(retour(1.0, "  \n", 0.5)));
    assert!(refusee(retour(1.0, &"é".repeat(bornes::RETOUR_CARACTERES + 1), 0.5)));
    assert!(refusee(retour(1.0, "x", 1.01)));
    assert!(refusee(json!({ "type": "renommer", "video": "a", "titre": "deux\nlignes" })));
    assert!(refusee(json!({ "type": "classer", "videos": [], "etape": { "type": "publiee" } })));
    assert!(refusee(json!({ "type": "lire_texte", "video": "a", "chemin": "" })));
    assert!(refusee(json!({ "type": "modifier_retour", "video": "a", "retour": "b", "texte": null, "etat": null, "reponse": null })));
    let etape = |id: &str| json!({ "id": id, "nom": "Écrire", "exigences": ["script"] });
    let listes = |etapes: serde_json::Value| json!({ "type": "changer_listes", "listes": [{ "id": "l", "nom": "Courte", "etapes": etapes }] });
    assert!(!refusee(listes(json!([etape("a"), etape("b")]))));
    assert!(refusee(listes(json!([etape("a")]))));
    assert!(refusee(listes(json!([etape("a"), etape("a")]))));
}

#[test]
fn une_fiche_ancienne_ou_plus_recente_se_lit() {
    let fiche: Fiche = from_value(json!({
        "version": 1, "id": "a", "revision": 3, "titre": "T", "source": "s", "dossier": "", "etape": { "type": "a_trier" },
        "creee_le": "2026-12-25T03:00:00Z", "modifiee_le": "2026-12-25T03:00:00Z", "venu_du_futur": { "x": 1 }
    })).unwrap();
    assert!(fiche.retours.is_empty() && fiche.pieces.is_empty() && fiche.musique == Musique::default() && fiche.fabriques.is_empty() && fiche.controle == ControleNote::default() && fiche.lecons_vues.is_empty() && fiche.sorties.is_empty() && fiche.idee.is_none());
    let finale: Fabrique = from_value(json!({ "chemin": "film-finale.mp4", "empreintes": ["a"], "le": "2026-12-25T03:00:00Z" })).unwrap();
    assert!(finale.sous_titres.is_empty() && serde_json::to_value(&finale).unwrap().get("sous_titres").is_none());
    let atelier: FicheAtelier = from_value(json!({ "version": 1, "id": "a", "revision": 1, "listes": [], "cree_le": "2026-12-25T03:00:00Z" })).unwrap();
    assert!(atelier.comptes.is_empty() && atelier.lecons.is_empty());
}
