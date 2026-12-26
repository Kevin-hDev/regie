//! Les preuves : copiées telles quelles, relues à l'ouverture de la fiche, réparées par un nouvel ajout.
use super::collection::son;
use super::fabrique::vieillir;
use super::historique::basculer;
use super::*;
use crate::ecriture::coupure;
use regie_formats::{Cible, CodeErreur, Preuve};

fn preuves(banc: &Banc, id: &Id) -> Vec<Preuve> {
    banc.elements().remove(id).unwrap().preuves
}

fn place(banc: &Banc, id: &Id, preuve: &Preuve) -> PathBuf {
    banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}/preuves/{}", preuve.fichier))
}

/// Critère 8.
#[test]
fn une_preuve_changee_d_un_octet_est_abimee_et_remise_elle_ne_l_est_plus() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/Facture été.PDF", "%PDF la facture", 1);
    banc.preuves(&id, &["achats/Facture été.PDF"]).unwrap();
    let preuve = preuves(&banc, &id).remove(0);
    assert!(preuve.nom == "Facture été.PDF" && preuve.fichier == format!("{}.pdf", &preuve.empreinte[..40]) && preuve.octets == 15);
    assert!(banc.element(&id).preuves_abimees.is_empty());
    let place = place(&banc, &id, &preuve);
    for (contenu, abimee) in [("%PDF la Facture", true), ("%PDF la facture", false), ("", true), ("%PDF la facture", false)] {
        fs::write(&place, contenu).unwrap();
        assert_eq!(!banc.element(&id).preuves_abimees.is_empty(), abimee, "{contenu}");
    }
    fs::remove_file(&place).unwrap();
    assert_eq!(banc.element(&id).preuves_abimees, std::slice::from_ref(&preuve.id));
    // L'ajouter encore la répare, sans rien à annuler.
    let recu = banc.ecouter();
    assert_eq!(banc.preuves(&id, &["achats/Facture été.PDF"]).unwrap(), None);
    assert!(recu.try_iter().any(|e| matches!(e, regie_formats::Evenement::Bibliotheque)));
    assert!(banc.element(&id).preuves_abimees.is_empty() && preuves(&banc, &id) == [preuve]);
}

#[test]
fn relue_une_fois_elle_ne_l_est_plus_tant_qu_elle_ne_bouge_pas() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "facture", 1);
    banc.preuves(&id, &["achats/a.pdf"]).unwrap();
    let lectures = || {
        let recu = banc.ecouter();
        banc.element(&id);
        recu.try_iter().count()
    };
    assert!(lectures() > 0);
    assert_eq!(lectures(), 0);
    vieillir(&place(&banc, &id, &preuves(&banc, &id)[0]), 5);
    assert!(lectures() > 0);
}

#[test]
fn la_meme_preuve_deux_fois_n_en_fait_qu_une_et_tout_s_annule() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    for (nom, contenu) in [("a.pdf", "un"), ("copie de a.pdf", "un"), ("accord.eml", "deux"), ("sans extension", "trois")] {
        banc.poser(&format!("achats/{nom}"), contenu, 1);
    }
    banc.preuves(&id, &["achats/a.pdf", "achats/copie de a.pdf", "achats/accord.eml", "achats/sans extension"]).unwrap();
    assert_eq!((preuves(&banc, &id).len(), banc.historique()[0].as_str()), (3, "3 preuves ajoutées"));
    assert_eq!(banc.preuves(&id, &["achats/copie de a.pdf"]).unwrap(), None);
    let toutes = preuves(&banc, &id);
    banc.geste(json!({ "type": "retirer_preuve", "element": id, "preuve": toutes[0].id })).unwrap();
    assert_eq!((preuves(&banc, &id).len(), banc.historique()[0].as_str()), (2, "Preuve retirée"));
    basculer(&banc, "annuler");
    assert!(preuves(&banc, &id) == toutes && banc.element(&id).preuves_abimees.is_empty());
    let montrer = |preuve: &str| banc.regie.montrable(&Cible::Preuve { element: id.clone(), preuve: Id::try_from(preuve.to_owned()).unwrap() });
    assert_eq!(montrer(toutes[0].id.as_str()).unwrap(), dunce::canonicalize(place(&banc, &id, &toutes[0])).unwrap());
    assert_eq!(montrer("ailleurs").unwrap_err().code, CodeErreur::Introuvable);
}

/// La réponse ne sait pas dire laquelle est refusée : aucune n'entre.
#[test]
fn une_seule_mauvaise_preuve_et_aucune_n_entre() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/bonne.pdf", "bonne", 1);
    banc.poser("achats/vide.pdf", "", 1);
    banc.poser("achats/lourde.pdf", "", 1);
    fs::File::options().write(true).open(banc.chemin("achats/lourde.pdf")).unwrap().set_len(50 * 1024 * 1024 + 1).unwrap();
    fs::create_dir(banc.chemin("achats/dossier")).unwrap();
    let avant = banc.photo("Regie");
    for (mauvaise, phrase) in [("achats/vide.pdf", "vide"), ("achats/lourde.pdf", "50 Mo"), ("achats/dossier", "dossier")] {
        assert!(banc.preuves(&id, &[mauvaise]).unwrap_err().message.contains(phrase));
        assert!(banc.preuves(&id, &["achats/bonne.pdf", mauvaise]).unwrap_err().message.starts_with("Aucune preuve n'a été ajoutée"));
    }
    assert!(banc.photo("Regie") == avant);
    let noms: Vec<String> = (0..21).map(|n| format!("achats/{n}.txt")).collect();
    noms.iter().enumerate().for_each(|(n, nom)| banc.poser(nom, format!("preuve {n}"), 1));
    let noms: Vec<&str> = noms.iter().map(String::as_str).collect();
    let trop = banc.preuves(&id, &noms).unwrap_err();
    assert!(trop.code == CodeErreur::Plein && preuves(&banc, &id).is_empty() && banc.ranges().len() == 1, "{:?}", banc.ranges());
    banc.preuves(&id, &noms[..20]).unwrap();
    assert_eq!(banc.preuves(&id, &noms[20..]).unwrap_err().code, CodeErreur::Plein);
}

#[test]
fn coupee_n_importe_ou_aucune_preuve_n_est_a_moitie_la() {
    for pas in 0..60 {
        let mut banc = Banc::sans_source();
        let id = banc.musique(1);
        banc.poser("achats/a.pdf", "un", 1);
        banc.poser("achats/b.pdf", "deux", 1);
        coupure::apres(Some(pas));
        let resultat = banc.preuves(&id, &["achats/a.pdf", "achats/b.pdf"]);
        coupure::apres(None);
        banc.relancer();
        let detail = banc.element(&id);
        assert!([0, 2].contains(&detail.element.preuves.len()) && detail.preuves_abimees.is_empty(), "au pas {pas}");
        assert_eq!(banc.ranges().len(), 1 + detail.element.preuves.len(), "reste au pas {pas} : {:?}", banc.ranges());
        if resultat.is_ok() {
            assert!(pas > 5);
            return;
        }
    }
    unreachable!("l'ajout ne passe jamais")
}

/// Son fichier à lui a disparu, mais pas ses preuves : elles ne sont pas touchées quand il revient.
#[test]
fn remettre_le_fichier_d_un_element_garde_ses_preuves() {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "un", 1);
    banc.preuves(&id, &["achats/a.pdf"]).unwrap();
    fs::remove_file(banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav")).unwrap();
    assert_eq!(banc.ajouter_elements("musique", &["sons/air 1.wav"]).deja_la, std::slice::from_ref(&id));
    assert!(banc.element(&id).preuves_abimees.is_empty() && fs::read(banc.regie.montrable(&Cible::Element { element: id }).unwrap()).unwrap() == son(1));
}
