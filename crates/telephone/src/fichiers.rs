//! Un fichier envoyé au fil de l'eau : deux morceaux en mémoire au plus, quelle que soit sa taille.
use hyper::body::{Body, Bytes, Frame, SizeHint};
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::pin::Pin;
use std::task::{ready, Context, Poll};
use std::time::SystemTime;
use tokio::sync::mpsc::{channel, Receiver, Sender};

const MORCEAU: u64 = 64 * 1024;

pub struct Fichier {
    /// Réel : liens résolus.
    pub chemin: PathBuf,
    pub nom: String,
    /// Ce qu'il était quand l'utilisateur l'a choisi.
    pub octets: u64,
    pub modifie: SystemTime,
}

impl Fichier {
    /// `None` s'il a changé, s'il est parti ou s'il est devenu un lien : le téléphone ne reçoit que ce qui a été choisi.
    pub(crate) fn rouvrir(&self) -> Option<File> {
        let le_meme = |infos: &Metadata| infos.is_file() && infos.len() == self.octets && infos.modified().unwrap_or(SystemTime::UNIX_EPOCH) == self.modifie;
        // Avant d'ouvrir : ouvrir un tube nommé bloquerait le fil. Puis sur ce qui est ouvert : il a pu changer entre les deux.
        fs::symlink_metadata(&self.chemin).ok().filter(le_meme)?;
        File::open(&self.chemin).ok().filter(|ouvert| ouvert.metadata().is_ok_and(|infos| le_meme(&infos)))
    }
}

pub(crate) enum Corps {
    Plein(Option<Bytes>),
    Morceaux { recus: Receiver<io::Result<Bytes>>, reste: u64 },
}

impl Corps {
    /// `entier` : appelé quand le dernier octet est parti. À appeler dans le moteur du serveur.
    pub(crate) fn lire(fichier: File, debut: u64, longueur: u64, entier: impl FnOnce() + Send + 'static) -> Self {
        let (donner, recus) = channel(1);
        tokio::task::spawn_blocking(move || match envoyer(fichier, debut, longueur, &donner) {
            Ok(true) => entier(),
            // Le téléphone est parti.
            Ok(false) => {}
            Err(panne) => {
                eprintln!("envoi interrompu, fichier illisible : {:?}", panne.kind());
                // Coupe la connexion : un fichier tronqué ne passe pas pour entier. Si plus personne n'écoute, elle l'est déjà.
                let _deja_coupee = donner.blocking_send(Err(panne));
            }
        });
        Self::Morceaux { recus, reste: longueur }
    }
}

fn envoyer(mut fichier: File, debut: u64, mut reste: u64, donner: &Sender<io::Result<Bytes>>) -> io::Result<bool> {
    fichier.seek(SeekFrom::Start(debut))?;
    while reste > 0 {
        let mut morceau = vec![0; reste.min(MORCEAU) as usize];
        fichier.read_exact(&mut morceau)?;
        reste -= morceau.len() as u64;
        if donner.blocking_send(Ok(morceau.into())).is_err() {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Body for Corps {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(mut self: Pin<&mut Self>, contexte: &mut Context<'_>) -> Poll<Option<io::Result<Frame<Bytes>>>> {
        let morceau = match &mut *self {
            Self::Plein(octets) => octets.take().map(Ok),
            Self::Morceaux { recus, reste } => {
                let recu = ready!(recus.poll_recv(contexte));
                *reste -= recu.as_ref().and_then(|r| r.as_ref().ok()).map_or(0, |m| m.len() as u64);
                recu
            }
        };
        Poll::Ready(morceau.map(|m| m.map(Frame::data)))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(match self {
            Self::Plein(octets) => octets.as_ref().map_or(0, |o| o.len() as u64),
            Self::Morceaux { reste, .. } => *reste,
        })
    }
}
