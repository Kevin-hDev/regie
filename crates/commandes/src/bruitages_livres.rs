//! Les bruitages livrés avec Régie, rangés par famille. D'où vient chacun : `bruitages/SOURCES.txt`.
use crate::ecriture::ecrire;
use crate::erreurs::{disque, refus};
use crate::medias::Medias;
use crate::reperes::empreinte;
use regie_formats::{BruitageLivre, CodeErreur, Erreur};
use regie_langues::dit;
use std::path::PathBuf;

pub(crate) struct Livre {
    cle: &'static str,
    pub nom: &'static str,
    famille: &'static str,
    duree_s: f64,
    pub auteur: &'static str,
    /// Vide pour un son calculé pour Régie.
    fichier: &'static str,
    octets: &'static [u8],
}

macro_rules! livre {
    ($famille:expr, $cle:literal, $nom:expr, $duree_s:literal, $auteur:literal, $fichier:literal) => {
        Livre { cle: $cle, nom: $nom, famille: $famille, duree_s: $duree_s, auteur: $auteur, fichier: $fichier, octets: include_bytes!(concat!("../bruitages/", $cle, ".mp3")) }
    };
}

/// Dans l'ordre où l'écran les range : par famille, du plus court au plus long.
fn tous() -> [Livre; 32] {
    let (passages, interface, impacts, reussite) = (dit!("Passages"), dit!("Interface"), dit!("Impacts"), dit!("Réussite"));
    let (erreur, cloches, clavier, batterie) = (dit!("Erreur"), dit!("Cloches"), dit!("Clavier"), dit!("Batterie"));
    [
        livre!(passages, "souffle-court", dit!("Passage d'air court"), 0.42, "Régie", ""),
        livre!(passages, "souffle", dit!("Passage d'air"), 0.8, "Régie", ""),
        livre!(passages, "ressort", dit!("Saut à ressort"), 0.92, "Rafaeljuliani", "Slide_Pulo_Mola.ogg"),
        livre!(passages, "rembobinage", dit!("Rembobinage"), 1.15, "Rafael Tavares Juliani", "Retrocedendo.ogg"),
        livre!(passages, "souffle-grave", dit!("Passage d'air grave"), 1.3, "Régie", ""),
        livre!(passages, "glissando-piano", dit!("Glissando de piano"), 1.47, "Rafael Tavares Juliani", "Deslizando_o_dedo_no_piano.ogg"),
        livre!(passages, "montee", dit!("Montée"), 2.99, "Rafael Tavares Juliani", "Mini_Crescente_Finale.ogg"),
        livre!(interface, "clic", dit!("Clic"), 0.09, "Régie", ""),
        livre!(interface, "pop-aigu", dit!("Pop aigu"), 0.12, "Régie", ""),
        livre!(interface, "pop", dit!("Pop"), 0.16, "Régie", ""),
        livre!(interface, "bip-moniteur", dit!("Bip de moniteur"), 0.17, "samfk360", "Heart_Monitor_Beep--freesound.org.oga"),
        livre!(interface, "bip-court", dit!("Bip très court"), 0.18, "Opensofias", "Thue-Morse_beeps.ogg"),
        livre!(interface, "photo", dit!("Appareil photo"), 0.34, "Régie", ""),
        livre!(interface, "bip", dit!("Bip"), 0.37, "IOII-IOIO-IIOI", "Kba-bleep1.wav"),
        livre!(impacts, "impact-metal", dit!("Impact métallique"), 0.48, "Shawn Eary", "Fake_Metal_Bat.wav"),
        livre!(impacts, "coup-sourd", dit!("Coup sourd"), 0.9, "Régie", ""),
        livre!(impacts, "bong-echo", dit!("Bong avec écho"), 2.12, "Shawn Eary", "Echo_Bong.wav"),
        livre!(impacts, "impact-grave", dit!("Impact grave"), 2.99, "Unfa", "647712_unfa_braam.flac"),
        livre!(reussite, "succes-retro", dit!("Succès rétro"), 0.65, "Rafaeljuliani", "Acerto_efeito_sonoro_retr%C3%B4.oga"),
        livre!(reussite, "succes-court", dit!("Succès court"), 0.89, "Rafael Tavares Juliani", "Mini_Acerto_-_Aten%C3%A7%C3%A3o.ogg"),
        livre!(reussite, "victoire", dit!("Victoire"), 1.51, "Thisik", "Win_sound_effect.wav"),
        livre!(erreur, "erreur-retro", dit!("Erreur rétro"), 0.65, "Rafaeljuliani", "Erro_efeito_sonoro_retr%C3%B4.oga"),
        livre!(erreur, "erreur-piano", dit!("Erreur au piano"), 0.77, "Rafael Tavares Juliani", "Som_de_Erro.ogg"),
        livre!(erreur, "fin-de-partie", dit!("Fin de partie"), 2.36, "Rafaeljuliani", "Fim_efeito_sonoro_retr%C3%B4.oga"),
        livre!(cloches, "sonnette-velo", dit!("Sonnette de vélo"), 1.33, "Soundscape_Leuphana", "Bicycle-bell-1.wav"),
        livre!(cloches, "sonnette-porte", dit!("Sonnette de porte"), 2.73, "Amada44", "Sound_Effect_-_Door_Bell.ogg"),
        livre!(cloches, "carillon", dit!("Carillon électronique"), 2.77, "drb400atx", "Electronic_doorbell.ogg"),
        livre!(cloches, "cloche-synthe", dit!("Cloche de synthèse"), 3.0, "Achim55", "Synthetic_bell_sound.ogg"),
        livre!(clavier, "touche-clavier", dit!("Touche de clavier"), 0.12, "Dustin_Davis", "399603_dustin-davis_typing.wav"),
        livre!(clavier, "frappe-clavier", dit!("Frappe de clavier"), 1.05, "Dustin_Davis", "399603_dustin-davis_typing.wav"),
        livre!(batterie, "ba-dum-tss", dit!("Ba-dum-tss"), 1.34, "eggsandwichent", "Ba_dum_bum_stings.ogg"),
        livre!(batterie, "ba-dum-tss-2", dit!("Ba-dum-tss, deuxième"), 2.15, "eggsandwichent", "Ba_dum_bum_stings.ogg"),
    ]
}

pub(crate) fn trouver(cle: &str) -> Result<Livre, Erreur> {
    tous().into_iter().find(|livre| livre.cle == cle).ok_or_else(|| refus(CodeErreur::Introuvable, dit!("Ce bruitage n'est pas livré avec cette version de Régie. Choisis-en un autre.")))
}

pub(crate) fn lister(medias: &Medias) -> Result<Vec<BruitageLivre>, Erreur> {
    let vue = |livre: Livre| {
        let adresse = medias.adresse(livre.poser(medias)?);
        Ok(BruitageLivre { cle: livre.cle.into(), nom: livre.nom.into(), famille: livre.famille.into(), duree_s: livre.duree_s, adresse })
    };
    tous().into_iter().map(vue).collect()
}

impl Livre {
    /// Son fichier dans le cache, écrit s'il n'y est pas : la page ne lit, et la bibliothèque ne copie, que des fichiers.
    pub(crate) fn poser(&self, medias: &Medias) -> Result<PathBuf, Erreur> {
        let cle = empreinte(self.octets);
        match medias.cache.trouver(&cle, "mp3") {
            Some(la) => {
                medias.cache.servi(&la);
                Ok(la)
            }
            None => medias.cache.fabriquer(&cle, "mp3", |place| ecrire(place, self.octets)).map_err(disque),
        }
    }

    /// La page où il a été trouvé.
    pub(crate) fn page(&self) -> String {
        if self.fichier.is_empty() { String::new() } else { format!("https://commons.wikimedia.org/wiki/File:{}", self.fichier) }
    }
}
