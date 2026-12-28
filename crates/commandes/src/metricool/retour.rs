//! Le retour de l'utilisateur : son navigateur revient sur une adresse que seul cet ordinateur entend, le temps de la connexion.
use regie_langues::dit;
use crate::erreurs::{disque, refus};
use crate::travaux::Suivi;
use regie_formats::{CodeErreur, Erreur};
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream};
use std::thread::sleep;
use std::time::{Duration, Instant};

const CHEMIN: &str = "/metricool";
/// Le temps de retrouver son mot de passe et de répondre.
const ATTENTE: Duration = Duration::from_secs(5 * 60);
const PAUSE: Duration = Duration::from_millis(50);
/// Un navigateur ouvre parfois une ligne sans rien y dire : elle ne retient pas les autres.
const PAR_LIGNE: Duration = Duration::from_secs(1);
const DEMANDE_MAX: usize = 8 * 1024;
const CODE_CARACTERES: usize = 4_000;

pub(super) struct Retour {
    ecoutes: Vec<TcpListener>,
    /// Où l'utilisateur peut revenir, dans l'ordre où les proposer : certains services n'acceptent que le numéro, d'autres que le nom.
    pub adresses: Vec<String>,
}

impl Retour {
    pub(super) fn ouvrir() -> Result<Self, Erreur> {
        let ecoute = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(disque)?;
        let port = ecoute.local_addr().map_err(disque)?.port();
        let (mut ecoutes, mut hotes) = (vec![ecoute], vec!["127.0.0.1"]);
        // Un navigateur cherche `localhost` en IPv6 d'abord. Sans cette place, un autre compte de l'ordinateur y entendrait la réponse.
        if let Ok(ecoute) = TcpListener::bind((Ipv6Addr::LOCALHOST, port)) {
            ecoutes.push(ecoute);
            hotes.push("localhost");
        }
        for ecoute in &ecoutes {
            ecoute.set_nonblocking(true).map_err(disque)?;
        }
        Ok(Self { ecoutes, adresses: hotes.iter().map(|hote| format!("http://{hote}:{port}{CHEMIN}")).collect() })
    }

    /// Le code que Metricool a confié au navigateur. Une réponse sans le bon `etat` ne compte pas, et n'arrête pas l'attente.
    pub(super) fn attendre(&self, etat: &str, suivi: &Suivi<'_>) -> Result<String, Erreur> {
        let depart = Instant::now();
        while depart.elapsed() < ATTENTE {
            suivi.continuer()?;
            match self.ecoutes.iter().find_map(|ecoute| ecoute.accept().ok()) {
                Some((ligne, _)) => {
                    if let Some(reponse) = recevoir(ligne, etat) {
                        return reponse;
                    }
                }
                None => sleep(PAUSE),
            }
        }
        Err(refus(CodeErreur::Occupe, dit!("Régie n'a pas reçu ta réponse dans le navigateur. Recommence quand tu veux.")))
    }
}

/// None : rien d'utile n'est arrivé par cette ligne.
fn recevoir(mut ligne: TcpStream, etat: &str) -> Option<Result<String, Erreur>> {
    let demande = lire(&mut ligne)?;
    let cible = demande.strip_prefix("GET ")?.split(' ').next()?;
    let (chemin, questions) = cible.split_once('?').unwrap_or((cible, ""));
    if chemin != CHEMIN {
        repondre(&mut ligne, "404 Not Found", dit!("Il n'y a rien ici."));
        return None;
    }
    let lue = |voulu: &str| form_urlencoded::parse(questions.as_bytes()).find(|(nom, _)| nom == voulu).map(|(_, valeur)| valeur.into_owned());
    if lue("state").as_deref() != Some(etat) {
        repondre(&mut ligne, "400 Bad Request", dit!("Cette page ne répond pas à la demande de Régie. Reprends la connexion depuis Régie."));
        return None;
    }
    let code = lue("code").filter(|c| !c.is_empty() && c.len() <= CODE_CARACTERES && c.bytes().all(|o| o.is_ascii_graphic()));
    match code {
        Some(code) => {
            repondre(&mut ligne, "200 OK", dit!("Reviens à Régie, qui finit la connexion. Tu peux fermer cette page."));
            Some(Ok(code))
        }
        None => {
            repondre(&mut ligne, "200 OK", dit!("Régie n'est pas connectée à Metricool. Tu peux fermer cette page."));
            Some(Err(refus(CodeErreur::DemandeInvalide, dit!("Metricool n'a pas donné l'accès à Régie. Si tu as refusé par erreur, recommence."))))
        }
    }
}

fn lire(ligne: &mut TcpStream) -> Option<String> {
    ligne.set_nonblocking(false).ok()?;
    ligne.set_read_timeout(Some(PAR_LIGNE)).ok()?;
    ligne.set_write_timeout(Some(PAR_LIGNE)).ok()?;
    let (depart, mut recu, mut tampon) = (Instant::now(), Vec::new(), [0; 1024]);
    while !recu.windows(4).any(|fin| fin == b"\r\n\r\n") {
        if recu.len() > DEMANDE_MAX || depart.elapsed() > PAR_LIGNE {
            return None;
        }
        match ligne.read(&mut tampon) {
            Ok(0) => return None,
            Ok(lus) => recu.extend_from_slice(tampon.get(..lus)?),
            Err(panne) if panne.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    String::from_utf8(recu).ok()
}

/// La page ne reprend rien de ce qu'elle a reçu : personne n'y fait écrire autre chose.
fn repondre(ligne: &mut TcpStream, code: &str, phrase: &str) {
    let langue = regie_langues::courante().code();
    let page = format!("<!doctype html><html lang=\"{langue}\"><meta charset=\"utf-8\"><title>Régie</title><style>body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#1c1c1e;color:#f2f2f7;font:17px/1.5 system-ui,sans-serif}}p{{max-width:32rem;padding:2rem;text-align:center}}</style><p>{phrase}</p></html>");
    let entete = format!("HTTP/1.1 {code}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nConnection: close\r\n\r\n", page.len());
    if ligne.write_all(entete.as_bytes()).and_then(|()| ligne.write_all(page.as_bytes())).is_err() {
        // La connexion continue : seule cette page manque, et Régie dit elle-même où elle en est.
        eprintln!("La page de retour de Metricool n'est pas arrivée au navigateur.");
    }
}
