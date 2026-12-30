//! Le son d'un montage, sans ses images : la page n'a rien à dessiner, le reste suit le même chemin que la vidéo.
use super::preparer::{situer_les_medias, Preparation};
use super::sons::rassembler;
use crate::erreurs::refus;
use crate::montages::sons::sons_des_plans;
use crate::pose::{coudre, ACoudre, Avancee, SorteSon};
use crate::sources::Trace;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, GenreTravail, Id, Travail};
use regie_langues::dit;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Le travail fini rend l'adresse où écouter le son : aucune fiche ne dit où il est.
pub(crate) fn lancer(regie: &Regie, video: Id, nom: &str, sorte: SorteSon, dossier: Option<&str>) -> Result<Travail, Erreur> {
    let mut export = preparer(regie, &video, nom)?;
    export.livraison.choisir(regie, dossier)?;
    // Le son brut pèse plus que le fichier fini, quel qu'il soit.
    export.livraison.verifier_la_place_de_la_copie(crate::pose::place::du_brouillon(export.duree_s), &[])?;
    let cle = format!("export {video}");
    regie.travaux.lancer(GenreTravail::Export, Some(video), Some(cle), move |suivi| faire(export, sorte, suivi))
}

fn preparer(regie: &Regie, video: &Id, nom: &str) -> Result<Preparation, Erreur> {
    let mut export = Preparation::de(regie, video, nom)?;
    let montage = &mut export.ouvert.montage;
    let entendus: BTreeSet<Id> = sons_des_plans(montage).iter().chain(montage.sons()).map(|partie| partie.morceau.clone()).collect();
    if entendus.is_empty() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Il n'y a aucun son à exporter dans ce montage. Ajoute une voix, une musique ou un bruitage, ou exporte la vidéo.")));
    }
    // Une image qui manque, ou longue à copier, ne retient pas un son qui ne s'en sert pas.
    montage.medias.retain(|m| entendus.contains(&m.id));
    situer_les_medias(&mut export.ouvert)?;
    Ok(export)
}

fn faire(mut export: Preparation, sorte: SorteSon, suivi: &Suivi<'_>) -> Result<Option<String>, Erreur> {
    let etape = |de, a| Avancee { suivi, de, a };
    let (_, prets) = export.copier(etape(0.0, 0.3))?;
    let sons = rassembler(&export.ouvert.montage, &prets);
    let (dossier, medias) = (export.dossier(suivi)?, Arc::clone(&export.livraison.medias));
    let en_cours = export.livraison.commencer()?;
    let voulue = ACoudre { image: None, sorte, sons: &sons.pistes, morceaux: &sons.morceaux, parle: &sons.parle, duree_s: export.duree_s, provisoires: &dossier.0, sortie: en_cours.chemin() };
    let posee = coudre(&medias.programmes, &voulue, etape(0.3, 0.99))?;
    suivi.noter("export_mesure", format!("{sorte:?}, {:.1} s, {:.1} LUFS, {:.1} dB", posee.duree_s, posee.lufs, posee.crete_db));
    let place = export.livraison.installer_le_son(en_cours, posee.empreinte, sorte, suivi)?;
    // Repris aussitôt par un autre programme, il n'a pas d'adresse ; l'export, lui, est fait.
    Ok(place.metadata().ok().map(|infos| medias.adresse_de(place, Trace::new(&infos), None)))
}
