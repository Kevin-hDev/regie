//! Une prise de voix, du premier morceau au montage. Le micro ne s'ouvre jamais ici : FFmpeg fabrique ce qu'il aurait rendu.
use super::preparer::Atelier;
use super::*;
use crate::essais::historique::actions;
use crate::essais::plateau::{fabriquer, programmes};
use crate::montages::export::statut_de_l_envoi;
use regie_formats::bornes::{ENVOI_OCTETS, PRISE_OCTETS};
use regie_formats::{CodeErreur, EtatTravail, Partie, PriseEnCours, Volume};
use std::fs;

/// Ce que Safari rend : des fragments, sans durée au début.
pub(super) const MICRO: &str = "-f lavfi -i sine=f=300:d=1.5 -c:a aac -movflags frag_keyframe+empty_moov+default_base_moof -f mp4";

impl Atelier {
    pub(super) fn micro(&self, recette: &str) -> Vec<u8> {
        let sortie = self.dossier.path().join("micro");
        fabriquer(&sortie, recette);
        fs::read(sortie).unwrap()
    }

    pub(super) fn commencer_prise(&self) -> Result<PriseEnCours, Erreur> {
        self.scene.banc.agir(json!({ "type": "commencer_prise", "video": self.scene.id })).map(|reponse| {
            let Reponse::CommencerPrise(prise) = reponse else { unreachable!() };
            prise
        })
    }

    pub(super) fn morceau(&self, prise: &str, place: u64, octets: &[u8]) -> u16 {
        statut_de_l_envoi(&self.scene.banc.regie.recevoir_prise(prise, place, octets))
    }

    /// Une prise envoyée en entier, prête à finir.
    pub(super) fn enregistrer(&self, octets: &[u8]) -> Id {
        let prise = self.commencer_prise().unwrap().prise;
        for (rang, morceau) in octets.chunks(4096).enumerate() {
            assert_eq!(self.morceau(prise.as_str(), rang as u64 * 4096, morceau), 204);
        }
        prise
    }

    pub(super) fn finir_prise(&self, prise: &Id, a_s: f64, remplace: Option<&Id>) -> Result<Id, Erreur> {
        self.scene.banc.agir(json!({ "type": "finir_prise", "prise": prise, "video": self.scene.id, "a_s": a_s, "remplace": remplace })).map(|reponse| {
            let Reponse::FinirPrise(travail) = reponse else { unreachable!() };
            travail.id
        })
    }

    fn poser_prise(&self, a_s: f64, remplace: Option<&Id>, recette: &str) {
        let fin = self.scene.banc.fin(&self.finir_prise(&self.enregistrer(&self.micro(recette)), a_s, remplace).unwrap());
        assert!(matches!(fin, EtatTravail::Fini { .. }), "{fin:?}");
        self.attendre_les_copies();
    }

    pub(super) fn abandonner(&self, prise: &Id) -> Result<Reponse, Erreur> {
        self.scene.banc.agir(json!({ "type": "abandonner_prise", "prise": prise }))
    }

    /// Ce qui attend encore dans les données de l'ordinateur.
    pub(super) fn prises(&self) -> usize {
        fs::read_dir(self.scene.banc.chemin("ordi/prises")).map_or(0, Iterator::count)
    }

    pub(super) fn voix(&self) -> Vec<Partie> {
        self.scene.montage().pistes.into_iter().filter(|p| p.sorte == Rayon::Voix).flat_map(|p| p.parties).collect()
    }

    pub(super) fn fichiers_de_voix(&self) -> usize {
        fs::read_dir(self.scene.banc.chemin("Regie/Bibliothèque/Voix")).map_or(0, Iterator::count)
    }
}

#[test]
fn elle_entre_en_voix_et_se_pose_d_un_seul_geste() {
    let atelier = Atelier::neuf(programmes());
    let avant = (atelier.scene.montage(), actions(&atelier.scene.banc, None).len());
    atelier.poser_prise(0.48, None, MICRO);

    let elements = atelier.scene.banc.elements();
    let [element] = elements.values().collect::<Vec<_>>()[..] else { unreachable!("{elements:?}") };
    let mesures = element.mesures.as_ref().unwrap();
    assert_eq!((element.rayon, mesures.codec_son.as_deref()), (Rayon::Voix, Some("pcm_s16le")));
    assert!((mesures.duree_s - 1.5).abs() < 0.1, "{}", mesures.duree_s);
    assert!(element.titre.starts_with("Voix du ") && element.titre.contains(" h "), "{}", element.titre);
    let voix = atelier.voix();
    assert_eq!((voix.len(), voix[0].debut_s, &voix[0].morceau), (1, 0.48, &element.id));
    assert_eq!((atelier.prises(), atelier.fichiers_de_voix(), actions(&atelier.scene.banc, None).len()), (0, 1, avant.1 + 1));

    atelier.scene.banc.ok(json!({ "type": "annuler", "action": null }));
    let apres = atelier.scene.montage();
    assert_eq!((&apres.pistes, &apres.medias, atelier.scene.banc.elements().len()), (&avant.0.pistes, &avant.0.medias, 0));
}

#[test]
fn une_nouvelle_prise_prend_la_place_de_l_ancienne() {
    let atelier = Atelier::neuf(programmes());
    atelier.poser_prise(0.48, None, MICRO);
    let ancienne = atelier.voix().remove(0);
    let piste = atelier.scene.montage().pistes[0].id.clone();
    let regle = avec(serde_json::to_value(&ancienne).unwrap(), json!({ "volume": -6.0, "depart_s": 0.2, "duree_s": 0.5 }));
    atelier.scene.changer("couper", json!([{ "quoi": "poser_son", "piste": piste, "son": regle }])).unwrap();

    atelier.poser_prise(0.24, Some(&ancienne.id), &MICRO.replace("300", "500"));
    let voix = atelier.voix();
    let [nouvelle] = voix.as_slice() else { unreachable!("{voix:?}") };
    assert_ne!(nouvelle.morceau, ancienne.morceau);
    let voulue = Partie { morceau: nouvelle.morceau.clone(), debut_s: 0.24, depart_s: 0.0, duree_s: None, volume: Volume::Constant(-6.0), ..ancienne };
    assert_eq!(nouvelle, &voulue);
    // L'ancienne reste dans la bibliothèque, avec son fichier.
    assert_eq!((atelier.scene.banc.elements().len(), atelier.fichiers_de_voix(), atelier.prises()), (2, 2, 0));
}

#[test]
fn un_morceau_ne_va_qu_a_sa_place_dans_la_bonne_prise() {
    let atelier = Atelier::neuf(programmes());
    let PriseEnCours { prise, adresse } = atelier.commencer_prise().unwrap();
    assert_eq!(adresse, format!("prise/{prise}"));
    let envoyer = |place, octets: &[u8]| atelier.morceau(prise.as_str(), place, octets);
    let recu = || fs::read(atelier.scene.banc.chemin(&format!("ordi/prises/{prise}"))).unwrap();
    assert_eq!((envoyer(0, b"semis"), envoyer(5, b" et pots"), envoyer(0, b"SEMIS"), recu()), (204, 204, 204, b"SEMIS et pots".to_vec()));
    let gros = vec![0; ENVOI_OCTETS + 1];
    for refuse in [envoyer(14, b"x"), envoyer(0, &gros), envoyer(u64::MAX, b"x"), envoyer(PRISE_OCTETS, b"x")] {
        assert_eq!(refuse, 413);
    }
    for inconnue in ["", "..", "../../film", "inconnue", &format!("{prise}/")] {
        assert_eq!(atelier.morceau(inconnue, 0, b"x"), 404, "{inconnue}");
    }
    assert_eq!(recu(), b"SEMIS et pots");
    // Même morceau après morceau, elle ne remplit pas le disque.
    let morceau = vec![0; ENVOI_OCTETS];
    let recus = (0..200).take_while(|rang| envoyer(rang * ENVOI_OCTETS as u64, &morceau) == 204).count();
    assert_eq!(recus as u64, PRISE_OCTETS / ENVOI_OCTETS as u64);
}

#[test]
fn abandonnee_recommencee_ou_appli_fermee_elle_ne_laisse_rien() {
    let mut atelier = Atelier::neuf(programmes());
    let premiere = atelier.enregistrer(b"semis");
    let seconde = atelier.enregistrer(b"pots");
    assert_eq!((atelier.prises(), atelier.morceau(premiere.as_str(), 0, b"x")), (1, 404));
    assert_eq!(atelier.abandonner(&premiere).unwrap_err().code, CodeErreur::Introuvable);
    atelier.abandonner(&seconde).unwrap();
    assert_eq!((atelier.prises(), atelier.abandonner(&seconde).unwrap_err().code), (0, CodeErreur::Introuvable));

    atelier.enregistrer(b"semis");
    atelier.scene.banc.regie.fermer();
    assert_eq!(atelier.prises(), 0);
    // Régie tuée : le fichier est encore là, et part à la réouverture.
    fs::write(atelier.scene.banc.chemin("ordi/prises/perdue"), b"semis").unwrap();
    atelier.scene.banc.relancer();
    assert_eq!((atelier.prises(), atelier.scene.banc.elements().len()), (0, 0));
}

#[test]
fn ce_qui_ne_peut_pas_se_poser_se_refuse_et_la_prise_attend() {
    let atelier = Atelier::neuf(programmes());
    let avant = atelier.scene.montage();
    let prise = atelier.enregistrer(&atelier.micro(MICRO));
    let inconnu = Id::try_from("inconnu".to_owned()).unwrap();
    let code = |rendu: Result<Id, Erreur>| rendu.unwrap_err().code;
    assert_eq!(code(atelier.finir_prise(&prise, -1.0, None)), CodeErreur::DemandeInvalide);
    assert_eq!(code(atelier.finir_prise(&prise, 1e9, None)), CodeErreur::DemandeInvalide);
    assert_eq!(code(atelier.finir_prise(&prise, 0.0, Some(&inconnu))), CodeErreur::Introuvable);
    assert_eq!(code(atelier.finir_prise(&inconnu, 0.0, None)), CodeErreur::Introuvable);
    let ailleurs = atelier.scene.banc.agir(json!({ "type": "finir_prise", "prise": prise, "video": "inconnue", "a_s": 0.0, "remplace": null }));
    assert_eq!(ailleurs.unwrap_err().code, CodeErreur::Introuvable);
    assert_eq!((atelier.prises(), atelier.scene.montage(), atelier.scene.banc.elements().len()), (1, avant.clone(), 0));
    assert!(matches!(atelier.scene.banc.fin(&atelier.finir_prise(&prise, 0.0, None).unwrap()), EtatTravail::Fini { .. }));

    // Rien d'enregistré : il n'y a rien à garder.
    let muette = atelier.commencer_prise().unwrap().prise;
    assert_eq!((code(atelier.finir_prise(&muette, 0.0, None)), atelier.prises()), (CodeErreur::DemandeInvalide, 0));
}
