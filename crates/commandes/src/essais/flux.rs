//! Un programme nourri et lu au fil de l'eau : rien ne s'accumule, rien ne se bloque, rien ne reste derrière.
use super::plateau::{script, vivant};
use crate::programmes::{executer, executer_en_flux, executer_en_guettant, Echec};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const LONGTEMPS: Duration = Duration::from_secs(60);
static JAMAIS: AtomicBool = AtomicBool::new(false);

/// `lignes` : un petit programme de l'interpréteur de commandes.
fn programme(dossier: &std::path::Path, lignes: &str) -> Command {
    Command::new(script(&dossier.join("programme"), lignes))
}

#[test]
fn ce_qui_entre_ressort_sans_s_accumuler() {
    const MORCEAUX: usize = 800;
    let (mut donnes, mut lus, mut plus_gros) = (0, 0_usize, 0);
    let mut nourrir = |morceau: &mut Vec<u8>| {
        if donnes < MORCEAUX {
            morceau.resize(64 * 1024, (donnes % 251) as u8);
            donnes += 1;
        }
        Ok(())
    };
    let mut entendre = |morceau: &[u8]| {
        for octet in morceau {
            assert_eq!(*octet, (lus / (64 * 1024) % 251) as u8);
            lus += 1;
        }
        plus_gros = plus_gros.max(morceau.len());
        Ok(())
    };
    executer_en_flux(Command::new("/bin/cat"), LONGTEMPS, &JAMAIS, Some(&mut nourrir), &mut entendre).unwrap();
    assert_eq!(lus, MORCEAUX * 64 * 1024);
    assert!(plus_gros <= 64 * 1024);
}

#[test]
fn un_arret_se_voit_tout_de_suite_meme_quand_le_tube_est_plein() {
    let dossier = tempfile::tempdir().unwrap();
    let numero = dossier.path().join("numero");
    // Il ne lit jamais : passé la taille du tube, plus une écriture n'aboutit.
    let bouche = programme(dossier.path(), &format!("echo $$ > '{}'\nexec sleep 60", numero.display()));
    let arret = AtomicBool::new(false);
    let demande = std::thread::scope(|fils| {
        let demande = fils.spawn(|| {
            // Sur une machine chargée, le programme met parfois plus longtemps que le délai à démarrer.
            for _ in 0..1000 {
                if std::fs::metadata(&numero).is_ok_and(|infos| infos.len() > 0) { break; }
                std::thread::sleep(Duration::from_millis(10));
            }
            std::thread::sleep(Duration::from_millis(400));
            arret.store(true, Ordering::Relaxed);
            Instant::now()
        });
        let rendu = executer_en_flux(bouche, LONGTEMPS, &arret, Some(&mut |m| { m.resize(64 * 1024, 0); Ok(()) }), &mut |_| Ok(()));
        let vu = Instant::now();
        assert!(matches!(rendu, Err(Echec::Arrete)), "{rendu:?}");
        vu.duration_since(demande.join().unwrap())
    });
    assert!(demande < Duration::from_millis(100), "{demande:?}");
    assert!(!vivant(&numero));
}

/// whisper ne dit son avancée que dans ses plaintes : elles se lisent pendant qu'il tourne, et ce qu'on y voit peut l'arrêter.
#[test]
fn ses_plaintes_se_lisent_en_route_et_peuvent_l_arreter() {
    let dossier = tempfile::tempdir().unwrap();
    let numero = dossier.path().join("numero");
    let bavard = programme(dossier.path(), &format!("echo $$ > '{}'\nhead -c 200000 /dev/zero\necho 'progress =  15%' >&2\nexec sleep 60", numero.display()));
    let rendu = executer_en_guettant(bavard, LONGTEMPS, &JAMAIS, &mut |plaintes| if plaintes.ends_with(b"15%\n") { Err(Echec::Refuse) } else { Ok(()) });
    assert!(matches!(rendu, Err(Echec::Refuse)), "{rendu:?}");
    assert!(!vivant(&numero));
    executer_en_guettant(programme(dossier.path(), "exit 0"), LONGTEMPS, &JAMAIS, &mut |_| Ok(())).unwrap();
}

#[test]
fn un_programme_qui_meurt_en_route_se_dit_sans_bloquer() {
    let dossier = tempfile::tempdir().unwrap();
    let debut = Instant::now();
    for (lignes, reussi) in [("head -c 100000 > /dev/null; exit 1", false), ("kill -9 $$", false), ("head -c 100000 > /dev/null; exit 0", true), ("exec <&-; sleep 0.1; echo assez", true)] {
        let rendu = executer_en_flux(programme(dossier.path(), lignes), LONGTEMPS, &JAMAIS, Some(&mut |m| { m.resize(64 * 1024, 0); Ok(()) }), &mut |_| Ok(()));
        assert_eq!(rendu.is_ok(), reussi, "{lignes} : {rendu:?}");
        assert!(reussi || matches!(rendu, Err(Echec::Refuse)));
    }
    assert!(debut.elapsed() < Duration::from_secs(5));
}

#[test]
fn un_programme_sans_fin_est_borne_en_temps_et_par_qui_l_ecoute() {
    let dossier = tempfile::tempdir().unwrap();
    let bavard = || programme(dossier.path(), "while :; do echo encore; done");
    let rendu = executer_en_flux(bavard(), Duration::from_millis(300), &JAMAIS, None, &mut |_| Ok(()));
    assert!(matches!(rendu, Err(Echec::TropLong)));
    let mut entendus = 0;
    let rendu = executer_en_flux(bavard(), LONGTEMPS, &JAMAIS, None, &mut |m| { entendus += m.len(); if entendus > 100_000 { Err(Echec::Refuse) } else { Ok(()) } });
    assert!(matches!(rendu, Err(Echec::Refuse)) && entendus < 300_000);
    // L'autre variante garde sa borne de 10 Mo.
    let mut octets = 0;
    let rendu = executer(Command::new("/usr/bin/yes"), LONGTEMPS, &JAMAIS, |m| octets += m.len());
    assert!(matches!(rendu, Err(Echec::Refuse)) && octets <= 10 * 1024 * 1024, "{octets}");
}

#[test]
fn les_dernieres_plaintes_sont_gardees_pas_les_premieres() {
    let dossier = tempfile::tempdir().unwrap();
    let lignes = "i=0; while [ $i -lt 4000 ]; do echo 'une plainte de trente octets..' >&2; i=$((i+1)); done; echo 'la mesure' >&2";
    let plaintes = executer_en_flux(programme(dossier.path(), lignes), LONGTEMPS, &JAMAIS, None, &mut |_| Ok(())).unwrap();
    assert!(plaintes.ends_with("la mesure\n") && plaintes.len() <= 64 * 1024, "{}", plaintes.len());
}
