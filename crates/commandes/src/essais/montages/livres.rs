//! Les bruitages livrés avec Régie : leur liste, et ce que devient celui qu'on pose dans un montage.
use super::preparer::Atelier;
use super::*;
use crate::essais::historique::actions;
use crate::essais::plateau::programmes;
use crate::montages::livre::poser_sur_place;
use regie_formats::{BruitageLivre, CodeErreur, Licence, Partie};
use std::collections::BTreeSet;

impl Banc {
    fn livres(&self) -> Vec<BruitageLivre> {
        let Reponse::LireBruitagesLivres(livres) = self.ok(json!({ "type": "lire_bruitages_livres" })) else { unreachable!() };
        livres
    }
}

impl Atelier {
    fn bruitages(&self) -> Vec<Partie> {
        self.scene.montage().pistes.into_iter().filter(|p| p.sorte == Rayon::Bruitage).flat_map(|p| p.parties).collect()
    }

    fn fichiers_de_bruitage(&self) -> usize {
        fs::read_dir(self.scene.banc.chemin("Regie/Bibliothèque/Bruitages")).map_or(0, Iterator::count)
    }
}

fn livre(cle: &str) -> Value {
    json!({ "type": "livre", "cle": cle })
}

#[test]
fn chacun_a_sa_cle_son_nom_et_un_fichier_qui_se_lit_ranges_par_famille() {
    let banc = Banc::nu();
    let livres = banc.livres();
    let lus: BTreeSet<Vec<u8>> = livres.iter().map(|livre| fs::read(banc.regie.medias.fichier(&livre.adresse).unwrap()).unwrap()).collect();
    assert!(lus.iter().all(|octets| octets.starts_with(b"ID3") || octets[0] == 0xff));
    let uniques = |lire: fn(&BruitageLivre) -> &String| livres.iter().map(lire).collect::<BTreeSet<_>>().len();
    assert_eq!([livres.len(), lus.len(), uniques(|l| &l.cle), uniques(|l| &l.nom)], [32; 4]);
    assert!(livres.iter().all(|livre| Id::try_from(livre.cle.clone()).is_ok()));
    let mut familles: Vec<&str> = livres.iter().map(|livre| livre.famille.as_str()).collect();
    familles.dedup();
    assert_eq!(familles, ["Passages", "Interface", "Impacts", "Réussite", "Erreur", "Cloches", "Clavier", "Batterie"]);
    // Redemandés, ils ne se récrivent pas : leurs adresses ouvrent toujours.
    assert_eq!(banc.livres(), livres);
}

#[test]
fn pose_il_entre_dans_la_bibliotheque_une_seule_fois() {
    let atelier = Atelier::neuf(programmes());
    let avant = (atelier.scene.montage(), actions(&atelier.scene.banc, None).len());
    atelier.entrer(json!([livre("rembobinage")]), false, Some(0.48), None);
    let elements = atelier.scene.banc.elements();
    let element = elements.values().next().unwrap();
    assert_eq!((element.rayon, element.titre.as_str(), element.auteur.as_str()), (Rayon::Bruitage, "Rembobinage", "Rafael Tavares Juliani"));
    assert_eq!((element.lien.as_str(), element.fichier.as_str()), ("https://commons.wikimedia.org/wiki/File:Retrocedendo.ogg", "Rembobinage.mp3"));
    assert_eq!(element.licence.as_ref().map(|l| l.licence), Some(Licence::Cc0));
    let mesuree = element.mesures.as_ref().unwrap().duree_s;
    let annoncee = atelier.scene.banc.livres().into_iter().find(|l| l.cle == "rembobinage").unwrap().duree_s;
    assert!((mesuree - annoncee).abs() < 0.1, "{mesuree} {annoncee}");
    assert_eq!(atelier.bruitages().iter().map(|s| s.debut_s).collect::<Vec<_>>(), [0.48]);
    // Le son et sa fiche ne font qu'un geste.
    assert_eq!(actions(&atelier.scene.banc, None).len(), avant.1 + 1);

    atelier.entrer(json!([livre("rembobinage")]), false, Some(0.96), None);
    assert_eq!((atelier.scene.banc.elements(), atelier.bruitages().len(), atelier.fichiers_de_bruitage()), (elements, 2, 1));
    for _ in 0..2 {
        atelier.scene.banc.ok(json!({ "type": "annuler", "action": null }));
    }
    assert_eq!((atelier.scene.montage().pistes, atelier.scene.banc.elements().len()), (avant.0.pistes, 0));
}

#[test]
fn inconnu_sans_place_ou_a_plusieurs_il_est_refuse() {
    let atelier = Atelier::neuf(programmes());
    let demande = |ajouts: Value, a_s: Option<f64>| json!({ "type": "ajouter_au_montage", "video": atelier.scene.id, "ajouts": ajouts, "copier": false, "a_s": a_s, "remplace": null });
    let refuser = |ajouts, a_s, code, phrase| atelier.scene.refuse(demande(ajouts, a_s), code, phrase);
    refuser(json!([livre("tondeuse")]), Some(0.0), CodeErreur::Introuvable, "Ce bruitage n'est pas livré avec cette version de Régie. Choisis-en un autre.");
    refuser(json!([livre("bip")]), None, CodeErreur::DemandeInvalide, "Un son de la bibliothèque se pose à un instant : glisse-le sur les pistes.");
    refuser(json!([livre("bip"), livre("clic")]), Some(0.0), CodeErreur::DemandeInvalide, "Les bruitages de Régie se posent un par un. Glisse-en un seul sur les pistes.");
    // Une clé ne peut pas être un chemin.
    assert!(serde_json::from_value::<Action>(demande(json!([livre("../bip")]), Some(0.0))).is_err());
}

/// Le bruitage est posé avec sa fiche et son fichier, ou rien n'a bougé.
#[test]
fn coupe_a_chaque_pas_rien_n_est_a_moitie_fait() {
    let mut atelier = Atelier::neuf(programmes());
    let poser = |atelier: &Atelier, cle: Id| poser_sur_place(&atelier.scene.banc.regie, &atelier.scene.id, &cle, 0.5);
    atelier.couper_partout(|_| Id::try_from("clic".to_owned()).unwrap(), poser, |atelier| [atelier.bruitages().len(), atelier.scene.banc.elements().len(), atelier.fichiers_de_bruitage()]);
}
