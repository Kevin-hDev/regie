//! Le compte et les réseaux d'une vidéo, et les comptes de l'atelier.
use super::super::historique::{basculer, dernier};
use super::*;
use regie_formats::{CodeErreur, Evenement, RegleSon, Taille};

const LES_DEUX: [Reseau; 2] = [Reseau::Tiktok, Reseau::Instagram];

fn destiner(banc: &Banc, videos: &[Id], compte: Option<&str>, sans: &[&str]) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "destiner", "videos": videos, "compte": compte, "sans": sans }))
}

#[test]
fn chaque_video_va_a_son_compte_et_l_atelier_n_en_ayant_qu_un_il_vaut_pour_toutes() {
    let banc = Banc::pret();
    let ids = banc.poser_fiches(3);
    banc.classer(&ids[0], "finition");
    let compte_vu = || banc.detail("Vidéo 0").controle.unwrap().compte;
    assert_eq!(compte_vu(), None);
    let recu = banc.ecouter();
    banc.comptes(&[compte("a", &LES_DEUX)]);
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Atelier, Evenement::Videos { videos: None }]);
    assert_eq!((compte_vu().unwrap().as_str(), dernier(&banc).quoi.as_str()), ("a", "Comptes modifiés"));
    // Les mêmes : rien ne s'écrit.
    let avant = banc.historique().len();
    banc.comptes(&[compte("a", &LES_DEUX)]);
    assert_eq!((banc.historique().len(), recu.try_iter().count()), (avant, 0));

    banc.comptes(&[compte("a", &LES_DEUX), compte("b", &[Reseau::Youtube])]);
    assert_eq!(compte_vu(), None);
    destiner(&banc, &ids, Some("b"), &["youtube", "facebook"]).unwrap();
    assert_eq!((compte_vu().unwrap().as_str(), dernier(&banc).quoi.as_str()), ("b", "Destination changée pour 3 vidéos"));
    // Facebook n'est pas dans ce compte : gardé, sans effet, il servira s'il y entre.
    assert_eq!(banc.fiche(&ids[1]).controle.sans, [Reseau::Youtube, Reseau::Facebook].into());
    assert!(matches!(destiner(&banc, &ids, Some("b"), &["youtube", "facebook"]), Ok(Reponse::Destiner(f)) if f.action.is_none()));
    destiner(&banc, &ids[..1], Some("b"), &[]).unwrap();
    assert_eq!((dernier(&banc).quoi.as_str(), dernier(&banc).video), ("Destination changée", Some(ids[0].clone())));
    assert_eq!(code(destiner(&banc, &ids, Some("jamais"), &[])), CodeErreur::Introuvable);

    // Retiré, il ne casse rien : la vidéo revient au seul qui reste, et le retrouve s'il est rendu.
    banc.comptes(&[compte("a", &LES_DEUX)]);
    assert_eq!((compte_vu().unwrap().as_str(), banc.fiche(&ids[0]).controle.compte.unwrap().as_str()), ("a", "b"));
    basculer(&banc, "annuler");
    assert_eq!(compte_vu().unwrap().as_str(), "b");
    basculer(&banc, "annuler");
    assert_eq!(banc.fiche(&ids[0]).controle.sans.len(), 2);
    basculer(&banc, "annuler");
    assert!(ids.iter().all(|id| banc.fiche(id).controle == Default::default()));
}

/// Les règles du compte décident, et changent sans rien remesurer.
#[test]
fn les_regles_d_un_compte_remplacent_celles_de_depart() {
    let (banc, id) = finie(programmes(), "faible.mp4");
    assert_eq!(banc.regardee(&id).restent, 1);
    let mut voix_basse = compte("a", &LES_DEUX);
    voix_basse.son = RegleSon { lufs: -22.0, ecart: 0.5, crete_max_db: -6.0 };
    banc.comptes(&[voix_basse.clone()]);
    assert_eq!(banc.mesuree().restent, 0);
    // Un réseau sans taille voulue n'en contrôle pas ; plus grande dans les mêmes proportions, elle convient.
    voix_basse.reseaux.get_mut(&Reseau::Tiktok).unwrap().taille = Some(Taille { largeur: 720, hauteur: 1280 });
    voix_basse.reseaux.get_mut(&Reseau::Instagram).unwrap().taille = None;
    banc.comptes(&[voix_basse]);
    assert_eq!(banc.mesuree().restent, 0);
    assert_eq!(banc.travaux().iter().filter(|t| t.genre == regie_formats::GenreTravail::Analyser).count(), 1);
}
