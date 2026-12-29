#![allow(clippy::unwrap_used)]
use regie_medias::{envoi, repondre, Envoi};

#[test]
fn l_adresse_d_un_envoi_se_lit_et_rien_d_autre() {
    let lu = |chemin: &str, demande| envoi(chemin, Some(demande));
    let voulu = |place, image| Some(Envoi::Export { travail: "0a1b-2c".into(), place, image });
    for chemin in ["/export/0a1b-2c", "/export%2F0a1b-2c"] {
        assert_eq!(lu(chemin, "p=0&i=1"), voulu(0, 1), "{chemin}");
    }
    assert_eq!(lu("/export/0a1b-2c", "p=18446744073709551615&i=4294967295"), voulu(u64::MAX, u32::MAX));

    let long = format!("/export/{}", "a".repeat(41));
    for chemin in ["", "/", "/export", "/export/", "/m/0a1b", "/export/..", "/export/..%2F..", "/export/../../film", "/export/a%2Fb", "/export/a.mp4", "/export/A", "/export/a%00", "/export/a b", "/export/é", &long] {
        assert_eq!(lu(chemin, "p=0&i=1"), None, "{chemin}");
    }
    for demande in ["", "p=0", "i=1", "p=&i=1", "p=0&i=", "p=-1&i=1", "p=+1&i=1", "p=0&i=-1", "p=0&i=1&x=2", "p=0.5&i=1", "p=0x1&i=1", "p=18446744073709551616&i=1", "p=0&i=4294967296", "i=1&p=0"] {
        assert_eq!(lu("/export/0a1b-2c", demande), None, "{demande}");
    }
    assert_eq!(envoi("/export/0a1b-2c", None), None);
}

/// Les mêmes refus que pour une vidéo ; elle n'a pas d'images à compter.
#[test]
fn l_adresse_d_une_prise_ne_porte_que_sa_place() {
    let voulu = |place| Some(Envoi::Prise { prise: "0a1b-2c".into(), place });
    assert_eq!((envoi("/prise/0a1b-2c", Some("p=0")), envoi("/prise%2F0a1b-2c", Some("p=4194304"))), (voulu(0), voulu(4_194_304)));
    for chemin in ["/prise", "/prise/", "/prise/..", "/prise/..%2F..", "/prise/a%2Fb", "/prise/a.wav", "/prise/A", "/prises/0a1b"] {
        assert_eq!(envoi(chemin, Some("p=0")), None, "{chemin}");
    }
    for demande in ["", "p=", "p=-1", "p=+1", "p=0&i=1", "p=0&x=2", "p=0.5", "p=18446744073709551616"] {
        assert_eq!(envoi("/prise/0a1b-2c", Some(demande)), None, "{demande}");
    }
    assert_eq!(envoi("/prise/0a1b-2c", None), None);
}

#[test]
fn la_reponse_ne_dit_que_son_statut() {
    for statut in [204, 403, 404, 413, 500] {
        let reponse = repondre(statut);
        assert_eq!((reponse.statut, reponse.corps.len()), (statut, 0));
    }
}
