//! Les phrases des notifications. Elles ne disent que ce que Régie sait, et de l'utilisateur ou d'une IA ne reprennent qu'un titre et la question.
use super::Nouvelle;
use crate::legendes::nom;
use regie_formats::{GenreTravail, Reseau};
use regie_langues::dit;

const TITRE_CARACTERES: usize = 60;
const QUESTION_CARACTERES: usize = 150;
/// Au-delà, une seule qui résume.
const D_UN_COUP: usize = 3;

/// Sur une ligne, et coupé s'il est long.
fn court(texte: &str, max: usize) -> String {
    let mots = texte.split(|c: char| c.is_whitespace() || c.is_control()).filter(|mot| !mot.is_empty()).collect::<Vec<_>>().join(" ");
    if mots.chars().count() <= max {
        return mots;
    }
    let debut: String = mots.chars().take(max - 1).collect();
    format!("{}…", debut.trim_end())
}

fn nouvelle(titre: &str, texte: String) -> Nouvelle {
    Nouvelle { titre: titre.into(), texte }
}

pub(super) fn question(texte: &str, video: Option<&str>) -> Nouvelle {
    let texte = court(texte, QUESTION_CARACTERES);
    let texte = match video.map(|v| court(v, TITRE_CARACTERES)) {
        Some(video) => dit!("« {video} » : {texte}"),
        None => texte,
    };
    nouvelle(dit!("Une question pour toi"), texte)
}

pub(super) fn sortie(video: &str, reseaux: &[Reseau]) -> Nouvelle {
    let video = court(video, TITRE_CARACTERES);
    // « Un autre réseau » n'aide pas à savoir où publier.
    let reseaux = reseaux.iter().filter(|r| **r != Reseau::Autre).map(|r| nom(*r)).collect::<Vec<_>>().join(", ");
    let texte = if reseaux.is_empty() { dit!("« {video} »") } else { dit!("« {video} » : {reseaux}") };
    nouvelle(dit!("L'heure de sortie est arrivée"), texte)
}

pub(super) fn version(numero: &str) -> Nouvelle {
    nouvelle(dit!("Nouvelle version de Régie"), dit!("La version {numero} est sortie. Ouvre Régie pour la prendre."))
}

pub(super) fn travail(genre: GenreTravail, video: Option<&str>, reussi: bool) -> Nouvelle {
    let texte = match (video.map(|v| court(v, TITRE_CARACTERES)), reussi) {
        (Some(video), true) => dit!("« {video} » : c'est fini."),
        (None, true) => dit!("C'est fini.").into(),
        (Some(video), false) => dit!("« {video} » : ça n'a pas abouti. Ouvre Régie pour recommencer."),
        (None, false) => dit!("Ça n'a pas abouti. Ouvre Régie pour recommencer.").into(),
    };
    nouvelle(libelle(genre), texte)
}

/// Les mêmes mots que `GENRES`, dans `ecrans/textes/coquille.ts` : un essai compare les deux.
pub(crate) fn libelle(genre: GenreTravail) -> &'static str {
    match genre {
        GenreTravail::Automations => dit!("Lecture de Fewchat"),
        GenreTravail::ConnexionFewchat => dit!("Recherche de ton Fewchat"),
        GenreTravail::Metricool => dit!("Lecture de Metricool"),
        GenreTravail::MiseAJour => dit!("Mise à jour de Régie"),
        GenreTravail::ConnexionMetricool => dit!("Connexion à Metricool"),
        GenreTravail::Mesurer => dit!("Mesure de la vidéo"),
        GenreTravail::CopieDeLecture => dit!("Copie pour la lecture"),
        GenreTravail::PreparerMontage => dit!("Copies pour le montage"),
        GenreTravail::AjouterAuMontage => dit!("Ajout au montage"),
        GenreTravail::Export => dit!("Export"),
        GenreTravail::ImagesMontage => dit!("Images du montage"),
        GenreTravail::Copie => dit!("Copie dans le dossier de Régie"),
        GenreTravail::PoserMusique => dit!("Musique posée sur la vidéo"),
        GenreTravail::Couverture => dit!("Fabrication de la couverture"),
        GenreTravail::Analyser => dit!("Contrôle de la vidéo"),
        GenreTravail::Onde => dit!("Dessin du son"),
        GenreTravail::Planche => dit!("Images à regarder"),
        GenreTravail::Ecoute => dit!("Écoute des paroles"),
        GenreTravail::SousTitres => dit!("Écriture des sous-titres"),
        GenreTravail::Telechargement => dit!("Installation du modèle qui écoute"),
        GenreTravail::Transformation => dit!("Fabrication du fichier"),
        GenreTravail::Menage => dit!("Recherche de fichiers en trop"),
        GenreTravail::Jeter => dit!("Mise à la corbeille"),
        GenreTravail::Envoi => dit!("Envoi au téléphone"),
        GenreTravail::ClaudeCode => dit!("Réponse de Claude Code"),
    }
}

/// Une par une, ou une seule pour toutes quand il y en a trop.
pub(super) fn resumer(nouvelles: Vec<Nouvelle>) -> Vec<Nouvelle> {
    if nouvelles.len() <= D_UN_COUP {
        return nouvelles;
    }
    let mut titres: Vec<&str> = Vec::new();
    for nouvelle in &nouvelles {
        if !titres.contains(&nouvelle.titre.as_str()) {
            titres.push(&nouvelle.titre);
        }
    }
    vec![Nouvelle { titre: dit!("{} nouvelles dans Régie", nouvelles.len()), texte: titres.join(" · ") }]
}
