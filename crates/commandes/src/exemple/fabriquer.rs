//! Écrire l'exemple : ses fichiers d'abord, puis son atelier, par la même porte que les écrans.
use super::collection;
use super::contenu::{Fichier, FICHIERS, NOM};
use super::depart;
use super::place::{Marque, Place, Pose, ATELIER};
use crate::ecriture::ecrire_du_lot;
use crate::erreurs::disque;
use crate::reperes::empreinte;
use crate::{Lieux, Programmes, Regie};
use regie_langues::dit;
use regie_formats::{Action, Decoupe, Erreur, Id, Modele};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

const JOUR: Duration = Duration::from_secs(24 * 3600);

fn poser(place: &Place, fichier: &Fichier, maintenant: SystemTime) -> std::io::Result<()> {
    let pose = ecrire_du_lot(&place.videos.join(fichier.dossier).join(fichier.nom), (fichier.octets)())?;
    pose.set_modified(maintenant - JOUR * fichier.age as u32)
}

/// Rend où sont les sources de l'exemple. La place est libre. Rien n'est sûr avant que les réglages le disent : coupé ici, tout est à refaire.
pub(super) fn fabriquer(place: &Place, version_appli: &str) -> Result<BTreeMap<Id, String>, Erreur> {
    let poses = FICHIERS.iter().map(|f| (format!("{NOM}/{}/{}", f.dossier, f.nom), Pose { octets: (f.octets)().len() as u64, empreinte: empreinte((f.octets)()) }));
    place.marquer(&Marque::new(poses.chain(collection::poses(ATELIER)?).collect()))?;
    let maintenant = SystemTime::now();
    FICHIERS.iter().try_for_each(|f| poser(place, f, maintenant)).map_err(disque)?;

    // Une Régie à part, sans programmes : celle de l'utilisateur garde son atelier et ses réglages jusqu'à ce que tout soit prêt.
    let lieux = Lieux { donnees: place.ordinateur.clone(), personnel: place.racine.clone() };
    let regie = Regie::ouvrir(lieux, Programmes::default(), version_appli)?;
    let [atelier, videos] = [&place.atelier, &place.videos].map(|lieu| regie.autoriser(std::slice::from_ref(lieu)).map(|mut l| l.remove(0)));
    regie.agir(Action::ChoisirAtelier { lieu: atelier?, modele: Modele::VideoCourte })?;
    collection::poser(place)?;
    regie.agir(Action::AjouterSource { lieu: videos?, nom: dit!("Potager au balcon").into(), decoupe: Decoupe::Dossier, usage: Default::default(), ignores: Vec::new() })?;
    depart::remplir(&regie, &place.videos)?;
    let sources = regie.etat()?.reglages.sources.clone();
    Ok(sources)
}
