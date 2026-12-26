//! Après une IA, l'utilisateur retrouve ses textes et ses actions, et « Annuler » défait ce qu'il annonce.
use super::degats::textes_gardes;
use super::ecritures::{ecrire, legende, pret, script};
use super::*;
use crate::auteur::au_nom_de_l_ia;
use crate::ecriture::coupure;
use crate::reperes::empreinte;
use regie_formats::{ActionPassee, Role};

/// Une légende, puis le script : deux récritures ne se suivent pas dans la même minute. Sans passer par la porte, qui en laisse
/// soixante par heure.
fn recrire(porte: &Porte, id: &Id, rangs: std::ops::RangeInclusive<usize>) {
    let _ia = au_nom_de_l_ia();
    for i in rangs {
        porte.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": format!("légende {i}") }));
        taper(porte, id, &format!("ia {i}"));
    }
}

fn taper(porte: &Porte, id: &Id, contenu: &str) {
    let Reponse::LireTexte(lu) = porte.ok(json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" })) else { unreachable!() };
    porte.ok(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": contenu, "empreinte": lu.empreinte }));
}

fn de_la_video(porte: &Porte, id: &Id) -> Vec<ActionPassee> {
    let Reponse::Historique(actions) = porte.ok(json!({ "type": "historique", "video": id })) else { unreachable!() };
    actions
}

/// L'action que l'avis « Une IA : … » propose d'annuler.
fn annoncee(porte: &Porte) -> Id {
    porte.annonces.lock().unwrap().iter().rev().find_map(|e| if let Evenement::ParIa { action, .. } = e { Some(action.clone()) } else { None }).unwrap()
}

/// Jusqu'au texte de l'utilisateur, sans jamais refuser.
fn tout_annuler(porte: &Porte) {
    while script(porte) != "avant" {
        porte.ok(json!({ "type": "annuler", "action": null }));
    }
}

#[test]
fn annuler_une_recriture_rend_celle_d_avant_meme_au_bout_de_trente() {
    for combien in [10, 30] {
        let (porte, id, _) = pret();
        recrire(&porte, &id, 1..=combien);
        porte.lire(legende(&id, "la dernière"));
        porte.lire(ecrire(&porte, &id, "v0/script.txt", "la dernière"));
        porte.ok(json!({ "type": "annuler", "action": annoncee(&porte) }));
        assert_eq!(script(&porte), format!("ia {combien}"));
        assert!(textes_gardes(&porte).contains(&"avant".into()));
        tout_annuler(&porte);
    }
}

#[test]
fn son_ecriture_se_range_apres_les_gestes_de_l_utilisateur() {
    let (porte, id, _) = pret();
    recrire(&porte, &id, 1..=10);
    porte.ok(json!({ "type": "renommer", "video": id, "titre": "Mon titre" }));
    let moment = de_la_video(&porte, &id).remove(0).id;
    porte.lire(ecrire(&porte, &id, "v0/script.txt", "ia 11"));
    porte.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!((script(&porte).as_str(), porte.fiche(&id).titre.as_str()), ("ia 10", "Mon titre"));
    porte.ok(json!({ "type": "retablir", "action": null }));
    porte.ok(json!({ "type": "revenir_a", "video": id, "action": moment }));
    assert_eq!((script(&porte).as_str(), porte.fiche(&id).titre.as_str()), ("ia 10", "Mon titre"));
}

/// Deux récritures qu'un autre programme sépare ne se fondent pas ; les autres, si.
#[test]
fn un_texte_change_ailleurs_entre_deux_recritures_ne_les_laisse_pas_s_entasser() {
    let (porte, id, _) = pret();
    recrire(&porte, &id, 1..=2);
    fs::write(porte.chemin("videos/v0/script.txt"), "d'ailleurs").unwrap();
    recrire(&porte, &id, 3..=30);
    let gardees = textes_gardes(&porte);
    assert!(gardees.contains(&"avant".into()) && gardees.contains(&"d'ailleurs".into()), "{gardees:?}");
}

/// Coupée n'importe où en fondant deux récritures : tout s'annule encore, jusqu'au texte de l'utilisateur.
#[test]
fn coupee_en_fondant_deux_recritures_tout_s_annule_encore() {
    let mut ratees = 0;
    for pas in 0..30 {
        let (porte, id, _) = pret();
        recrire(&porte, &id, 1..=10);
        let empreinte = empreinte(script(&porte).as_bytes());
        coupure::apres(Some(pas));
        let rendu = {
            let _ia = au_nom_de_l_ia();
            porte.agir(json!({ "type": "ecrire_texte", "video": id, "chemin": "v0/script.txt", "contenu": "ia 11", "empreinte": empreinte }))
        };
        coupure::apres(None);
        assert_eq!(script(&porte), if rendu.is_ok() { "ia 11" } else { "ia 10" }, "au pas {pas}");
        tout_annuler(&porte);
        if rendu.is_ok() {
            break;
        }
        ratees += 1;
    }
    // Windows n'a pas de troisième pas par écriture, celui qui rend le nom durable.
    assert!(ratees >= if cfg!(windows) { 4 } else { 5 }, "trop peu de coupures : {ratees}");
}

#[test]
fn ce_que_l_utilisateur_vient_d_annuler_dans_la_video_se_retablit_encore() {
    let (porte, id, _) = pret();
    porte.ok(json!({ "type": "ajouter_retour", "video": id, "instant_s": 3.0, "texte": "Un retour tapé à la main", "point": null }));
    let (sien, nombre) = (de_la_video(&porte, &id).remove(0).id, porte.fiche(&id).retours.len());
    porte.ok(json!({ "type": "annuler", "action": null }));
    porte.lire(legende(&id, "de l'IA"));
    porte.ok(json!({ "type": "annuler", "action": annoncee(&porte) }));
    porte.ok(json!({ "type": "retablir", "action": sien }));
    assert_eq!(porte.fiche(&id).retours.len(), nombre);
}

/// Oubliée comme celle de l'utilisateur, elle laisserait à l'écran un « Annuler » qui échoue, et une écriture que rien ne dit.
#[test]
fn un_texte_qu_elle_remet_comme_avant_se_dit_et_s_annule() {
    let (porte, id, _) = pret();
    porte.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": "tiktok", "texte": "la sienne" }));
    let ecritures: [[Value; 2]; 2] = [
        ["essai", "la sienne"].map(|texte| legende(&id, texte)),
        ["essai", "avant"].map(|contenu| json!({ "type": "ecrire_script", "video": id, "chemin": "v0/script.txt", "contenu": contenu })),
    ];
    for [essai, retour] in ecritures {
        for mut demande in [essai, retour] {
            if demande["type"] == "ecrire_script" {
                demande["empreinte"] = porte.lire(json!({ "type": "lire_texte", "video": id, "chemin": "v0/script.txt" }))["empreinte"].clone();
            }
            porte.annonces.lock().unwrap().clear();
            assert_eq!(porte.lire(demande.clone())["fait"], true, "{demande}");
            annoncee(&porte);
        }
        porte.ok(json!({ "type": "annuler", "action": annoncee(&porte) }));
    }
    assert_eq!((script(&porte).as_str(), porte.fiche(&id).legendes.values().next().unwrap().as_str()), ("essai", "essai"));
}

#[test]
fn son_premier_script_annule_reste_a_ecrire() {
    let banc = Banc::pret();
    let id = banc.poser_fiches(1).remove(0);
    let listes = crate::atelier::lire_fiche_atelier(&banc.chemin("Regie/Données de Régie")).unwrap().listes;
    let (liste, etape) = listes.iter().flat_map(|l| l.etapes.iter().map(move |e| (l, e))).find(|(_, e)| e.exigences.contains(&regie_formats::Exigence::Script)).unwrap();
    banc.ok(json!({ "type": "classer", "videos": [id], "etape": { "type": "en_cours", "liste": liste.id, "etape": etape.id } }));
    let porte = Porte::ouverte(banc);
    let manques = || porte.lire(json!({ "type": "lire_video", "video": id }))["manques"].to_string();
    let avant = manques();
    porte.lire(json!({ "type": "ecrire_script", "video": id, "contenu": "Il était une fois" }));
    let ecrit = manques();
    porte.ok(json!({ "type": "annuler", "action": annoncee(&porte) }));
    assert!(porte.fiche(&id).pieces.contains_key(&Role::Script));
    assert_ne!(ecrit, avant);
    assert_eq!(manques(), avant);
}

/// L'écran le promet : « Elle ne peut pas supprimer quoi que ce soit. »
#[test]
fn elle_ne_vide_ni_texte_ni_reponse() {
    let (porte, id, retour) = pret();
    porte.lire(legende(&id, "une légende"));
    porte.lire(json!({ "type": "repondre_retour", "video": id, "retour": retour, "reponse": "Accéléré", "fait": false }));
    let avant = porte.fiche(&id);
    for vide in ["", " \n\t"] {
        let demandes = [
            legende(&id, vide),
            ecrire(&porte, &id, "v0/script.txt", vide),
            json!({ "type": "repondre_retour", "video": id, "retour": retour, "reponse": vide, "fait": true }),
            json!({ "type": "ecrire_script", "video": id, "contenu": vide }),
        ];
        for demande in demandes {
            let refus = porte.refus(demande.clone());
            assert!(refus.contains("vide"), "{demande} : {refus}");
        }
    }
    assert_eq!((porte.fiche(&id), script(&porte).as_str()), (avant, "avant"));
}
