//! Le son d'un fichier, tel que whisper l'attend, et ses silences : whisper invente des phrases là où personne ne parle.
use crate::medias::patience;
use crate::programmes::{executer_en_flux, par_ligne, Echec};
use crate::Programmes;
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Un échantillon de deux octets, seize mille fois par seconde.
pub(super) const OCTETS_PAR_S: f64 = 32_000.0;
/// Le premier son à sa place, même s'il commence après l'image. Le seuil est bas exprès : une voix faible ne passe pas pour un silence.
const FILTRES: &str = "aresample=16000:async=1:first_pts=0,aformat=channel_layouts=mono,silencedetect=noise=-50dB:duration=0.5,ametadata=mode=print:file=-";

/// Rend les silences, dans l'ordre, comptés depuis le début de la plage.
pub(super) fn extraire(programmes: &Programmes, fichier: &Path, plage: &Range<f64>, sortie: &Path, arret: &AtomicBool) -> Result<Vec<Range<f64>>, Echec> {
    let mut commande = programmes.ffmpeg().map_err(|_| Echec::Absent)?;
    if plage.start > 0.0 {
        commande.args(["-ss", &plage.start.to_string()]);
    }
    commande.args(["-t", &(plage.end - plage.start).to_string(), "-i"]).arg(fichier).args(["-map", "0:a:0", "-af", FILTRES, "-c:a", "pcm_s16le", "-f", "wav", "-y"]).arg(sortie);
    let mut silences: Vec<Range<f64>> = Vec::new();
    executer_en_flux(commande, patience(plage.end), arret, None, &mut par_ligne(|ligne| {
        let instant = |nom: &str| ligne.strip_prefix(nom).and_then(|n| n.trim().parse::<f64>().ok());
        // Un silence dure une demi-seconde au moins : la durée du son borne leur nombre.
        if let Some(debut) = instant("lavfi.silence_start=") {
            // Celui de la fin ne s'annonce jamais fini.
            silences.push(debut..f64::INFINITY);
        } else if let (Some(fin), Some(dernier)) = (instant("lavfi.silence_end="), silences.last_mut()) {
            dernier.end = fin;
        }
        Ok(())
    }))?;
    Ok(silences)
}
