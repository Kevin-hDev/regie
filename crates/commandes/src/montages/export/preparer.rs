//! Ce que tout export demande d'abord, vidéo ou son seul : le montage à l'instant du clic, ses fichiers, et leurs copies.
use super::installer::Livraison;
use super::recevoir::Prise;
use super::{deja_en_cours, provisoires};
use crate::erreurs::{disque, refus};
use crate::fabriques::fraicheur::reglages_du_montage;
use crate::medias::Medias;
use crate::montages::changer::servis;
use crate::montages::garder::{modifiables, trace};
use crate::montages::prets::{chercher, Original, Situe, SonPret};
use crate::montages::vue::Ouvert;
use crate::montages::{copies, sans_montage};
use crate::pose::Avancee;
use crate::travaux::Suivi;
use crate::Regie;
use regie_formats::{CodeErreur, Erreur, EtatFichier, GenreTravail, Id, Montage, OrigineMedia};
use regie_langues::dit;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Pris à l'instant du clic : ce que l'utilisateur change ensuite n'y entre pas.
pub(super) struct Preparation {
    /// Sans ses pistes coupées ni ses médias inutiles.
    pub ouvert: Ouvert,
    /// Celle de l'aperçu, pistes coupées comprises.
    pub duree_s: f64,
    pub livraison: Livraison,
    pub prise: Prise,
    pub provisoires: PathBuf,
    /// Le plus long d'une ligne de sous-titres.
    pub ligne: u8,
}

/// Les adresses que la page lit, et les sons prêts de chaque média.
pub(super) type Lisibles = (BTreeMap<Id, String>, Vec<(Id, SonPret)>);

impl Preparation {
    pub(super) fn de(regie: &Regie, video: &Id, nom: &str) -> Result<Self, Erreur> {
        regie.medias.programmes.ffmpeg().and(regie.medias.programmes.ffprobe())?;
        let prise = regie.export.prendre()?;
        // Le précédent a rendu sa place juste avant d'être rayé de la liste.
        if regie.travaux.en_route(GenreTravail::Export) {
            return Err(deja_en_cours());
        }
        let etat = &mut *regie.etat()?;
        let (sources, ligne) = (etat.sources(), etat.reglages.preferences.sous_titres_caracteres);
        let atelier = etat.atelier(&regie.lieux.donnees)?;
        let fiche = atelier.video(video)?;
        let mut montage = modifiables(&atelier.racine, video)?.ok_or_else(sans_montage)?;
        // Avant de retirer les pistes coupées : elles gardent leur place, le fichier dure ce que dure l'aperçu.
        let duree_s = montage.duree_s();
        if duree_s <= 0.0 {
            return Err(refus(CodeErreur::DemandeInvalide, dit!("Ajoute une image, une vidéo ou un son avant d'exporter.")));
        }
        let reglages = reglages_du_montage(&trace(&montage)?);
        montage.pistes.retain(|p| !p.coupee);
        let servis = servis(&montage);
        montage.medias.retain(|m| servis.contains(&m.id));
        let sons = montage.medias.iter().filter(|m| matches!(m.origine, OrigineMedia::Bibliotheque {})).map(|m| m.id.clone()).collect();
        let livraison = Livraison::new(regie, atelier, &sources, fiche, nom, reglages, sons)?;
        Ok(Self { ouvert: Ouvert::new(atelier, montage, sources), duree_s, livraison, prise, provisoires: provisoires(&regie.lieux.donnees), ligne })
    }

    /// Fait les copies qui manquent, puis dit où tout se lit.
    pub(super) fn copier(&mut self, etape: Avancee<'_>) -> Result<Lisibles, Erreur> {
        situer_les_medias(&mut self.ouvert)?;
        copies::faire(&self.livraison.medias, &self.livraison.origine.video, &mut self.ouvert, etape)?;
        let situes = situer_les_medias(&mut self.ouvert)?;
        adresses(&self.livraison.medias, &self.ouvert.montage, situes)
    }

    pub(super) fn dossier(&self, suivi: &Suivi<'_>) -> Result<Provisoire, Erreur> {
        let dossier = Provisoire(self.provisoires.join(suivi.id().as_str()));
        std::fs::create_dir_all(&dossier.0).map_err(disque)?;
        Ok(dossier)
    }
}

/// Les fichiers du montage, tous là et lisibles sans rien télécharger.
pub(super) fn situer_les_medias(ouvert: &mut Ouvert) -> Result<Vec<Situe>, Erreur> {
    let situations = ouvert.situations();
    ouvert.montage.medias.iter().zip(situations).map(|(media, situation)| situation.map_err(|etat| match etat {
        EtatFichier::DansLeNuage => refus(CodeErreur::FichierIllisible, &dit!("« {} » est resté en ligne. Télécharge-le sur cet ordinateur, puis exporte.", media.nom)),
        _ => refus(CodeErreur::Introuvable, &dit!("Il manque « {} ». Retrouve-le dans le montage, puis exporte.", media.nom)),
    })).collect()
}

/// L'adresse du fichier que la page lit pour chaque média, et les sons prêts.
pub(super) fn adresses(medias: &Medias, montage: &Montage, situes: Vec<Situe>) -> Result<Lisibles, Erreur> {
    let (mut adresses, mut sons) = (BTreeMap::new(), Vec::new());
    for (media, situe) in montage.medias.iter().zip(situes) {
        let pret = chercher(&medias.copies, montage, media, &situe);
        if !pret.complet {
            return Err(refus(CodeErreur::FichierIllisible, &dit!("« {} » ne se lit pas : ce fichier est abîmé, ou pas fini d'écrire. Remplace-le dans le montage, puis exporte.", media.nom)));
        }
        match pret.original {
            Original::Pas => {}
            Original::Depart => drop(adresses.insert(media.id.clone(), medias.adresse_de(situe.0, situe.1, None))),
            Original::Copie(chemin) => drop(adresses.insert(media.id.clone(), medias.adresse(chemin))),
        }
        sons.extend(pret.sons.into_iter().map(|son| (media.id.clone(), son)));
    }
    Ok((adresses, sons))
}

/// Ce qui ne sert que pendant l'export : fini, raté ou arrêté, il n'en reste rien.
pub(super) struct Provisoire(pub PathBuf);

impl Drop for Provisoire {
    fn drop(&mut self) {
        crate::ecriture::vider_les_provisoires(&self.0);
    }
}
