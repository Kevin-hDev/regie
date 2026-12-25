//! Qui joue quoi et jusqu'où : les parties entendues, réunies par façon de lire leur morceau, avec leur fin.
use super::mixage::{fin_de, Bornee, BORD_S};
use super::son::Source;
use super::{echantillon, Avancee, Demande, Morceau, F};
use crate::erreurs::refus;
use crate::sources::dans_le_nuage;
use crate::Programmes;
use regie_formats::{Action, CodeErreur, Erreur, GesteMusique, Partie, Piste};

pub(super) struct Plan<'p> {
    pub groupes: Vec<Groupe<'p>>,
    pub pistes: Vec<Vec<Bornee<'p>>>,
}

/// Des parties qui lisent le même morceau de la même façon : une seule lecture suffit. Toutes partent du début du morceau,
/// jamais du milieu : c'est ce qui rend deux moitiés recollées identiques au son d'origine, même ralenties.
pub(super) struct Groupe<'p> {
    pub morceau: &'p Morceau,
    pub son: Source<'p>,
    pub parties: Vec<Placee<'p>>,
}

pub(super) struct Placee<'p> {
    pub partie: &'p Partie,
    pub piste: usize,
    pub rang: usize,
}

impl Placee<'_> {
    /// Son départ, dans le morceau tel qu'il est joué.
    pub(super) fn depart_s(&self) -> f64 {
        self.partie.depart_s / self.partie.vitesse
    }

    fn besoin(&self, video_s: f64) -> u64 {
        let duree = self.partie.duree_s.unwrap_or(f64::INFINITY).min((video_s - self.partie.debut_s).max(0.0));
        // Un peu plus que nécessaire : c'est aussi ce qui dit si le départ tombe après la fin du morceau.
        echantillon(self.depart_s() + duree + BORD_S) + 1
    }
}

/// `pistes` vient d'une fiche, qu'un autre programme a pu écrire : les bornes d'une action valent aussi ici.
pub(super) fn verifier(pistes: &[Piste]) -> Result<(), Erreur> {
    Action::ChangerMusique { video: crate::horloge::nouvel_id(), pistes: pistes.to_vec(), geste: GesteMusique::Ajouter }.verifier()
}

pub(super) fn faire<'p>(programmes: &'p Programmes, demande: &Demande<'p>, video_s: f64, etape: Avancee<'_>) -> Result<Plan<'p>, Erreur> {
    let entendues: Vec<&Piste> = demande.pistes.iter().filter(|p| !p.coupee).collect();
    let mut groupes: Vec<Groupe<'p>> = Vec::new();
    for (piste, rang, partie) in entendues.iter().enumerate().flat_map(|(piste, p)| p.parties.iter().enumerate().map(move |(rang, partie)| (piste, rang, partie))) {
        let placee = Placee { partie, piste, rang };
        let pareil = |autre: &Partie| autre.morceau == partie.morceau && autre.vitesse == partie.vitesse && autre.garder_hauteur == partie.garder_hauteur;
        match groupes.iter_mut().find(|g| pareil(g.parties[0].partie)) {
            Some(groupe) => groupe.parties.push(placee),
            None => groupes.push(ouvrir(programmes, demande, placee, etape)?),
        }
    }
    let mut pistes: Vec<Vec<Option<Bornee<'p>>>> = entendues.iter().map(|p| vec![None; p.parties.len()]).collect();
    let nombre = groupes.len() as f64;
    for (fait, groupe) in groupes.iter().enumerate() {
        let besoin = groupe.parties.iter().map(|p| p.besoin(video_s)).max().unwrap_or(0);
        let longueur = groupe.son.lire(besoin, etape.suivi.arret, &mut |place, _| {
            etape.avancer((fait as f64 + place as f64 / besoin as f64) / nombre);
            Ok(())
        });
        let longueur_s = longueur.map_err(|e| e.dire(&groupe.morceau.illisible()))? as f64 / F;
        for placee in &groupe.parties {
            let Partie { debut_s, duree_s, ref volume, fondu_debut_s, fondu_fin_s, .. } = *placee.partie;
            let reste_s = longueur_s - placee.depart_s();
            if reste_s <= 0.0 {
                return Err(refus(CodeErreur::DemandeInvalide, &format!("« {} » : le départ choisi est après la fin du morceau.", groupe.morceau.titre)));
            }
            pistes[placee.piste][placee.rang] = Some(Bornee { debut_s, fin_s: fin_de(debut_s, duree_s, reste_s, video_s), volume, fondu_debut_s, fondu_fin_s });
        }
    }
    Ok(Plan { groupes, pistes: pistes.into_iter().map(|p| p.into_iter().flatten().collect()).collect() })
}

fn ouvrir<'p>(programmes: &'p Programmes, demande: &Demande<'p>, placee: Placee<'p>, etape: Avancee<'_>) -> Result<Groupe<'p>, Erreur> {
    let Some(morceau) = demande.morceaux.get(&placee.partie.morceau) else {
        return Err(refus(CodeErreur::Introuvable, "Un morceau de cette musique n'est plus dans la bibliothèque. Remplace-le, puis recommence."));
    };
    let infos = morceau.chemin.metadata().ok().filter(|m| m.is_file());
    if infos.as_ref().is_some_and(dans_le_nuage) {
        return Err(refus(CodeErreur::FichierIllisible, &format!("« {} » est resté en ligne. Télécharge le dossier de Régie sur cet ordinateur, puis recommence.", morceau.titre)));
    }
    if infos.is_none() {
        return Err(refus(CodeErreur::Introuvable, &format!("« {} » : le fichier de ce morceau n'est plus là. Remplace-le, puis recommence.", morceau.titre)));
    }
    let vitesse = placee.partie.vitesse;
    let filtres = match (vitesse == 1.0, placee.partie.garder_hauteur) {
        (true, _) => "aresample=48000".to_owned(),
        (false, true) => format!("aresample=48000,atempo={vitesse}"),
        (false, false) => format!("aresample=48000,asetrate={},aresample=48000", (F * vitesse).round()),
    };
    let son = Source::ouvrir(programmes, &morceau.chemin, &filtres, etape.suivi.arret).map_err(|e| e.dire(&morceau.illisible()))?;
    Ok(Groupe { morceau, son, parties: vec![placee] })
}
