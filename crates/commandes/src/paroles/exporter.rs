//! Les sous-titres d'une vidéo, dans un fichier que les réseaux et les lecteurs acceptent.
use regie_langues::dit;
use super::garder::lire;
use super::sous_titres::ecrire;
use crate::ecriture::remettre_au_disque;
use crate::emporter::emporter;
use crate::erreurs::{disque, refus};
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, Exporte, FormatSousTitres, Id};
use std::fs::File;
use std::io::Write;

pub(crate) fn exporter(regie: &Regie, video: &Id, format: FormatSousTitres, lieu: &str) -> Result<Exporte, Erreur> {
    let (dossier, atelier, titre, ligne) = {
        let mut etat = regie.etat()?;
        let dossier = etat.autorisations.exiger(lieu)?;
        let ligne = etat.reglages.preferences.sous_titres_caracteres;
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        (dossier, atelier.racine.clone(), atelier.video(video)?.titre.clone(), ligne)
    };
    if !dossier.is_dir() {
        return Err(refus(CodeErreur::DemandeInvalide, dit!("Choisis un dossier où ranger les sous-titres.")));
    }
    let phrases = lire(&atelier, video)?.map(|p| p.phrases).filter(|p| !p.is_empty());
    let phrases = phrases.ok_or_else(|| refus(CodeErreur::DemandeInvalide, dit!("Cette vidéo n'a pas encore de paroles. Écoute-la d'abord.")))?;
    let extension = match format {
        FormatSousTitres::Srt => "srt",
        FormatSousTitres::Vtt => "vtt",
    };
    emporter(&regie.travaux, &dossier, &format!("{titre}.{extension}"), |a_cote, _| {
        let mut fichier = File::create_new(a_cote).map_err(disque)?;
        fichier.write_all(ecrire(&phrases, format, ligne).as_bytes()).and_then(|()| remettre_au_disque(&fichier)).map_err(disque)
    })
}
