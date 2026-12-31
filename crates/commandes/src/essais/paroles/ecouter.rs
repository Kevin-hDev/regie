//! Une écoute, du bouton aux phrases gardées : ce qui part à whisper, ce qui s'écrit, ce qui s'annule, ce qui se refuse d'avance.
use super::*;
use crate::essais::historique::{actions, basculer, dernier};
use crate::essais::plateau::fabriquer;
use regie_formats::{CodeErreur, EtatFichier, Evenement, GenreTravail, Langue, SansEcoute};

#[test]
fn ecoutee_une_video_a_ses_phrases_et_rien_ne_traine() {
    let scene = Scene::prete();
    assert_eq!(scene.vues(), ParolesVues { empeche: None, ecoute: None, du_montage: None });
    let recu = scene.banc.ecouter();
    let travail = scene.ecouter().unwrap();
    assert_eq!((travail.genre, travail.video.as_ref()), (GenreTravail::Ecoute, Some(&scene.id)));
    assert_eq!(scene.fin(Ok(travail)), EtatTravail::Fini { adresse: None });
    let ecoute = scene.ecoute();
    assert_eq!(scene.textes(), ["Bonjour à tous.", "On plante des radis."]);
    assert_eq!((ecoute.langue, ecoute.d_avant), (Some(Langue::Fr), false));
    let mots: Vec<_> = ecoute.phrases[1].mots.iter().map(|m| (m.texte.as_str(), m.debut_s, m.fin_s)).collect();
    assert_eq!(mots, [("On", 1.0, 1.2), ("plante", 1.2, 1.5), ("des", 1.5, 1.6), ("radis.", 1.6, 1.9)]);
    assert!(recu.try_iter().any(|e| matches!(e, Evenement::Videos { videos: Some(v) } if v == [scene.id.clone()])));
    assert_eq!(scene.rangement(), [NOM]);
    // Sur le disque, le contrat, écrit sans mise en page.
    let gardees = scene.gardees();
    assert_eq!((gardees.version, gardees.revision, gardees.modele.as_str(), gardees.video), (1, 1, NOM, scene.id.clone()));
    assert_eq!(gardees.repere, crate::reperes::repere(&scene.banc.chemin(FILM)).unwrap());
    assert_eq!(fs::read_to_string(scene.fichier()).unwrap().lines().count(), 1);
}

#[test]
fn whisper_recoit_un_son_a_seize_mille_et_la_langue_demandee() {
    let scene = Scene::prete().ecoutee();
    scene.fin(scene.travail(json!({ "type": "ecouter", "video": scene.id, "langue": "uk" })));
    let ecoutes = fs::read_to_string(scene.faux("ecoutes")).unwrap();
    let voulu = |langue: &str| format!("-m {NOM} -l {langue} -f ecoute.wav -ojf -of ecoute -np -pp");
    assert_eq!(ecoutes.lines().collect::<Vec<_>>(), [voulu("auto"), voulu("uk")]);
    let son = fs::read(scene.faux("entendu.wav")).unwrap();
    let nombre = |ou: usize| u32::from_le_bytes(son[ou..ou + 4].try_into().unwrap());
    // Un canal, seize mille échantillons par seconde de seize bits, deux secondes.
    assert_eq!((&son[..4], &son[8..12], son[22], nombre(24), son[34]), (&b"RIFF"[..], &b"WAVE"[..], 1, 16_000, 16));
    assert!((62_000..66_000).contains(&son.len()), "{}", son.len());
}

#[test]
fn l_avancee_est_celle_de_whisper() {
    let scene = Scene::prete();
    scene.regler("bloque");
    let travail = scene.ecouter().unwrap();
    attendre("quinze pour cent", || scene.banc.travaux().into_iter().find(|t| t.id == travail.id).filter(|t| matches!(t.etat, EtatTravail::EnCours { part } if (part - 0.15).abs() < 1e-6)));
    scene.deregler("bloque");
    assert_eq!(scene.fin(Ok(travail)), EtatTravail::Fini { adresse: None });
}

/// Le vrai FFmpeg mesure le silence, whisper y invente une phrase.
#[test]
fn une_phrase_inventee_dans_le_silence_ne_se_garde_pas() {
    let scene = Scene::prete();
    let film = scene.banc.chemin(FILM);
    fabriquer(&film, r"-f lavfi -i color=red:s=64x64:r=5:d=5 -f lavfi -i aevalsrc=if(between(t\,1\,2)\,0.5*sin(880*PI*t)\,0):s=48000:d=5 -c:v libx264 -c:a aac");
    let dites = resultat("fr", &[(0, 3000, &[(b" Bonjour.", 0, 3000)]), (3000, 5000, &[(" Sous-titrage Société Radio-Canada".as_bytes(), 3000, 5000)])]);
    scene.entendra(dites);
    scene.reecouter();
    let phrases = scene.ecoute().phrases;
    assert_eq!(scene.textes(), ["Bonjour."]);
    assert!((phrases[0].debut_s - 1.0).abs() < 0.1 && (phrases[0].fin_s - 2.0).abs() < 0.1, "{phrases:?}");
}

#[test]
fn personne_ne_parle_et_c_est_ecrit() {
    let scene = Scene::prete();
    scene.entendra(resultat("en", &[(0, 2000, &[(b" ...", 0, 2000)])]));
    scene.reecouter();
    let ecoute = scene.ecoute();
    assert_eq!((ecoute.phrases.len(), ecoute.langue), (0, None));
}

#[test]
fn reecoutee_puis_annulee_elle_retrouve_ses_corrections() {
    let scene = Scene::prete().ecoutee();
    scene.corriger(1, "On plante des tomates.").unwrap();
    let corrigees = scene.ecoute();
    scene.entendra(resultat("en", &[(0, 1000, &[(b" Hello.", 0, 1000)])]));
    scene.reecouter();
    assert_eq!((scene.textes(), scene.ecoute().langue), (vec!["Hello.".to_owned()], Some(Langue::En)));
    let quoi: Vec<String> = actions(&scene.banc, Some(&scene.id)).into_iter().map(|a| a.quoi).collect();
    assert_eq!(quoi, ["Paroles réécoutées", "Phrase corrigée", "Paroles écoutées"]);
    let recu = scene.banc.ecouter();
    basculer(&scene.banc, "annuler");
    assert_eq!(scene.ecoute(), corrigees);
    assert!(recu.try_iter().any(|e| matches!(e, Evenement::Videos { videos: Some(v) } if v == [scene.id.clone()])));
    basculer(&scene.banc, "retablir");
    assert_eq!(scene.textes(), ["Hello."]);
    // Jusqu'au bout : comme si on ne l'avait jamais écoutée.
    (0..3).for_each(|_| drop(basculer(&scene.banc, "annuler")));
    assert_eq!((scene.vues().ecoute, scene.fichier().exists()), (None, false));
    (0..2).for_each(|_| drop(basculer(&scene.banc, "retablir")));
    assert_eq!(scene.ecoute(), corrigees);
}

#[test]
fn changee_ailleurs_une_ecoute_ne_s_annule_plus() {
    let scene = Scene::prete().ecoutee();
    let mut ailleurs = scene.gardees();
    ailleurs.phrases.remove(0);
    fs::write(scene.fichier(), serde_json::to_vec(&ailleurs).unwrap()).unwrap();
    assert!(!dernier(&scene.banc).annulable);
    assert_eq!(code(scene.banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(scene.textes(), ["On plante des radis."]);
}

#[test]
fn ce_qui_manque_se_nomme() {
    let whisper = "Il manque whisper.cpp, le programme qui écoute les paroles. Il vient avec Régie : réinstalle-la.";
    assert_eq!(refuse(Scene::avec(|p| p.whisper = None).ecouter(), whisper), CodeErreur::ProgrammeAbsent);
    let sans_modele = Scene::sans_modele();
    assert_eq!(refuse(sans_modele.ecouter(), "Il manque le modèle qui écoute. Télécharge-le dans Réglages, puis recommence."), CodeErreur::Introuvable);
    let sans_ffmpeg = Scene::avec(|p| p.ffmpeg = None);
    fs::create_dir_all(sans_ffmpeg.banc.chemin("ordi/modeles")).unwrap();
    fs::write(sans_ffmpeg.modele(""), contenu_du_modele()).unwrap();
    assert_eq!(refuse(sans_ffmpeg.ecouter(), "Il manque FFmpeg, le programme qui lit et convertit les vidéos. Il vient avec Régie : réinstalle-la."), CodeErreur::ProgrammeAbsent);
    // Un programme retiré depuis l'ouverture de Régie.
    let scene = Scene::prete();
    fs::remove_file(scene.faux("whisper-cli")).unwrap();
    assert_eq!(scene.fin(scene.ecouter()), echec(whisper));
    assert_eq!((scene.vues().ecoute, scene.rangement()), (None, vec![NOM.to_owned()]));
}

#[test]
fn ce_qui_empeche_d_ecouter_se_dit_avant() {
    let scene = Scene::prete();
    let film = scene.banc.chemin(FILM);
    fabriquer(&film, "-f lavfi -i color=red:s=64x64:r=5:d=1 -c:v libx264");
    crate::essais::fabrique::vieillir(&film, 1);
    attendre("la mesure", || (scene.vues().empeche == Some(SansEcoute::SansSon)).then_some(()));
    let muette = "Cette vidéo n'a pas de son : il n'y a rien à écouter.";
    assert_eq!(refuse(scene.ecouter(), muette), CodeErreur::DemandeInvalide);
    fs::remove_file(&film).unwrap();
    assert_eq!(scene.vues().empeche, Some(SansEcoute::FichierAbsent { etat: EtatFichier::Introuvable }));
    assert!(scene.ecouter().is_err());
    assert!(!scene.faux("ecoutes").exists());
}

/// Pas encore mesurée, elle part ; c'est l'écoute qui découvre qu'il n'y a pas de son.
#[test]
fn sans_son_l_ecoute_le_dit_sans_lancer_whisper() {
    let scene = Scene::prete();
    fabriquer(&scene.banc.chemin(FILM), "-f lavfi -i color=red:s=64x64:r=5:d=1 -c:v libx264");
    crate::essais::fabrique::vieillir(&scene.banc.chemin(FILM), 1);
    let dit = match scene.ecouter() {
        Ok(travail) => scene.fin(Ok(travail)),
        Err(refus) => echec(&refus.message),
    };
    assert_eq!(dit, echec("Cette vidéo n'a pas de son : il n'y a rien à écouter."));
    assert!(!scene.faux("ecoutes").exists() && scene.vues().ecoute.is_none());
}

#[test]
fn une_video_remplacee_depuis_l_ecoute_le_dit() {
    let scene = Scene::prete().ecoutee();
    let mut autre = media("film.mp4");
    autre.extend([0; 64]);
    fs::write(scene.banc.chemin(FILM), autre).unwrap();
    assert!(scene.ecoute().d_avant);
    fs::remove_file(scene.banc.chemin(FILM)).unwrap();
    assert!(!scene.ecoute().d_avant);
}
