//! De petits sons et de petites images, tous différents, et ce qu'on demande à la bibliothèque.
use super::plateau::media;
use super::*;
use regie_formats::{AjoutElements, Alerte, Element, ElementDetail, ElementVu, Fait};
use std::collections::BTreeMap;

/// Un dixième de seconde de son, sans programme pour le fabriquer ; `numero` le rend unique.
pub(super) fn son(numero: u8) -> Vec<u8> {
    let points: Vec<u8> = (0..800_u16).flat_map(|i| [(i as u8).wrapping_mul(numero), numero]).collect();
    let mut wav = Vec::from(*b"RIFF");
    wav.extend((36 + points.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend(8000_u32.to_le_bytes());
    wav.extend(16000_u32.to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend((points.len() as u32).to_le_bytes());
    wav.extend(points);
    wav
}

/// Ce qui suit la fin d'un JPEG ne se voit pas : assez pour en faire un autre fichier.
pub(super) fn image(numero: u8) -> Vec<u8> {
    let mut image = media("couverture.jpg");
    image.push(numero);
    image
}

impl Banc {
    pub(super) fn tenter_elements(&self, rayon: &str, fichiers: &[&str]) -> Result<AjoutElements, Erreur> {
        let lieux = self.regie.autoriser(&fichiers.iter().map(|f| self.chemin(f)).collect::<Vec<_>>())?;
        match self.agir(json!({ "type": "ajouter_elements", "rayon": rayon, "lieux": lieux }))? {
            Reponse::AjouterElements(a) => Ok(a),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn ajouter_elements(&self, rayon: &str, fichiers: &[&str]) -> AjoutElements {
        self.tenter_elements(rayon, fichiers).unwrap()
    }

    /// Une musique de plus ; son identifiant.
    pub(super) fn musique(&self, numero: u8) -> Id {
        self.poser(&format!("sons/air {numero}.wav"), son(numero), 1);
        self.ajouter_elements("musique", &[&format!("sons/air {numero}.wav")]).ajoutes.remove(0)
    }

    /// Une action de la bibliothèque qui ne rend que ce qu'elle a fait.
    pub(super) fn geste(&self, demande: Value) -> Result<Option<Id>, Erreur> {
        Ok(match self.agir(demande)? {
            Reponse::ModifierElement(Fait { action }) | Reponse::RetirerElements(Fait { action }) | Reponse::AjouterPreuves(Fait { action }) | Reponse::RetirerPreuve(Fait { action }) => action,
            Reponse::AjouterReclamation(Fait { action }) | Reponse::ReglerReclamation(Fait { action }) | Reponse::RetirerReclamation(Fait { action }) => action,
            autre => unreachable!("{autre:?}"),
        })
    }

    pub(super) fn champ(&self, id: &Id, champ: Value) -> Result<Option<Id>, Erreur> {
        self.geste(json!({ "type": "modifier_element", "element": id, "champ": champ }))
    }

    pub(super) fn preuves(&self, id: &Id, fichiers: &[&str]) -> Result<Option<Id>, Erreur> {
        let lieux = self.regie.autoriser(&fichiers.iter().map(|f| self.chemin(f)).collect::<Vec<_>>())?;
        self.geste(json!({ "type": "ajouter_preuves", "element": id, "lieux": lieux }))
    }

    pub(super) fn bibliotheque(&self) -> Vec<ElementVu> {
        let Reponse::Bibliotheque(vus) = self.ok(json!({ "type": "bibliotheque" })) else { unreachable!() };
        vus
    }

    pub(super) fn element(&self, id: &Id) -> ElementDetail {
        let Reponse::Element(detail) = self.ok(json!({ "type": "element", "element": id })) else { unreachable!() };
        *detail
    }

    pub(super) fn alertes(&self, id: &Id) -> Vec<Alerte> {
        self.element(id).vu.alertes
    }

    /// Les fiches telles qu'elles sont sur le disque.
    pub(super) fn elements(&self) -> BTreeMap<Id, Element> {
        let Ok(entrees) = fs::read_dir(self.chemin("Regie/Données de Régie/bibliotheque")) else { return BTreeMap::new() };
        let fiches = entrees.map(|e| e.unwrap().path()).filter(|c| c.extension().is_some_and(|e| e == "json"));
        fiches.map(|c| serde_json::from_slice::<Element>(&fs::read(c).unwrap()).unwrap()).map(|e| (e.id.clone(), e)).collect()
    }

    /// Change une fiche d'élément sans passer par l'appli, comme un autre ordinateur ou un faussaire.
    pub(super) fn forger(&self, id: &Id, changer: impl FnOnce(&mut Element)) {
        let chemin = self.chemin(&format!("Regie/Données de Régie/bibliotheque/{id}.json"));
        let mut element: Element = serde_json::from_slice(&fs::read(&chemin).unwrap()).unwrap();
        changer(&mut element);
        element.revision += 1;
        fs::write(chemin, serde_json::to_vec(&element).unwrap()).unwrap();
    }

    /// Les noms de tout ce que contiennent « Bibliothèque » et `bibliotheque/`, fiches à part.
    pub(super) fn ranges(&self) -> Vec<String> {
        let racines = [self.chemin("Regie/Bibliothèque"), self.chemin("Regie/Données de Régie/bibliotheque")];
        let relatif = |c: std::path::PathBuf| racines.iter().find_map(|racine| c.strip_prefix(racine).ok().map(|c| c.to_str().unwrap().replace('\\', "/")));
        self.photo("Regie").into_keys().filter_map(relatif).filter(|c| c.contains('/') || !c.ends_with(".json")).collect()
    }

    /// Les dossiers d'éléments parmi les notes : ils ne servent plus qu'aux preuves.
    pub(super) fn dossiers_d_elements(&self) -> usize {
        fs::read_dir(self.chemin("Regie/Données de Régie/bibliotheque")).map_or(0, |d| d.filter(|e| e.as_ref().unwrap().path().is_dir()).count())
    }
}
