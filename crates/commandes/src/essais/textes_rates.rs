//! Un texte dont l'écriture a échoué, disque plein ou appli coupée, ne bloque pas l'annulation de ce qui le précède.
use super::historique::{actions, basculer};
use super::*;
use crate::ecriture::coupure;
use crate::reperes::empreinte;
use regie_formats::CodeErreur;

const TEXTE: &str = "videos/v0/s.txt";

/// Un retour noté, puis ces écritures, toutes dans la même minute.
fn pret(frappes: &[&str]) -> (Banc, Id) {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    fs::write(banc.chemin(TEXTE), "avant").unwrap();
    banc.retour(&id, "plus tôt").unwrap();
    frappes.iter().for_each(|frappe| drop(ecrire(&banc, &id, frappe).unwrap()));
    (banc, id)
}

fn sur_disque(banc: &Banc) -> String {
    fs::read_to_string(banc.chemin(TEXTE)).unwrap()
}

fn ecrire(banc: &Banc, id: &Id, contenu: &str) -> Result<Reponse, Erreur> {
    banc.agir(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/s.txt", "contenu": contenu, "empreinte": empreinte(sur_disque(banc).as_bytes()) }))
}

/// Remonte jusqu'au retour, et rend les textes traversés.
fn tout_annuler(banc: &Banc, id: &Id) -> Vec<String> {
    let mut traverses = Vec::new();
    while !banc.fiche(id).retours.is_empty() {
        basculer(banc, "annuler");
        traverses.push(sur_disque(banc));
    }
    traverses
}

#[test]
fn ce_qui_precede_une_ecriture_ratee_reste_annulable() {
    for frappes in [&[][..], &["a"], &["a", "ab"]] {
        for (rouverte, recommencee) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut ratees = 0;
            for pas in 0..30 {
                let (mut banc, id) = pret(frappes);
                coupure::apres(Some(pas));
                let rendu = ecrire(&banc, &id, "la suite");
                coupure::apres(None);
                if rendu.is_ok() {
                    break;
                }
                ratees += 1;
                if rouverte {
                    banc.relancer();
                }
                assert_eq!(sur_disque(&banc), *frappes.last().unwrap_or(&"avant"), "au pas {pas}");
                if recommencee {
                    ecrire(&banc, &id, "la suite").unwrap();
                }
                assert!(actions(&banc, Some(&id)).iter().all(|a| a.annulable), "au pas {pas}, après {frappes:?}");
                let laisse = sur_disque(&banc);
                let traverses = tout_annuler(&banc, &id);
                assert_eq!(traverses.last().unwrap(), "avant", "au pas {pas}, après {frappes:?}");
                traverses.iter().for_each(|_| drop(basculer(&banc, "retablir")));
                assert_eq!((sur_disque(&banc), banc.fiche(&id).retours.len()), (laisse, 1), "au pas {pas}, après {frappes:?}");
            }
            assert!(ratees >= 3, "trop peu d'écritures ratées : {ratees}");
        }
    }
}

/// L'état d'avant est admis, pas n'importe lequel.
#[test]
fn un_texte_change_ailleurs_apres_une_ecriture_ratee_reste_intact() {
    let (banc, id) = pret(&["a"]);
    // Coupée après la note, avant le texte.
    coupure::apres(Some(3));
    assert!(ecrire(&banc, &id, "la suite").is_err());
    coupure::apres(None);
    fs::write(banc.chemin(TEXTE), "d'un autre programme").unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(sur_disque(&banc), "d'un autre programme");
}

/// Taper puis effacer dans la même minute : « Annuler » défait le geste d'avant, au lieu de ne rien faire.
#[test]
fn un_texte_remis_comme_avant_ne_laisse_rien_a_annuler() {
    let (banc, id) = pret(&["a", "ab", "avant"]);
    assert_eq!(actions(&banc, Some(&id)).len(), 1);
    basculer(&banc, "annuler");
    assert_eq!((sur_disque(&banc), banc.fiche(&id).retours.len()), ("avant".into(), 0));
}

/// Une lettre tapée puis effacée après « Rétablir » : l'action rétablie reste, et le texte d'avant avec elle.
#[test]
fn une_lettre_effacee_apres_retablir_garde_le_texte_d_avant() {
    let (banc, id) = pret(&["après"]);
    basculer(&banc, "annuler");
    basculer(&banc, "retablir");
    for frappe in ["aprèsx", "après"] {
        ecrire(&banc, &id, frappe).unwrap();
    }
    assert_eq!(tout_annuler(&banc, &id), ["avant", "avant"]);
}

/// Remis comme avant, mais l'écriture rate : ce qui est sur le disque reste annulable.
#[test]
fn un_retour_au_depart_rate_garde_son_action() {
    for pas in 0..30 {
        let (banc, id) = pret(&["a"]);
        coupure::apres(Some(pas));
        let rendu = ecrire(&banc, &id, "avant");
        coupure::apres(None);
        if rendu.is_ok() && actions(&banc, Some(&id)).len() == 1 {
            assert!(pas >= 2);
            return;
        }
        assert_eq!(tout_annuler(&banc, &id).last().unwrap(), "avant", "au pas {pas}");
    }
    panic!("l'écriture n'aboutit jamais");
}
