//! Critère 10. Des fiches écrites par quelqu'un d'autre : elles ne mènent nulle part ailleurs que dans leur dossier.
use super::collection::son;
use super::*;
use regie_formats::{Alerte, Cible, CodeErreur};

fn pret() -> (Banc, Id) {
    let banc = Banc::sans_source();
    let id = banc.musique(1);
    banc.poser("achats/a.pdf", "un", 1);
    banc.preuves(&id, &["achats/a.pdf"]).unwrap();
    (banc, id)
}

fn montrer(banc: &Banc, id: &Id) -> Result<PathBuf, Erreur> {
    banc.regie.montrable(&Cible::Element { element: id.clone() })
}

#[test]
fn un_fichier_qui_designe_ailleurs_n_est_ni_montre_ni_lu() {
    let secret = "le secret";
    for ailleurs in ["../../../secret.wav", "..", ".", "", "/etc/hosts", "preuves/x", "..\\secret.wav", "C:secret.wav", "\0"] {
        let (mut banc, id) = pret();
        fs::write(banc.chemin("secret.wav"), secret).unwrap();
        banc.forger(&id, |e| (e.fichier, e.octets) = (ailleurs.into(), secret.len() as u64));
        banc.relancer();
        let vu = banc.element(&id).vu;
        assert!(vu.adresse.is_none() && vu.alertes.contains(&Alerte::FichierAbsent), "{ailleurs:?}");
        assert!(montrer(&banc, &id).is_err(), "{ailleurs:?}");
        // L'ajouter encore ne pose rien dehors.
        let avant = fs::read(banc.chemin("secret.wav")).unwrap();
        let _refuse_ou_non = banc.tenter_elements("musique", &["sons/air 1.wav"]);
        assert!(fs::read(banc.chemin("secret.wav")).unwrap() == avant && !banc.chemin("Regie/secret.wav").exists());

        let (mut banc, id) = pret();
        fs::write(banc.chemin("secret.wav"), secret).unwrap();
        banc.forger(&id, |e| (e.preuves[0].fichier, e.preuves[0].octets) = (ailleurs.into(), secret.len() as u64));
        banc.relancer();
        let detail = banc.element(&id);
        let preuve = detail.element.preuves[0].id.clone();
        assert_eq!(detail.preuves_abimees, std::slice::from_ref(&preuve), "{ailleurs:?}");
        assert!(banc.regie.montrable(&Cible::Preuve { element: id.clone(), preuve }).is_err());
        fs::create_dir(banc.chemin("Envois")).unwrap();
        let lieu = banc.autoriser("Envois");
        banc.ok(json!({ "type": "exporter_preuves", "element": id, "lieu": lieu }));
        let zip = fs::read(banc.chemin("Envois/Preuves - air 1.zip")).unwrap();
        assert!(!zip.windows(secret.len()).any(|m| m == secret.as_bytes()), "{ailleurs:?}");
        // Ajoutée à nouveau, elle reprend sa vraie place.
        banc.preuves(&id, &["achats/a.pdf"]).unwrap();
        let reparee = &banc.elements()[&id].preuves;
        assert!(reparee.len() == 1 && reparee[0].fichier.ends_with(".pdf"), "{reparee:?}");
    }
}

/// Dans son propre dossier aussi : sa preuve n'est pas son fichier, et le fichier n'est pas une preuve.
#[test]
fn une_preuve_ne_passe_pas_pour_le_fichier() {
    let (mut banc, id) = pret();
    let preuve = banc.elements()[&id].preuves[0].fichier.clone();
    banc.forger(&id, |e| (e.fichier, e.octets) = (format!("preuves/{preuve}"), 2));
    banc.relancer();
    assert!(banc.element(&id).vu.alertes.contains(&Alerte::FichierAbsent) && montrer(&banc, &id).is_err());
    let _refuse_ou_non = banc.tenter_elements("musique", &["sons/air 1.wav"]);
    assert_eq!(fs::read(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}/preuves/{preuve}"))).unwrap(), b"un");
}

#[cfg(unix)]
#[test]
fn un_lien_a_la_place_d_un_dossier_ou_d_un_fichier_ne_mene_nulle_part() {
    use std::os::unix::fs::symlink;
    for (morceau, au_fichier) in [("Bibliothèque", true), ("Bibliothèque/Musiques", true), ("Bibliothèque/Musiques/air 1.wav", true), ("{id}", false), ("{id}/preuves", false)] {
        let (banc, id) = pret();
        let morceau = &morceau.replace("{id}", &format!("Données de Régie/bibliotheque/{id}"));
        let place = banc.chemin("Regie").join(morceau);
        fs::rename(&place, banc.chemin("dehors")).unwrap();
        symlink(banc.chemin("dehors"), &place).unwrap();
        let avant = banc.photo("dehors");
        let detail = banc.element(&id);
        assert_eq!((detail.vu.adresse.is_none(), detail.preuves_abimees.len()), (au_fichier, usize::from(!au_fichier)), "{morceau}");
        assert_eq!(montrer(&banc, &id).is_err(), au_fichier);
        banc.poser("achats/b.pdf", "deux", 1);
        assert_eq!(banc.preuves(&id, &["achats/b.pdf"]).is_err(), !au_fichier, "{morceau}");
        let _refuse_ou_non = banc.tenter_elements("musique", &["sons/air 1.wav"]);
        assert!(banc.photo("dehors") == avant, "écrit dehors par {morceau}");
    }
}

#[test]
fn vingt_cinq_preuves_et_la_fiche_est_signalee_sans_etre_ecrasee() {
    let (mut banc, id) = pret();
    banc.forger(&id, |e| e.preuves = vec![e.preuves[0].clone(); 25]);
    let fiche = fs::read(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}.json"))).unwrap();
    banc.relancer();
    let Reponse::Demarrage(demarrage) = banc.ok(json!({ "type": "demarrage" })) else { unreachable!() };
    assert_eq!(demarrage.illisibles, [format!("{id}.json")]);
    assert!(banc.bibliotheque().is_empty());
    // Le même fichier revient : sa fiche illisible n'est pas remplacée, et rien n'est effacé.
    let ajout = banc.tenter_elements("musique", &["sons/air 1.wav"]);
    assert_eq!(ajout.unwrap_err().code, CodeErreur::FichierIllisible);
    assert_eq!(fs::read(banc.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}.json"))).unwrap(), fiche);
    assert_eq!(banc.ranges().len(), 2);
}

/// L'identifiant ne désigne plus le fichier : on ne sait pas de quoi parle cette fiche.
#[test]
fn une_empreinte_qui_n_est_pas_celle_de_l_identifiant_ne_montre_rien() {
    let (mut banc, id) = pret();
    for empreinte in ["b".repeat(64), String::new(), "../../../../secret".into(), "é".repeat(30)] {
        banc.forger(&id, |e| e.empreinte = empreinte.clone());
        banc.relancer();
        let vu = banc.element(&id).vu;
        assert!(vu.adresse.is_none() && vu.alertes.contains(&Alerte::FichierAbsent) && montrer(&banc, &id).is_err(), "{empreinte}");
    }
    assert!(fs::read(banc.chemin("Regie/Bibliothèque/Musiques/air 1.wav")).unwrap() == son(1));
}
