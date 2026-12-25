//! Le serveur d'un envoi. Il ne vit que le temps de l'envoi, et ne répond qu'à qui a l'adresse entière.
use crate::connexion::Connexion;
use crate::fichiers::{Corps, Fichier};
use crate::page::{self, Legende, REGLES};
use hyper::body::{Bytes, Incoming};
use hyper::header::{HeaderValue, ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_SECURITY_POLICY, CONTENT_TYPE, HOST, RANGE, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use regie_medias::{genre, plage};
use std::convert::Infallible;
use std::io;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::{spawn_blocking, JoinSet};
use tokio::time::{sleep, timeout};

/// Au-delà, les connexions attendent leur tour hors du serveur.
const CONNEXIONS_MAX: usize = 16;
const ENTETES_OCTETS: usize = 16 * 1024;
const ENTETES_MAX: usize = 64;
/// Entre deux regards sur l'arrêt.
const PAS: Duration = Duration::from_millis(100);
/// Pour une lecture que le disque ne rend pas : elle finit seule, sans personne pour la recevoir.
const DERNIERES_LECTURES: Duration = Duration::from_millis(200);

/// Réglables pour les essais seulement.
#[derive(Clone, Copy)]
pub(crate) struct Delais {
    /// Pour envoyer sa demande. Court : c'est tout ce qu'un inconnu sans l'adresse peut occuper d'une place.
    pub demande: Duration,
    pub blocage: Duration,
}

pub(crate) const DELAIS: Delais = Delais { demande: Duration::from_secs(5), blocage: Duration::from_secs(30) };

pub struct Envoi {
    /// Au hasard : qui ne l'a pas ne reçoit rien.
    pub jeton: String,
    pub fichiers: Vec<Fichier>,
    pub legendes: Vec<Legende>,
    /// RFC 3339 ; la page l'écrit à l'heure du téléphone.
    pub ferme_le: String,
}

struct Salle {
    hote: String,
    racine: String,
    page: Bytes,
    fichiers: Vec<Fichier>,
    /// Partis en entier, d'un seul tenant.
    pris: Vec<AtomicBool>,
    vue: AtomicBool,
    quand_vue: Box<dyn Fn() + Send + Sync>,
}

enum Voulu {
    Page,
    Fichier(usize),
}

/// La seule adresse à laquelle l'envoi répond.
pub fn adresse(ecoute: &TcpListener, jeton: &str) -> io::Result<String> {
    Ok(format!("http://{}/{jeton}/", ecoute.local_addr()?))
}

/// Répond tant que `continuer` le dit, et rend la main moins d'une demi-seconde après, téléchargements coupés et port rendu.
/// `quand_vue` : la page vient de s'ouvrir pour la première fois. Rend le nombre de fichiers pris.
pub fn servir(ecoute: TcpListener, envoi: Envoi, continuer: impl Fn() -> bool, quand_vue: impl Fn() + Send + Sync + 'static) -> io::Result<usize> {
    servir_avec(DELAIS, ecoute, envoi, continuer, quand_vue)
}

pub(crate) fn servir_avec(delais: Delais, ecoute: TcpListener, envoi: Envoi, continuer: impl Fn() -> bool, quand_vue: impl Fn() + Send + Sync + 'static) -> io::Result<usize> {
    ecoute.set_nonblocking(true)?;
    let salle = Arc::new(Salle {
        hote: ecoute.local_addr()?.to_string(),
        racine: format!("/{}/", envoi.jeton),
        page: page::ecrire(&envoi).into(),
        pris: envoi.fichiers.iter().map(|_| AtomicBool::new(false)).collect(),
        fichiers: envoi.fichiers,
        vue: AtomicBool::new(false),
        quand_vue: Box::new(quand_vue),
    });
    // Un seul fil pour toutes les connexions : à son arrêt, aucune ne lui survit.
    let moteur = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let accueil = moteur.block_on(accueillir(delais, ecoute, &salle, continuer));
    moteur.shutdown_timeout(DERNIERES_LECTURES);
    accueil.map(|()| salle.pris.iter().filter(|p| p.load(Ordering::Relaxed)).count())
}

async fn accueillir(delais: Delais, ecoute: TcpListener, salle: &Arc<Salle>, continuer: impl Fn() -> bool) -> io::Result<()> {
    let ecoute = tokio::net::TcpListener::from_std(ecoute)?;
    let mut connexions = JoinSet::new();
    while continuer() {
        if connexions.len() >= CONNEXIONS_MAX {
            // Une place libérée ou non, on regarde l'arrêt à chaque tour.
            let _place = timeout(PAS, connexions.join_next()).await;
            continue;
        }
        match timeout(PAS, ecoute.accept()).await {
            Err(_) => {}
            Ok(Ok((flux, _))) => {
                connexions.spawn(converser(delais, Connexion::new(flux, delais.blocage), Arc::clone(salle)));
            }
            Ok(Err(panne)) => {
                eprintln!("connexion refusée pendant l'envoi : {:?}", panne.kind());
                sleep(PAS).await;
            }
        }
        while connexions.try_join_next().is_some() {}
    }
    drop(ecoute);
    connexions.shutdown().await;
    Ok(())
}

async fn converser(delais: Delais, connexion: Connexion, salle: Arc<Salle>) {
    let service = service_fn(move |demande| repondre(Arc::clone(&salle), demande));
    let mut regles = http1::Builder::new();
    // Une demande par connexion : sinon, un inconnu garderait les seize places en redemandant sans fin une page absente.
    regles.keep_alive(false).timer(TokioTimer::new()).header_read_timeout(delais.demande).max_buf_size(ENTETES_OCTETS).max_headers(ENTETES_MAX);
    // Rien dans les traces : un téléphone qui s'en va est normal, et un inconnu les remplirait.
    let _fin = regles.serve_connection(TokioIo::new(connexion), service).await;
}

async fn repondre(salle: Arc<Salle>, demande: Request<Incoming>) -> Result<Response<Corps>, Infallible> {
    let entier = *demande.method() == Method::GET;
    Ok(match salle.trouver(&demande) {
        Some(Voulu::Page) => {
            if entier && !salle.vue.swap(true, Ordering::Relaxed) {
                // Ailleurs que sur ce fil : ce qui est prévenu peut demander la fermeture de l'envoi, et l'attendre.
                let prevenue = Arc::clone(&salle);
                spawn_blocking(move || (prevenue.quand_vue)());
            }
            let mut reponse = protegee(StatusCode::OK, "text/html; charset=utf-8", Corps::Plein(entier.then(|| salle.page.clone())));
            reponse.headers_mut().insert(CONTENT_LENGTH, salle.page.len().into());
            reponse
        }
        Some(Voulu::Fichier(rang)) => fichier(&salle, rang, demande.headers().get(RANGE), entier).await.unwrap_or_else(absent),
        None => absent(),
    })
}

async fn fichier(salle: &Arc<Salle>, rang: usize, plage: Option<&HeaderValue>, entier: bool) -> Option<Response<Corps>> {
    let a_ouvrir = Arc::clone(salle);
    let ouvert = spawn_blocking(move || a_ouvrir.fichiers.get(rang)?.rouvrir()).await.ok()??;
    let choisi = salle.fichiers.get(rang)?;
    let genre = genre(&choisi.chemin);
    let (statut, debut, longueur) = match plage {
        None => (StatusCode::OK, 0, choisi.octets),
        Some(texte) => match plage::lire(texte.to_str().unwrap_or_default(), choisi.octets) {
            Some((debut, fin)) => (StatusCode::PARTIAL_CONTENT, debut, fin - debut + 1),
            None => {
                let mut reponse = protegee(StatusCode::RANGE_NOT_SATISFIABLE, genre, Corps::Plein(None));
                reponse.headers_mut().insert(CONTENT_RANGE, valeur(format!("bytes */{}", choisi.octets)));
                return Some(reponse);
            }
        },
    };
    let corps = if entier && longueur > 0 {
        let (salle, tout) = (Arc::clone(salle), longueur == choisi.octets);
        Corps::lire(ouvert, debut, longueur, move || {
            if let Some(pris) = salle.pris.get(rang).filter(|_| tout) {
                pris.store(true, Ordering::Relaxed);
            }
        })
    } else {
        Corps::Plein(None)
    };
    let mut reponse = protegee(statut, genre, corps);
    let entetes = reponse.headers_mut();
    entetes.insert(CONTENT_LENGTH, longueur.into());
    entetes.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    entetes.insert(CONTENT_DISPOSITION, valeur(format!("attachment; filename*=UTF-8''{}", utf8_percent_encode(&choisi.nom, NON_ALPHANUMERIC))));
    if statut == StatusCode::PARTIAL_CONTENT {
        entetes.insert(CONTENT_RANGE, valeur(format!("bytes {debut}-{}/{}", debut + longueur - 1, choisi.octets)));
    }
    Some(reponse)
}

impl Salle {
    fn trouver(&self, demande: &Request<Incoming>) -> Option<Voulu> {
        if !matches!(*demande.method(), Method::GET | Method::HEAD) || demande.headers().get(HOST)? != self.hote.as_str() {
            return None;
        }
        let (racine, reste) = demande.uri().path_and_query()?.as_str().split_at_checked(self.racine.len())?;
        // Tous les octets, toujours : le temps de réponse ne dit pas combien sont justes.
        if racine.bytes().zip(self.racine.bytes()).fold(0, |ecart, (a, b)| ecart | (a ^ b)) != 0 {
            return None;
        }
        // Un rang de la liste, jamais un nom reçu.
        let rang = || (0..self.fichiers.len()).find(|rang| reste == format!("f/{rang}")).map(Voulu::Fichier);
        if reste.is_empty() { Some(Voulu::Page) } else { rang() }
    }
}

/// Le même pour tout ce qui n'est pas de l'envoi : rien n'indique ce qui manquait.
fn absent() -> Response<Corps> {
    let mut reponse = Response::new(Corps::Plein(None));
    *reponse.status_mut() = StatusCode::NOT_FOUND;
    reponse
}

fn protegee(statut: StatusCode, genre: &'static str, corps: Corps) -> Response<Corps> {
    let mut reponse = Response::new(corps);
    *reponse.status_mut() = statut;
    let fixes = [(CONTENT_TYPE, genre), (CACHE_CONTROL, "no-store"), (REFERRER_POLICY, "no-referrer"), (X_CONTENT_TYPE_OPTIONS, "nosniff"), (CONTENT_SECURITY_POLICY, REGLES)];
    reponse.headers_mut().extend(fixes.map(|(nom, valeur)| (nom, HeaderValue::from_static(valeur))));
    reponse
}

/// Des chiffres, ou un nom encodé : toujours une valeur permise.
fn valeur(texte: String) -> HeaderValue {
    HeaderValue::try_from(texte).unwrap_or_else(|_| HeaderValue::from_static(""))
}
