//! L'adresse de cet ordinateur sur son réseau local, pour l'envoi au téléphone.
use regie_commandes::Regie;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// L'adresse de groupe où les appareils d'un même réseau s'annoncent : elle ne mène jamais plus loin que lui.
const RESEAU_LOCAL: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
/// Réservée aux exemples, donc à personne : seule la route par défaut y mène.
const AILLEURS: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_reseau(Box::new(|| passer_par(RESEAU_LOCAL).or_else(|| passer_par(AILLEURS))))
}

/// L'adresse privée par laquelle cet ordinateur joindrait `but`. Rien n'est envoyé : relier cette sorte de prise ne fait que choisir la route.
/// Sans réseau, aucune route : ce n'est pas une panne.
fn passer_par(but: Ipv4Addr) -> Option<Ipv4Addr> {
    let prise = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    prise.connect((but, 9)).ok()?;
    match prise.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if ip.is_private() => Some(ip),
        _ => None,
    }
}
