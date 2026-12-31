//! Les polices de l'utilisateur : ce qui entre, ce qui est refusé, ce qui revient.
use super::coupures::couper;
use super::*;
use regie_formats::bornes::{POLICES_MAX, POLICE_OCTETS};
use regie_formats::{CodeErreur, PoliceVue};
use std::fs::File;

const RANGEES: &str = "Regie/Données de Régie/polices";

/// Un début de police, puis de quoi la distinguer d'une autre.
fn police(numero: u8) -> Vec<u8> {
    [b"\0\x01\0\0".as_slice(), &[numero; 60]].concat()
}

impl Banc {
    fn polices(&self) -> Vec<PoliceVue> {
        let Reponse::LirePolices(polices) = self.ok(json!({ "type": "lire_polices" })) else { unreachable!() };
        polices
    }

    fn cles(&self) -> Vec<String> {
        self.polices().into_iter().map(|p| p.cle.to_string()).collect()
    }

    fn demande_police(&self, relatif: &str) -> Value {
        json!({ "type": "ajouter_police", "lieu": self.autoriser(relatif) })
    }

    fn ajouter_police(&self, relatif: &str, contenu: Vec<u8>) -> Result<PoliceVue, Erreur> {
        self.poser(relatif, contenu, 1);
        self.agir(self.demande_police(relatif)).map(|reponse| {
            let Reponse::AjouterPolice(vue) = reponse else { unreachable!() };
            vue
        })
    }

    fn retirer_police(&self, cle: &str) -> Result<Reponse, Erreur> {
        self.agir(json!({ "type": "retirer_police", "cle": cle }))
    }

    fn fichiers_de_police(&self) -> Vec<String> {
        let mut noms: Vec<_> = fs::read_dir(self.chemin(RANGEES)).into_iter().flatten().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        noms.sort();
        noms
    }
}

#[test]
fn ajoutee_elle_se_lit_sous_une_cle_tiree_de_son_nom() {
    let banc = Banc::pret();
    assert_eq!(banc.polices(), []);
    let vue = banc.ajouter_police("choix/Écriture d'Été.TTF", police(1)).unwrap();
    assert_eq!((vue.cle.as_str(), vue.nom.as_str()), ("perso-ecriture-d-ete", "Écriture d'Été"));
    assert_eq!(fs::read(banc.regie.medias.fichier(&vue.adresse).unwrap()).unwrap(), police(1));
    // La même sous un autre nom n'est pas copiée deux fois ; une autre sous le même nom ne la remplace pas.
    assert_eq!(banc.ajouter_police("choix/copie.ttf", police(1)).unwrap(), vue);
    assert_eq!(banc.ajouter_police("ailleurs/Écriture d'Été.ttf", police(2)).unwrap().cle.as_str(), "perso-ecriture-d-ete-2");
    let longue = banc.ajouter_police(&format!("choix/{}.otf", "tres longue ".repeat(9)), [b"OTTO".as_slice(), &[0; 9]].concat()).unwrap();
    let etrangere = banc.ajouter_police("choix/花园.woff2", [b"wOF2".as_slice(), &[0; 9]].concat()).unwrap();
    assert!([&longue, &etrangere].iter().all(|p| p.cle.as_str().starts_with("perso-") && p.cle.as_str().len() > 12));
    let relues = banc.polices();
    assert_eq!((relues.len(), banc.fichiers_de_police().len()), (4, 4));
    assert!(relues.contains(&vue) && relues.contains(&longue) && relues.contains(&etrangere));
}

#[test]
fn retiree_elle_revient_en_annulant_ou_en_la_rajoutant() {
    let banc = Banc::pret();
    let cle = banc.ajouter_police("choix/jardin.ttf", police(1)).unwrap().cle.to_string();
    banc.retirer_police(&cle).unwrap();
    assert_eq!((banc.cles(), banc.fichiers_de_police(), banc.historique()[0].as_str()), (vec![], vec!["jardin.ttf".to_owned()], "Police retirée"));
    assert_eq!(code(banc.retirer_police(&cle)), CodeErreur::Introuvable);
    banc.ok(json!({ "type": "annuler", "action": null }));
    assert_eq!(banc.cles(), std::slice::from_ref(&cle));
    banc.ok(json!({ "type": "retablir", "action": null }));
    // Un montage peut encore nommer celle qui est partie : une autre du même nom ne prend pas sa clé.
    assert_eq!(banc.ajouter_police("ailleurs/jardin.ttf", police(2)).unwrap().cle.as_str(), "perso-jardin-2");
    // Même son fichier parti : sous cette clé, la nouvelle resterait cachée.
    fs::rename(banc.chemin(&format!("{RANGEES}/jardin.ttf")), banc.chemin("choix/serre.ttf")).unwrap();
    assert_eq!(banc.ajouter_police("encore/jardin.ttf", police(3)).unwrap().cle.as_str(), "perso-jardin-3");
    fs::rename(banc.chemin("choix/serre.ttf"), banc.chemin(&format!("{RANGEES}/jardin.ttf"))).unwrap();
    assert_eq!(banc.ajouter_police("choix/serre.ttf", police(1)).unwrap().cle.as_str(), cle);
    assert_eq!((banc.cles(), banc.historique()[0].as_str()), (vec!["perso-jardin-2".to_owned(), "perso-jardin-3".to_owned(), cle], "Police ajoutée"));
}

#[test]
fn ce_qui_n_est_pas_une_police_est_refuse_sans_rien_laisser() {
    let banc = Banc::pret();
    let avant = banc.historique();
    let refus = |relatif: &str, contenu: Vec<u8>| banc.ajouter_police(relatif, contenu).unwrap_err().code;
    assert_eq!(refus("choix/notes.txt", police(1)), CodeErreur::FichierIllisible);
    assert_eq!(refus("choix/image.ttf", b"\x89PNG et la suite".to_vec()), CodeErreur::FichierIllisible);
    assert_eq!(refus("choix/vide.otf", Vec::new()), CodeErreur::FichierIllisible);
    banc.poser("choix/enorme.ttf", police(1), 1);
    File::options().write(true).open(banc.chemin("choix/enorme.ttf")).unwrap().set_len(POLICE_OCTETS + 1).unwrap();
    assert_eq!(code(banc.agir(banc.demande_police("choix/enorme.ttf"))), CodeErreur::FichierIllisible);
    // Un chemin que l'utilisateur n'a pas choisi.
    banc.poser("prive/secret.ttf", police(3), 1);
    assert_eq!(code(banc.agir(json!({ "type": "ajouter_police", "lieu": banc.chemin("prive/secret.ttf") }))), CodeErreur::HorsLimites);
    assert_eq!(code(banc.retirer_police("inter")), CodeErreur::Introuvable);
    assert!(serde_json::from_value::<Action>(json!({ "type": "retirer_police", "cle": "../atelier" })).is_err());
    assert_eq!((banc.polices().len(), banc.fichiers_de_police().len(), banc.historique()), (0, 0, avant));
}

/// Le dossier fait foi, mais n'importe quoi peut y être posé à la main.
#[cfg(unix)]
#[test]
fn un_raccourci_ou_un_intrus_du_dossier_n_est_pas_montre_ni_remplace() {
    let banc = Banc::pret();
    banc.poser("prive/secret.ttf", police(9), 1);
    banc.poser(&format!("{RANGEES}/intrus.ttf"), "pas une police", 1);
    std::os::unix::fs::symlink(banc.chemin("prive/secret.ttf"), banc.chemin(&format!("{RANGEES}/lien.ttf"))).unwrap();
    assert_eq!(banc.polices(), []);
    assert_eq!(banc.ajouter_police("choix/lien.ttf", police(1)).unwrap().cle.as_str(), "perso-lien-2");
    assert_eq!(banc.ajouter_police("choix/intrus.ttf", police(2)).unwrap().cle.as_str(), "perso-intrus-2");
    assert_eq!(fs::read(banc.chemin("prive/secret.ttf")).unwrap(), police(9));
    assert_eq!(fs::read(banc.chemin(&format!("{RANGEES}/intrus.ttf"))).unwrap(), b"pas une police");
}

#[test]
fn au_dela_de_cent_il_faut_en_retirer_une() {
    let banc = Banc::pret();
    for numero in 0..POLICES_MAX {
        banc.poser(&format!("{RANGEES}/p{numero}.ttf"), police(numero as u8), 1);
    }
    let refus = banc.ajouter_police("choix/de-trop.ttf", police(200)).unwrap_err();
    assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::Plein, "Régie garde 100 polices au plus. Retires-en une, puis recommence."));
    banc.retirer_police("perso-p7").unwrap();
    banc.ajouter_police("choix/de-trop.ttf", police(200)).unwrap();
    assert_eq!(banc.polices().len(), POLICES_MAX);
}

#[test]
fn coupe_a_chaque_pas_elle_est_la_entiere_ou_pas_du_tout() {
    let entieres = |banc: &Banc, _| assert!(banc.fichiers_de_police().iter().filter(|nom| nom.ends_with(".ttf")).all(|nom| fs::read(banc.chemin(&format!("{RANGEES}/{nom}"))).unwrap() == police(1)));
    let ajouter = || {
        let banc = Banc::pret();
        banc.poser("choix/jardin.ttf", police(1), 1);
        let demande = banc.demande_police("choix/jardin.ttf");
        (banc, demande)
    };
    couper(ajouter, Banc::cles, entieres);
    let retirer = || {
        let banc = Banc::pret();
        banc.ajouter_police("choix/jardin.ttf", police(1)).unwrap();
        (banc, json!({ "type": "retirer_police", "cle": "perso-jardin" }))
    };
    couper(retirer, Banc::cles, entieres);
}

#[test]
fn elles_suivent_les_sauvegardes_et_le_demenagement() {
    let banc = Banc::pret();
    banc.ajouter_police("choix/jardin.ttf", police(1)).unwrap();
    let copie = banc.dossier_des_sauvegardes().join(banc.sauvegarder());
    let dedans = walkdir::WalkDir::new(copie).into_iter().filter_map(Result::ok).find(|e| e.path().ends_with("polices/jardin.ttf"));
    assert_eq!(fs::read(dedans.unwrap().path()).unwrap(), police(1));
    fs::create_dir_all(banc.chemin("nouveau")).unwrap();
    banc.ok(json!({ "type": "deplacer_atelier", "lieu": banc.autoriser("nouveau") }));
    let vue = banc.polices().remove(0);
    let place = banc.regie.medias.fichier(&vue.adresse).unwrap();
    assert!(place.starts_with(dunce::canonicalize(banc.chemin("nouveau")).unwrap()) && fs::read(place).unwrap() == police(1));
}
