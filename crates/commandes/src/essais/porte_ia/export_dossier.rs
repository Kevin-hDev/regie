//! Une IA choisit le dossier d'un export : elle le désigne comme un `lieu`, sous la même case.
use super::montage_page::porte;
use super::*;
use regie_formats::{DroitIa, EtatTravail};

#[test]
fn son_dossier_d_export_demande_le_droit_de_designer() {
    let porte = porte();
    let video = porte.montee();
    let dossier = tempfile::tempdir().unwrap();
    let demande = json!({ "type": "exporter_montage", "video": video, "nom": "jardin", "taille": "720p", "images_par_s": 30, "qualite": "legere", "format": "wav", "dossier": dossier.path() });

    porte.refuser(&[DroitIa::Dossiers]);
    assert!(porte.une(demande.clone()).is_err());
    assert!(fs::read_dir(dossier.path()).unwrap().next().is_none());

    porte.refuser(&[]);
    let travail: Id = serde_json::from_value(porte.une(demande).unwrap()["id"].clone()).unwrap();
    assert!(matches!(porte.fin(&travail), EtatTravail::Fini { .. }));
    // Elle apprend où est la copie en relisant les travaux.
    let copie = porte.travaux().into_iter().find(|t| t.id == travail).unwrap().copie.unwrap();
    assert_eq!(fs::read(copie.lieu.unwrap()).unwrap()[..4], *b"RIFF");
}
