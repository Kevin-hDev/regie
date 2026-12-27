//! Le nom d'un geste dans l'historique : ce qui a vraiment changé entre deux états des pistes, même si l'écran a annoncé autre chose.
use regie_langues::dit;
use regie_formats::{GesteMusique, Partie, Piste, Volume};

/// Du plus visible au plus discret : ce qu'on dit quand le geste annoncé ne se voit pas.
const ORDRE: [GesteMusique; 11] = {
    use GesteMusique::*;
    [Couper, Remplacer, Ajouter, Retirer, Silence, Volume, Vitesse, Hauteur, Fondu, Raccourcir, Deplacer]
};

struct Ecart<'p> {
    avant: &'p Partie,
    apres: &'p Partie,
    change_de_piste: bool,
}

struct Ecarts<'p> {
    neuves: Vec<&'p Partie>,
    retirees: usize,
    communes: Vec<Ecart<'p>>,
    /// Les haut-parleurs qui ont changé, dans leur nouvel état.
    coupees: Vec<bool>,
    plus_rien: bool,
}

/// Rien si seul l'ordre des pistes a changé, ou rien du tout.
pub(super) fn nommer(avant: &[Piste], apres: &[Piste], geste: GesteMusique) -> Option<String> {
    let ecarts = comparer(avant, apres);
    std::iter::once(geste).chain(ORDRE).find_map(|geste| dire(geste, &ecarts))
}

fn comparer<'p>(avant: &'p [Piste], apres: &'p [Piste]) -> Ecarts<'p> {
    let ranger = |pistes: &'p [Piste]| pistes.iter().flat_map(|piste| piste.parties.iter().map(move |partie| (piste, partie))).collect::<Vec<_>>();
    let (avant_rangees, apres_rangees) = (ranger(avant), ranger(apres));
    let (mut neuves, mut communes) = (Vec::new(), Vec::new());
    for (piste, partie) in &apres_rangees {
        match avant_rangees.iter().find(|(_, p)| p.id == partie.id) {
            Some((ancienne, avant)) => communes.push(Ecart { avant, apres: partie, change_de_piste: ancienne.id != piste.id }),
            None => neuves.push(*partie),
        }
    }
    let coupees = apres.iter().filter(|p| avant.iter().any(|a| a.id == p.id && a.coupee != p.coupee)).map(|p| p.coupee).collect();
    Ecarts { neuves, retirees: avant_rangees.len() - communes.len(), communes, coupees, plus_rien: apres_rangees.is_empty() }
}

fn dire(geste: GesteMusique, ecarts: &Ecarts<'_>) -> Option<String> {
    let changees = |change: fn(&Ecart<'_>) -> bool| ecarts.communes.iter().filter(move |e| change(e));
    let combien = |nombre: usize, un: &str, plusieurs: fn(usize) -> String| (nombre > 0).then(|| if nombre == 1 { un.to_owned() } else { plusieurs(nombre) });
    match geste {
        GesteMusique::Couper => match ecarts.neuves[..] {
            [neuve] if ecarts.retirees == 0 && changees(|e| e.avant.duree_s != e.apres.duree_s).any(|e| e.apres.morceau == neuve.morceau) => Some(dit!("Morceau coupé en deux").into()),
            _ => None,
        },
        GesteMusique::Remplacer => combien(changees(|e| e.avant.morceau != e.apres.morceau).count().max(ecarts.neuves.len().min(ecarts.retirees)), dit!("Morceau remplacé"), |n| dit!("{n} morceaux remplacés")),
        GesteMusique::Ajouter => combien(ecarts.neuves.len(), dit!("Morceau ajouté"), |n| dit!("{n} morceaux ajoutés")),
        GesteMusique::Retirer if ecarts.plus_rien && ecarts.retirees > 0 => Some(dit!("Toute la musique effacée").into()),
        GesteMusique::Retirer => combien(ecarts.retirees, dit!("Morceau retiré"), |n| dit!("{n} morceaux retirés")),
        GesteMusique::Silence => ecarts.coupees.first().map(|coupee| if *coupee { dit!("Piste coupée") } else { dit!("Piste rallumée") }.into()),
        GesteMusique::Volume => volume(&changees(|e| e.avant.volume != e.apres.volume).collect::<Vec<_>>()),
        GesteMusique::Vitesse => changees(|e| e.avant.vitesse != e.apres.vitesse).next().map(|e| passage(dit!("Vitesse"), ["×", ""], e.avant.vitesse, e.apres.vitesse)),
        GesteMusique::Hauteur => changees(|e| e.avant.garder_hauteur != e.apres.garder_hauteur).next().map(|e| if e.apres.garder_hauteur { dit!("Hauteur du son gardée") } else { dit!("Hauteur qui suit la vitesse") }.into()),
        GesteMusique::Fondu => changees(fondus).next().map(|e| fondu(e.avant, e.apres)),
        GesteMusique::Raccourcir => changees(|e| (e.avant.duree_s, e.avant.depart_s) != (e.apres.duree_s, e.apres.depart_s)).next().map(|e| longueur(e.avant, e.apres).into()),
        GesteMusique::Deplacer => combien(changees(|e| e.avant.debut_s != e.apres.debut_s || e.change_de_piste).count(), dit!("Morceau déplacé"), |n| dit!("{n} morceaux déplacés")),
        GesteMusique::Reprendre => changees(|e| fondus(e) || (&e.avant.volume, e.avant.vitesse) != (&e.apres.volume, e.apres.vitesse)).next().map(|_| dit!("Réglages repris d'une autre vidéo").into()),
    }
}

fn fondus(ecart: &Ecart<'_>) -> bool {
    (ecart.avant.fondu_debut_s, ecart.avant.fondu_fin_s) != (ecart.apres.fondu_debut_s, ecart.apres.fondu_fin_s)
}

fn fondu(avant: &Partie, apres: &Partie) -> String {
    match (avant.fondu_debut_s != apres.fondu_debut_s, avant.fondu_fin_s != apres.fondu_fin_s) {
        (true, true) => dit!("Fondus changés").into(),
        (true, false) => passage(dit!("Fondu de début"), ["", " s"], avant.fondu_debut_s, apres.fondu_debut_s),
        _ => passage(dit!("Fondu de fin"), ["", " s"], avant.fondu_fin_s, apres.fondu_fin_s),
    }
}

fn volume(changees: &[&Ecart<'_>]) -> Option<String> {
    let premier = changees.first()?;
    if changees.iter().any(|e| (&e.avant.volume, &e.apres.volume) != (&premier.avant.volume, &premier.apres.volume)) {
        return Some(dit!("Volume changé pour {} morceaux", changees.len()));
    }
    Some(match (&premier.avant.volume, &premier.apres.volume) {
        (Volume::Constant(avant), Volume::Constant(apres)) => passage(dit!("Volume"), ["", " dB"], *avant, *apres),
        _ => dit!("Courbe de volume changée").into(),
    })
}

/// Sans durée, un morceau va jusqu'au bout : c'est son départ qui dit s'il a raccourci.
fn longueur(avant: &Partie, apres: &Partie) -> &'static str {
    let [duree_avant, duree_apres] = [avant, apres].map(|p| p.duree_s.unwrap_or(f64::INFINITY));
    let depart = if duree_avant.is_infinite() && duree_apres.is_infinite() { apres.depart_s - avant.depart_s } else { 0.0 };
    if duree_apres < duree_avant || depart > 0.0 {
        dit!("Morceau raccourci")
    } else if duree_apres > duree_avant || depart < 0.0 {
        dit!("Morceau allongé")
    } else {
        dit!("Départ du morceau changé")
    }
}

/// Deux valeurs qui s'écrivent pareil ne se comparent pas à l'œil : on ne dit que ce qui a changé.
fn passage(quoi: &str, [devant, derriere]: [&str; 2], avant: f64, apres: f64) -> String {
    let [avant, apres] = [avant, apres].map(nombre);
    if avant == apres { dit!("{quoi} : léger changement") } else { format!("{quoi} {devant}{avant} → {devant}{apres}{derriere}") }
}

fn nombre(valeur: f64) -> String {
    let texte = format!("{valeur:.2}");
    let court = texte.trim_end_matches('0').trim_end_matches('.').replace('.', regie_langues::virgule());
    if court == "-0" { "0".into() } else { court.replace('-', "−") }
}
