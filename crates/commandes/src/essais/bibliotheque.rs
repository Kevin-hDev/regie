//! Les fiches de la bibliothèque passent par la même porte que celles des vidéos : fusion, annulation, historique.
use super::historique::{actions, basculer};
use super::*;
use crate::bibliotheque::{chemin, lire};
use regie_formats::{CodeErreur, Element, Evenement, Preuve, Rayon, Reclamation, VERSION_ELEMENT};

pub(super) fn element(id: &str) -> Element {
    Element {
        version: VERSION_ELEMENT, id: Id::try_from(id.to_owned()).unwrap(), revision: 0, rayon: Rayon::Musique, titre: "Un morceau".into(), auteur: String::new(), lien: String::new(),
        fichier: "morceau.mp3".into(), empreinte: id.into(), octets: 10, mesures: None, licence: None, credit: String::new(), etiquettes: Default::default(), content_id: Default::default(),
        preuves: Vec::new(), reclamations: Vec::new(), cree_le: maintenant(), modifie_le: maintenant(),
    }
}

/// `changer` porte sur ce que l'appli a en mémoire, comme une vraie action.
pub(super) fn changer(banc: &Banc, id: &str, changer: impl FnOnce(&mut Element)) -> Result<Option<Id>, Erreur> {
    let mut etat = banc.regie.etat().unwrap();
    let atelier = etat.atelier(&banc.regie.lieux.donnees).unwrap();
    let mut voulu = atelier.elements.par_id.values().find(|e| e.id.as_str() == id).cloned().unwrap_or_else(|| element(id));
    changer(&mut voulu);
    inscrire(atelier, Entree::nouvelle("Élément changé", None, Vec::new()), vec![Changement::Element(voulu.id.clone(), Some(Box::new(voulu)))])
}

fn sur_disque(banc: &Banc, id: &str) -> Element {
    lire(&banc.chemin("Regie/Données de Régie"), &Id::try_from(id.to_owned()).unwrap()).unwrap().unwrap()
}

/// L'autre ordinateur : le fichier réécrit sans passer par cette appli.
fn ailleurs(banc: &Banc, id: &str, changer: impl FnOnce(&mut Element)) {
    let mut element = sur_disque(banc, id);
    changer(&mut element);
    element.revision += 1;
    fs::write(banc.chemin("Regie/Données de Régie").join(chemin(&element.id)), serde_json::to_vec(&element).unwrap()).unwrap();
}

fn preuve(id: &str) -> Preuve {
    Preuve { id: Id::try_from(id.to_owned()).unwrap(), nom: "Capture".into(), fichier: format!("{id}.pdf"), empreinte: "b".repeat(64), octets: 5, ajoutee_le: maintenant() }
}

fn reclamation(id: &str) -> Reclamation {
    Reclamation { id: Id::try_from(id.to_owned()).unwrap(), texte: "Réclamée".into(), video: None, reseau: None, reglee: false, cree_le: maintenant() }
}

/// Critère 10.
#[test]
fn deux_ordinateurs_changent_le_meme_element() {
    let banc = Banc::pret();
    changer(&banc, "son", |_| {}).unwrap();
    // Autre chose : réuni.
    ailleurs(&banc, "son", |e| e.preuves.push(preuve("la-bas")));
    changer(&banc, "son", |e| e.auteur = "Quelqu'un".into()).unwrap();
    let uni = sur_disque(&banc, "son");
    assert_eq!((uni.auteur.as_str(), uni.preuves.len(), uni.revision), ("Quelqu'un", 1, 3));
    // Une preuve, une réclamation de chaque côté : les deux y sont.
    ailleurs(&banc, "son", |e| (e.preuves.push(preuve("encore")), e.reclamations.push(reclamation("la-bas"))).0);
    changer(&banc, "son", |e| (e.preuves.push(preuve("ici")), e.reclamations.push(reclamation("ici"))).0).unwrap();
    let uni = sur_disque(&banc, "son");
    assert_eq!((uni.preuves.len(), uni.reclamations.len()), (3, 2));
    // La même chose : refusé, et ce qui est sur le disque reste.
    ailleurs(&banc, "son", |e| e.titre = "Là-bas".into());
    assert_eq!(changer(&banc, "son", |e| e.titre = "Ici".into()).unwrap_err().code, CodeErreur::ChangeAilleurs);
    assert_eq!(sur_disque(&banc, "son").titre, "Là-bas");
    // Prévenu, l'utilisateur recommence sur ce qu'il voit maintenant.
    changer(&banc, "son", |e| e.titre = "Ici".into()).unwrap();
    assert_eq!(sur_disque(&banc, "son").titre, "Ici");
}

/// Une étiquette n'a pas d'identifiant : deux ajouts en même temps ne se réunissent pas, le second est refusé proprement.
#[test]
fn deux_etiquettes_ajoutees_en_meme_temps_se_refusent_sans_rien_perdre() {
    let banc = Banc::pret();
    changer(&banc, "son", |_| {}).unwrap();
    let ajouter = |texte: &'static str| move |e: &mut Element| assert!(e.etiquettes.insert(texte.into()));
    ailleurs(&banc, "son", ajouter("calme"));
    assert_eq!(changer(&banc, "son", ajouter("piano")).unwrap_err().code, CodeErreur::ChangeAilleurs);
    assert_eq!(sur_disque(&banc, "son").etiquettes.into_iter().collect::<Vec<_>>(), ["calme"]);
    changer(&banc, "son", ajouter("piano")).unwrap();
    assert_eq!(sur_disque(&banc, "son").etiquettes.into_iter().collect::<Vec<_>>(), ["calme", "piano"]);
}

#[test]
fn un_element_s_annule_et_se_retablit_dans_l_historique_commun() {
    let mut banc = Banc::pret();
    changer(&banc, "son", |_| {}).unwrap();
    changer(&banc, "son", |e| e.titre = "Neuf".into()).unwrap();
    assert!(actions(&banc, None).iter().all(|a| a.video.is_none() && banc.chemin(&format!("Regie/Données de Régie/historique/{}.json", a.id)).is_file()));
    let annonces = banc.ecouter();
    basculer(&banc, "annuler");
    assert_eq!(sur_disque(&banc, "son").titre, "Un morceau");
    assert!(annonces.try_iter().any(|a| a == Evenement::Bibliotheque));
    basculer(&banc, "annuler");
    assert!(!banc.chemin("Regie/Données de Régie/bibliotheque/son.json").exists());
    banc.relancer();
    basculer(&banc, "retablir");
    basculer(&banc, "retablir");
    assert_eq!(sur_disque(&banc, "son").titre, "Neuf");
    ailleurs(&banc, "son", |e| e.credit = "Musique : quelqu'un".into());
    assert_eq!(code(banc.agir(json!({ "type": "annuler", "action": null }))), CodeErreur::ChangeAilleurs);
    assert_eq!(sur_disque(&banc, "son").titre, "Neuf");
}

#[test]
fn les_fiches_illisibles_et_les_copies_en_conflit_sont_signalees_avec_celles_des_videos() {
    let mut banc = Banc::pret();
    changer(&banc, "son", |_| {}).unwrap();
    let texte = fs::read_to_string(banc.chemin("Regie/Données de Régie/bibliotheque/son.json")).unwrap();
    banc.poser("Regie/Données de Régie/bibliotheque/casse.json", "{", 1);
    banc.poser("Regie/Données de Régie/bibliotheque/son (copie en conflit).json", &texte, 1);
    // Sous un autre identifiant que le sien : une copie, pas un second élément.
    banc.poser("Regie/Données de Régie/bibliotheque/double.json", &texte, 1);
    banc.poser("Regie/Données de Régie/fiches/cassee.json", "{", 1);
    banc.relancer();
    let mut vues = banc.demarrage();
    vues.conflits.sort();
    assert_eq!((vues.illisibles, vues.conflits), (vec!["cassee.json".to_owned(), "casse.json".into()], vec!["double.json".to_owned(), "son (copie en conflit).json".into()]));
    // Illisible, elle ne s'écrase pas.
    assert_eq!(changer(&banc, "casse", |_| {}).unwrap_err().code, CodeErreur::FichierIllisible);
    assert_eq!(fs::read_to_string(banc.chemin("Regie/Données de Régie/bibliotheque/casse.json")).unwrap(), "{");
}
