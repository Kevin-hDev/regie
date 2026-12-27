//! Les légendes qui partent avec une vidéo : un bloc par texte différent, titré par les réseaux qui s'en servent.
use regie_langues::dit;
use crate::controle::{commune, Commune};
use crate::erreurs::refus;
use crate::legendes::nom;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Id};
use regie_telephone::Legende;

pub(super) fn de(regie: &Regie, video: &Id) -> Result<Vec<Legende>, Erreur> {
    let (fiche, sources) = {
        let mut etat = regie.etat()?;
        let sources = etat.sources();
        (etat.atelier(&regie.lieux.donnees)?.video(video)?.clone(), sources)
    };
    let commune = match commune(&fiche, sources.racine(&fiche.source).ok().as_deref()) {
        Commune::Absente => None,
        Commune::Texte(texte) => Some(texte),
        // Partie sans elle, la vidéo serait publiée sans légende avant que quelqu'un s'en aperçoive.
        Commune::Illisible => return Err(refus(CodeErreur::FichierIllisible, dit!("La légende de cette vidéo ne se lit pas. Si elle est restée en ligne, télécharge-la sur cet ordinateur, puis recommence."))),
    };
    // La commune n'a pas de réseau à elle.
    let mut blocs: Vec<(Vec<&str>, String)> = commune.into_iter().map(|texte| (Vec::new(), texte)).collect();
    for (reseau, texte) in fiche.legendes.into_iter().filter(|(_, texte)| !texte.trim().is_empty()) {
        match blocs.iter_mut().find(|(_, deja)| deja.trim() == texte.trim()) {
            Some((reseaux, _)) if reseaux.is_empty() => {}
            Some((reseaux, _)) => reseaux.push(nom(reseau)),
            None => blocs.push((vec![nom(reseau)], texte)),
        }
    }
    Ok(blocs.into_iter().map(|(reseaux, texte)| Legende { titre: titre(&reseaux), texte }).collect())
}

fn titre(reseaux: &[&str]) -> String {
    match reseaux {
        [] => dit!("Légende commune").into(),
        [seul] => dit!("Légende {seul}"),
        [debut @ .., dernier] => dit!("Légende {} et {dernier}", debut.join(dit!(", "))),
    }
}
