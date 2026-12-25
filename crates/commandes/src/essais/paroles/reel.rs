//! Le vrai whisper et le vrai modèle. `REGIE_MODELE=<le modèle> cargo test --offline -p regie-commandes -- --ignored reel --nocapture`
use super::*;
use crate::essais::fabrique::vieillir;
use crate::essais::plateau::fabriquer;
use std::process::Command;

const DIT: &str = "Bonjour à tous. Aujourd'hui, on plante des radis sur le balcon, et dans vingt-cinq jours, on les mange.";

#[test]
#[ignore = "demande whisper-cli, son modèle de 1,6 Go et `say`"]
fn une_vraie_voix_devient_le_bon_texte_avec_des_mots_dates() {
    let modele = PathBuf::from(std::env::var_os("REGIE_MODELE").expect("REGIE_MODELE : le chemin du modèle"));
    let banc = Banc::avec(Programmes { whisper: Some("/opt/homebrew/bin/whisper-cli".into()), ..programmes() });
    let voix = banc.chemin("voix.aiff");
    assert!(Command::new("say").args(["-v", "Thomas", "-o"]).arg(&voix).arg(DIT).status().unwrap().success());
    // Six secondes de silence avant, vingt après : c'est là que whisper invente.
    fs::create_dir_all(banc.chemin("clips/film")).unwrap();
    fabriquer(&banc.chemin(FILM), &format!("-f lavfi -i color=red:s=64x64:r=5 -i {} -af adelay=6000:all=1,apad=pad_dur=20 -c:v libx264 -c:a aac -shortest", voix.display()));
    vieillir(&banc.chemin(FILM), 0);
    banc.ajouter("clips", "dossier");
    fs::create_dir_all(banc.chemin("ordi/modeles")).unwrap();
    std::os::unix::fs::symlink(modele, banc.chemin(&format!("ordi/modeles/{NOM}"))).unwrap();
    let id = banc.fiches()["film"].id.clone();
    let debut = std::time::Instant::now();
    let Reponse::Ecouter(travail) = banc.ok(json!({ "type": "ecouter", "video": id, "langue": null })) else { unreachable!() };
    let fin = loop {
        let etat = banc.travaux().into_iter().find(|t| t.id == travail.id).unwrap().etat;
        match etat {
            EtatTravail::EnAttente | EtatTravail::EnCours { .. } => std::thread::sleep(std::time::Duration::from_millis(100)),
            fini => break fini,
        }
    };
    assert_eq!(fin, EtatTravail::Fini { adresse: None });
    let Reponse::Paroles(ParolesVues { ecoute: Some(ecoute), .. }) = banc.ok(json!({ "type": "paroles", "video": id })) else { unreachable!() };
    println!("{:.1} s d'écoute, langue {:?}", debut.elapsed().as_secs_f64(), ecoute.langue);
    for phrase in &ecoute.phrases {
        println!("{:.3} → {:.3} : {}", phrase.debut_s, phrase.fin_s, phrase.texte());
        phrase.mots.iter().for_each(|m| println!("    {:.3} → {:.3} {}", m.debut_s, m.fin_s, m.texte));
    }
    let texte = ecoute.phrases.iter().map(|p| p.texte()).collect::<Vec<_>>().join(" ").to_lowercase();
    for mot in ["bonjour à tous", "aujourd'hui", "plante des radis", "balcon", "jours", "mange"] {
        assert!(texte.contains(mot), "{mot} : {texte}");
    }
    let (premiere, derniere) = (&ecoute.phrases[0], &ecoute.phrases[ecoute.phrases.len() - 1]);
    assert!((5.5..6.6).contains(&premiere.mots[0].debut_s) && derniere.fin_s < 14.0, "le silence a gardé des paroles");
    assert!(ecoute.phrases.iter().flat_map(|p| &p.mots).all(|m| m.fin_s > m.debut_s));
}
