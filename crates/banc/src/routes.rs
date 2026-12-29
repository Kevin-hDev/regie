//! Le tableau « Vue des écrans » de `docs/architecture.md`, côté banc.
use crate::flux::Flux;
use crate::reponse::{avec, vide, Sortie};
use regie_commandes::{statut_de_l_envoi, Regie};
use regie_medias::Envoi;
use regie_formats::{CodeErreur, Erreur, Genre};
use serde::Serialize;
use serde_json::Value;
use std::collections::VecDeque;
use hyper::body::Bytes;
use hyper::header::{HeaderMap, HOST, ORIGIN, RANGE};
use hyper::http::request::Parts;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const GESTES_MAX: usize = 200;

/// Le fichier derrière une adresse de média.
type Medias = Box<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

pub struct Banc {
    regie: Arc<Regie>,
    medias: Medias,
    flux: Arc<Flux>,
    gestes: Mutex<VecDeque<Value>>,
    hotes: [String; 2],
    origines: Vec<String>,
    choix: Option<PathBuf>,
    ecrans: Option<PathBuf>,
}

impl Banc {
    pub fn new(regie: Arc<Regie>, medias: Medias, port: u16, origine: Option<String>, choix: Option<PathBuf>, ecrans: Option<PathBuf>) -> Self {
        let flux = Arc::new(Flux::default());
        let annonces = flux.clone();
        regie.ecouter(Box::new(move |evenement| match serde_json::to_string(&evenement) {
            Ok(texte) => annonces.annoncer("", &texte),
            Err(cause) => eprintln!("annonce perdue : {cause}"),
        }));
        let hotes = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
        let origines = hotes.iter().map(|h| format!("http://{h}")).chain(origine).collect();
        Self { regie, medias, flux, gestes: Mutex::default(), hotes, origines, choix, ecrans }
    }

    /// Une page d'un autre site ouverte dans un navigateur ne doit rien pouvoir demander.
    pub(crate) fn admise(&self, entetes: &HeaderMap) -> bool {
        let seul = |nom| {
            let mut valeurs = entetes.get_all(nom).iter();
            let premiere = valeurs.next().map(|v| v.to_str().unwrap_or(""));
            (premiere, valeurs.next().is_none())
        };
        let ((hote, un_hote), (origine, une_origine)) = (seul(HOST), seul(ORIGIN));
        un_hote && une_origine && hote.is_some_and(|h| self.hotes.iter().any(|a| a == h)) && origine.is_none_or(|o| self.origines.iter().any(|a| a == o))
    }

    /// Bloquant : les commandes lisent et écrivent le disque.
    pub(crate) fn traiter(&self, demande: &Parts, corps: Bytes) -> Sortie {
        match (demande.method.as_str(), demande.uri.path()) {
            ("POST", "/agir") => rendre(lu(&corps).and_then(|action| self.regie.agir(action))),
            ("POST", "/choisir") => rendre(self.choisir()),
            ("POST", "/choisir-fichiers") => rendre(lu(&corps).and_then(|genre| self.choisir_fichiers(genre))),
            ("POST", "/deposer") => rendre(lu(&corps).and_then(|lieux| self.deposer(lieux))),
            ("POST", "/geste") => rendre(lu(&corps).map(|geste| self.noter(geste))),
            ("GET", "/gestes") => rendre(Ok(self.gestes.lock().unwrap_or_else(|e| e.into_inner()).clone())),
            ("GET", "/evenements") => self.flux.suivre(),
            ("POST", chemin) if chemin.starts_with("/export/") || chemin.starts_with("/prise/") => {
                vide(regie_medias::envoi(chemin, demande.uri.query()).map_or(404, |envoi| statut_de_l_envoi(&match envoi {
                    Envoi::Export { travail, place, image } => self.regie.recevoir_export(&travail, place, image, &corps),
                    Envoi::Prise { prise, place } => self.regie.recevoir_prise(&prise, place, &corps),
                })))
            }
            (methode, chemin) if chemin.starts_with("/m/") => {
                let fichier = regie_medias::adresse(chemin).and_then(|a| (self.medias)(&a));
                let plage = demande.headers.get(RANGE).map(|v| v.to_str().unwrap_or(""));
                envoyer(regie_medias::servir(methode, plage, fichier.as_deref()))
            }
            ("GET", chemin) => self.page(chemin),
            _ => vide(405),
        }
    }

    fn choisir(&self) -> Result<Option<String>, Erreur> {
        match &self.choix {
            Some(choix) => Ok(self.regie.autoriser(std::slice::from_ref(choix))?.pop()),
            None => Ok(None),
        }
    }

    /// Ceux du dossier donné au lancement, par ordre de nom ; `texte` et `autre` : tous.
    fn choisir_fichiers(&self, genre: Genre) -> Result<Vec<String>, Erreur> {
        let Some(choix) = &self.choix else { return Ok(Vec::new()) };
        let extensions = regie_commandes::extensions(genre);
        let voulu = |f: &PathBuf| f.is_file() && (extensions.is_empty() || f.extension().and_then(|e| e.to_str()).is_some_and(|e| extensions.contains(&e)));
        let illisible = |_| Erreur::new(CodeErreur::Disque, "Le dossier de choix du banc ne se lit pas.");
        let mut fichiers: Vec<PathBuf> = choix.read_dir().map_err(illisible)?.flatten().map(|e| e.path()).filter(voulu).collect();
        fichiers.sort();
        self.regie.autoriser(&fichiers)
    }

    fn deposer(&self, chemins: Vec<PathBuf>) -> Result<Vec<String>, Erreur> {
        let lieux = self.regie.autoriser(&chemins)?;
        let texte = serde_json::to_string(&lieux).map_err(|_| Erreur::new(CodeErreur::Interne, "Le dépôt n'a pas pu être annoncé. Recommence."))?;
        self.flux.annoncer("depot", &texte);
        Ok(lieux)
    }

    fn noter(&self, geste: Value) {
        let mut gestes = self.gestes.lock().unwrap_or_else(|e| e.into_inner());
        if gestes.len() == GESTES_MAX {
            gestes.pop_front();
        }
        gestes.push_back(geste);
    }

    /// Les écrans construits, et rien hors de leur dossier.
    fn page(&self, chemin: &str) -> Sortie {
        let relatif = regie_medias::adresse(chemin).map(|a| if a.is_empty() { "index.html".into() } else { a });
        let fichier = self.ecrans.as_ref().zip(relatif).and_then(|(racine, relatif)| {
            let reel = dunce::canonicalize(racine.join(relatif)).ok()?;
            reel.starts_with(dunce::canonicalize(racine).ok()?).then_some(reel)
        });
        let mut rendu = regie_medias::servir("GET", None, fichier.as_deref());
        if let Some(genre) = fichier.as_deref().and_then(genre_de_page) {
            rendu.entetes.retain(|(nom, _)| *nom != "Content-Type");
            rendu.entetes.push(("Content-Type", genre.into()));
        }
        envoyer(rendu)
    }
}

/// Ce qu'une page construite contient et que les médias ne servent pas comme tel.
fn genre_de_page(fichier: &Path) -> Option<&'static str> {
    match fichier.extension()?.to_str()? {
        "html" => Some("text/html; charset=utf-8"),
        "js" => Some("text/javascript"),
        "css" => Some("text/css"),
        "svg" => Some("image/svg+xml"),
        "woff2" => Some("font/woff2"),
        _ => None,
    }
}

fn lu<T: serde::de::DeserializeOwned>(corps: &[u8]) -> Result<T, Erreur> {
    serde_json::from_slice(corps).map_err(|_| Erreur::new(CodeErreur::DemandeInvalide, "Cette demande n'est pas comprise par Régie."))
}

fn envoyer(rendu: regie_medias::Reponse) -> Sortie {
    avec(rendu.statut, &rendu.entetes, rendu.corps)
}

/// 200 et la réponse, ou 400 et l'`Erreur`.
fn rendre<T: Serialize>(resultat: Result<T, Erreur>) -> Sortie {
    let (statut, corps) = match resultat {
        Ok(valeur) => (200, serde_json::to_vec(&valeur)),
        Err(erreur) => (400, serde_json::to_vec(&erreur)),
    };
    match corps {
        Ok(corps) => avec(statut, &[("Content-Type", "application/json".into())], corps),
        Err(cause) => {
            eprintln!("réponse non écrite : {cause}");
            vide(500)
        }
    }
}
