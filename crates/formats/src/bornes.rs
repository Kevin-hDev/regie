//! Les limites de l'appli. Une collection nourrie de l'extérieur a toujours la sienne ici.
pub const VIDEOS_MAX: usize = 5_000;
pub const SOURCES_MAX: usize = 50;
/// Au-delà, les plus anciens retraits s'oublient.
pub const IGNORES_MAX: usize = 20_000;
pub const LISTES_MAX: usize = 20;
pub const ETAPES_MIN: usize = 2;
pub const ETAPES_MAX: usize = 12;
pub const RETOURS_MAX: usize = 500;
pub const RETOUR_CARACTERES: usize = 2_000;
pub const NOM_CARACTERES: usize = 200;
pub const CHEMIN_CARACTERES: usize = 4_096;
pub const RECHERCHE_CARACTERES: usize = 200;
pub const TROUVAILLES_MAX: usize = 100;
pub const TEXTE_OCTETS: usize = 20 * 1024 * 1024;
/// 500 retours de 2 000 caractères et leurs réponses tiennent dedans.
pub const FICHE_OCTETS: u64 = 16 * 1024 * 1024;
/// Toutes les fiches ensemble : 5 000 vidéos à cinquante retours chacune en demandent 125 Mo.
pub const FICHES_OCTETS: u64 = 256 * 1024 * 1024;
/// `atelier.json` : quinze dossiers où 20 000 vidéos ont été retirées y tiennent.
pub const ATELIER_OCTETS: u64 = 32 * 1024 * 1024;
/// Une action notée avant d'être faite. Tout ce que Régie écrit dans l'atelier y tient, donc se relit.
/// 5 000 vidéos à cinquante retours chacune en demandent 300 Mo.
pub const ACTION_OCTETS: u64 = 512 * 1024 * 1024;
pub const VERSIONS_PAR_TEXTE: usize = 20;
pub const ACTIONS_ANNULABLES: usize = 100;
/// Ce que pèsent ensemble les actions montrées, sans compter la plus récente.
pub const HISTORIQUE_OCTETS: u64 = 128 * 1024 * 1024;
pub const DEPOT_FICHIERS: usize = 500;
pub const CACHE_OCTETS: u64 = 5 * 1024 * 1024 * 1024;
pub const JOURNAL_OCTETS: u64 = 5 * 1024 * 1024;
/// Douze heures : au-delà, une seconde donnée par un écran est une erreur.
pub const INSTANT_MAX_S: f64 = 43_200.0;
