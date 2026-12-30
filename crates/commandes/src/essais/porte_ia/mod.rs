//! La porte des IA, par la vraie connexion : ce qu'elle rend, ce qu'elle refuse, et qui peut s'en servir.
mod a_faire;
mod guide;
mod attaques;
#[cfg(unix)]
mod claude;
mod degats;
mod dossier;
mod droits;
mod ecritures;
mod editeur;
mod export_dossier;
mod interrupteur;
mod lectures;
mod lots;
mod montage;
mod montage_habille;
mod montage_page;
#[cfg(unix)]
mod metricool;
mod reprises;
mod sons;
mod styles_prets;

use super::*;
use regie_formats::{AdressePorte, Evenement, PorteIaVue, RetourIa, VERSION_PORTE_IA};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PROGRAMME: &str = "/Applications/Régie.app/Contents/MacOS/regie";

struct Porte {
    dossier: TempDir,
    regie: Arc<Regie>,
    annonces: Arc<Mutex<Vec<Evenement>>>,
}

impl Porte {
    /// Ce que fait l'appli à son lancement.
    fn lancer(Banc { dossier, regie }: Banc) -> Self {
        let regie = Arc::new(regie.avec_programme_ia(PROGRAMME.into()));
        let annonces = Arc::<Mutex<Vec<Evenement>>>::default();
        let recues = Arc::clone(&annonces);
        regie.ecouter(Box::new(move |evenement| recues.lock().unwrap().push(evenement)));
        regie.reprendre_porte_ia();
        Self { dossier, regie, annonces }
    }

    fn ouverte(banc: Banc) -> Self {
        let porte = Self::lancer(banc);
        porte.basculer(true);
        porte
    }

    /// Ferme Régie puis la relance, sans toucher à l'interrupteur.
    fn relancer(self) -> Self {
        self.regie.fermer();
        Self::lancer(Banc { regie: ouvrir(self.dossier.path(), "ordi"), dossier: self.dossier })
    }

    fn agir(&self, valeur: Value) -> Result<Reponse, Erreur> {
        self.regie.agir(action(valeur))
    }

    fn ok(&self, valeur: Value) -> Reponse {
        self.agir(valeur).unwrap()
    }

    fn basculer(&self, ouverte: bool) -> PorteIaVue {
        let Reponse::OuvrirPorteIa(vue) = self.ok(json!({ "type": "ouvrir_porte_ia", "ouverte": ouverte })) else { unreachable!() };
        vue
    }

    fn vue(&self) -> PorteIaVue {
        let Reponse::PorteIa(vue) = self.ok(json!({ "type": "porte_ia" })) else { unreachable!() };
        vue
    }

    fn chemin(&self, relatif: &str) -> PathBuf {
        dunce::canonicalize(self.dossier.path()).unwrap().join(relatif)
    }

    fn fiche(&self, id: &Id) -> Fiche {
        serde_json::from_slice(&fs::read(self.chemin(&format!("Regie/Données de Régie/fiches/{id}.json"))).unwrap()).unwrap()
    }

    fn historique(&self) -> Vec<regie_formats::ActionPassee> {
        let Reponse::Historique(actions) = self.ok(json!({ "type": "historique", "video": null })) else { unreachable!() };
        actions
    }

    fn fichier(&self) -> PathBuf {
        self.chemin("ordi/porte.json")
    }

    fn adresse(&self) -> AdressePorte {
        serde_json::from_slice(&fs::read(self.fichier()).unwrap()).unwrap()
    }

    fn demander(&self, demande: Value) -> Result<Value, String> {
        demander_a(&self.adresse(), &demande).unwrap()
    }

    fn lire(&self, demande: Value) -> Value {
        self.demander(demande.clone()).unwrap_or_else(|refus| unreachable!("{demande} : {refus}"))
    }

    fn refus(&self, demande: Value) -> String {
        self.demander(demande).unwrap_err()
    }
}

const SALUT: &str = "{\"hasard\":\"un hasard\"}\n";

fn relier(port: u16) -> TcpStream {
    let flux = TcpStream::connect(("127.0.0.1", port)).unwrap();
    flux.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    flux
}

/// Relié, la preuve de Régie déjà reçue.
fn saluer(port: u16) -> TcpStream {
    let mut flux = relier(port);
    flux.write_all(SALUT.as_bytes()).unwrap();
    BufReader::new(&flux).read_line(&mut String::new()).unwrap();
    flux
}

/// Tout ce que la porte répond à ces octets avant de fermer.
fn envoyer(port: u16, octets: &[u8]) -> Vec<u8> {
    ecouter_apres(saluer(port), octets)
}

fn ecouter_apres(mut flux: TcpStream, octets: &[u8]) -> Vec<u8> {
    // La porte peut fermer avant d'avoir tout reçu : c'est ce que certains essais attendent.
    let _coupee = flux.write_all(octets);
    let mut recu = Vec::new();
    let _coupee = flux.read_to_end(&mut recu);
    recu
}

/// `None` : la porte n'a rien dit.
fn demander_a(adresse: &AdressePorte, demande: &Value) -> Option<Result<Value, String>> {
    let lettre = json!({ "version": adresse.version, "jeton": adresse.jeton, "demande": demande });
    let recu = envoyer(adresse.port, format!("{lettre}\n").as_bytes());
    (!recu.is_empty()).then(|| match serde_json::from_slice(&recu).unwrap() {
        RetourIa::Donnees(donnees) => Ok(donnees),
        RetourIa::Refus(refus) => Err(refus),
    })
}
