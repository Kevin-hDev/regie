//! La bibliothèque de l'exemple. Ses auteurs sont inventés, et ses fichiers sortent de `verifs/fabriquer-exemple.mjs`.
use super::place::{Place, Pose};
use crate::atelier::Atelier;
use crate::atelier::rayons;
use crate::bibliotheque::identifiant;
use crate::ecriture::ecrire_du_lot;
use crate::erreurs::disque;
use crate::historique::{inscrire, Changement, Entree};
use crate::horloge::maintenant;
use crate::reperes::empreinte;
use regie_langues::dit;
use regie_formats::{Element, Erreur, Licence, LicenceNotee, Mesures, Rayon, VersionCc, VERSION_ELEMENT};

struct Morceau {
    rayon: Rayon,
    titre: fn() -> &'static str,
    auteur: &'static str,
    lien: &'static str,
    /// `None` : à l'utilisateur de la compléter.
    licence: Option<Licence>,
    nom: &'static str,
    octets: &'static [u8],
    duree_s: f64,
    /// `None` : un son.
    taille: Option<(u32, u32)>,
}

const MORCEAUX: [Morceau; 3] = [
    Morceau {
        rayon: Rayon::Musique, titre: || dit!("Matin au balcon"), auteur: "", lien: "", licence: Some(Licence::CreeeParMoi),
        nom: "Matin au balcon.m4a", octets: include_bytes!("../../../../exemple/bibliotheque/matin-au-balcon.m4a"), duree_s: 9.0, taille: None,
    },
    Morceau {
        rayon: Rayon::Bruitage, titre: || dit!("Goutte après goutte"), auteur: "Les Arrosoirs", lien: "https://example.com/goutte-apres-goutte", licence: Some(Licence::CcBy),
        nom: "goutte-apres-goutte.m4a", octets: include_bytes!("../../../../exemple/bibliotheque/goutte-apres-goutte.m4a"), duree_s: 4.0, taille: None,
    },
    Morceau {
        rayon: Rayon::Image, titre: || dit!("L'arrosoir jaune"), auteur: "", lien: "", licence: None,
        nom: "arrosoir-jaune.jpg", octets: include_bytes!("../../../../exemple/bibliotheque/arrosoir-jaune.jpg"), duree_s: 0.04, taille: Some((540, 960)),
    },
];

impl Morceau {
    fn element(&self) -> Result<Element, Erreur> {
        let (empreinte, le, image) = (empreinte(self.octets), maintenant(), self.taille.is_some());
        let codec = |nom: &str, voulu: bool| voulu.then(|| nom.to_owned());
        Ok(Element {
            version: VERSION_ELEMENT, id: identifiant(&empreinte)?, revision: 0, rayon: self.rayon, titre: (self.titre)().into(), auteur: self.auteur.into(), lien: self.lien.into(),
            fichier: self.nom.into(), empreinte, octets: self.octets.len() as u64,
            mesures: Some(Mesures { duree_s: self.duree_s, largeur: self.taille.map(|t| t.0), hauteur: self.taille.map(|t| t.1), images_par_s: image.then_some(25.0), codec_video: codec("mjpeg", image), codec_son: codec("aac", !image) }),
            licence: self.licence.map(|licence| LicenceNotee { licence, version_cc: VersionCc::Quatre, precision: String::new(), fin: None }),
            credit: String::new(), etiquettes: Default::default(), content_id: Default::default(), preuves: Vec::new(), reclamations: Vec::new(), cree_le: le.clone(), modifie_le: le,
        })
    }
}

fn place_de(element: &Element) -> String {
    rayons(element.rayon).take(1).chain([element.fichier.clone()]).collect::<Vec<_>>().join("/")
}

/// Pour la marque : le seul contenu de l'atelier de l'exemple que Régie n'y reconnaîtrait pas à son nom.
pub(super) fn poses(atelier: &str) -> Result<Vec<(String, Pose)>, Erreur> {
    let pose = |m: &Morceau| m.element().map(|e| (format!("{atelier}/{}", place_de(&e)), Pose { octets: e.octets, empreinte: e.empreinte }));
    MORCEAUX.iter().map(pose).collect()
}

/// L'atelier est déjà là : on ne l'ouvre pas dans un dossier où il y a quelque chose.
pub(super) fn poser(place: &Place) -> Result<(), Erreur> {
    for morceau in &MORCEAUX {
        let element = morceau.element()?;
        ecrire_du_lot(&place.atelier.join(place_de(&element)), morceau.octets).map_err(disque)?;
    }
    Ok(())
}

pub(super) fn remplir(atelier: &mut Atelier) -> Result<(), Erreur> {
    let elements = MORCEAUX.iter().map(|m| m.element().map(|e| Changement::Element(e.id.clone(), Some(Box::new(e))))).collect::<Result<_, _>>()?;
    inscrire(atelier, Entree::nouvelle(crate::bibliotheque::ajoutes(None, MORCEAUX.len()), None, Vec::new()), elements).map(drop)
}
