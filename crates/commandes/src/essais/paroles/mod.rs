//! Les paroles, avec le vrai FFmpeg, et un faux whisper et un faux curl qui font ce que les vrais font.
mod corriger;
mod coupures;
mod ecouter;
mod exporter;
mod garder;
mod lire;
mod modele;
mod pendant;
mod raccourcir;
mod rechercher;
mod reel;
pub(super) mod sous_titres;

use super::fabrique::attendre;
use super::plateau::{media, programmes, script};
use super::*;
use crate::ModeleAttendu;
use regie_formats::{EcouteVue, EtatTravail, Fait, OutilEcoute, Paroles, ParolesVues, Travail};

const FILM: &str = "clips/film/film.mp4";
pub(super) const NOM: &str = "ggml-large-v3-turbo.bin";

/// Note ses arguments et son numéro, dit son avancée, attend tant que `bloque` existe, puis rend `resultat.json`, ou `2.json` si la
/// deuxième écoute a le sien. Le son reçu reste dans `entendu.wav`, et dans `2.wav`.
pub(super) const WHISPER: &str = r#"echo "$@" >> '{faux}/ecoutes'
rang=$(grep -c '' '{faux}/ecoutes')
echo $$ > '{faux}/numero'
echo 'whisper_print_progress_callback: progress =  15%' >&2
while [ -e '{faux}/bloque' ]; do sleep 0.02; done
[ -e '{faux}/echoue' ] && exit 11
cp ecoute.wav '{faux}/entendu.wav'
cp ecoute.wav '{faux}/'$rang.wav
if [ -e '{faux}/'$rang.json ]; then cp '{faux}/'$rang.json ecoute.json; else cp '{faux}/resultat.json' ecoute.json; fi"#;

/// Reprend où le fichier s'arrête, et comme le vrai échoue s'il n'y a plus rien à envoyer. `coupe` : la connexion se perd après
/// cent octets. `bloque` : elle s'endort là.
const CURL: &str = r#"echo "$@" >> '{faux}/appels'
echo $$ > '{faux}/numero'
sortie='ggml-large-v3-turbo.bin.partiel'
deja() { if [ -e "$sortie" ]; then wc -c < "$sortie" | tr -d ' '; else echo 0; fi; }
suite() { tail -c +$(($(deja) + 1)) '{faux}/serveur'; }
[ $(deja) -ge $(wc -c < '{faux}/serveur') ] && exit 22
if [ -e '{faux}/coupe' ] || [ -e '{faux}/bloque' ]; then suite | head -c 100 > '{faux}/bout'; cat '{faux}/bout' >> "$sortie"; fi
[ -e '{faux}/coupe' ] && exit 18
while [ -e '{faux}/bloque' ]; do sleep 0.02; done
suite > '{faux}/bout'
cat '{faux}/bout' >> "$sortie""#;

pub(super) fn contenu_du_modele() -> Vec<u8> {
    (0..5_000_u32).map(|i| (i * i % 251) as u8).collect()
}

/// Un modèle minuscule, à la place du vrai.
pub(super) fn attendu() -> ModeleAttendu {
    let contenu = contenu_du_modele();
    ModeleAttendu { octets: contenu.len() as u64, empreinte: crate::reperes::empreinte(&contenu), adresse: "https://exemple.invalid/modele.bin".into(), ..Default::default() }
}

struct Scene {
    banc: Banc,
    /// La vidéo « film » : deux secondes, avec du son.
    id: Id,
    /// Où vivent les faux programmes, et ce qu'on leur laisse pour changer leur conduite.
    faux: TempDir,
}

/// Ce que whisper écrit : `(début, fin, jetons)` en millisecondes, chaque jeton avec ses propres instants.
pub(super) type Segment<'t> = (i64, i64, &'t [(&'t [u8], i64, i64)]);

pub(super) fn resultat(langue: &str, segments: &[Segment<'_>]) -> Vec<u8> {
    let texte = |octets: &[u8]| octets.iter().flat_map(|o| if matches!(o, b'"' | b'\\') { vec![b'\\', *o] } else { vec![*o] }).collect::<Vec<u8>>();
    let objet = |de: i64, a: i64, contenu: Vec<u8>, reste: Vec<u8>| [format!("{{\"offsets\":{{\"from\":{de},\"to\":{a}}},\"text\":\"").into_bytes(), contenu, b"\"".to_vec(), reste, b"}".to_vec()].concat();
    let segments: Vec<_> = segments.iter().map(|(de, a, jetons)| {
        let entier: Vec<u8> = jetons.iter().filter(|(t, ..)| !t.starts_with(b"[_")).flat_map(|(t, ..)| texte(t)).collect();
        let jetons = jetons.iter().map(|(t, de, a)| objet(*de, *a, texte(t), Vec::new())).collect::<Vec<_>>().join(&b","[..]);
        objet(*de, *a, entier, [&b",\"tokens\":["[..], &jetons, b"]"].concat())
    }).collect();
    [format!("{{\"systeminfo\":\"x\",\"result\":{{\"language\":\"{langue}\"}},\"transcription\":[").as_bytes(), &segments.join(&b","[..]), b"]}"].concat()
}

/// Deux phrases : « Bonjour à tous. » de 0,1 à 0,9 s, « On plante des radis. » de 1,0 à 1,9 s.
fn deux_phrases() -> Vec<u8> {
    resultat("fr", &[
        (100, 900, &[(b"[_BEG_]", 0, 0), (b" Bonjour", 100, 500), (" à".as_bytes(), 500, 600), (b" tous", 600, 900), (b".", 900, 900)]),
        (1000, 1900, &[(b" On", 1000, 1200), (b" plante", 1200, 1500), (b" des", 1500, 1600), (b" rad", 1600, 1700), (b"is", 1700, 1900), (b".", 1900, 1900)]),
    ])
}

impl Scene {
    fn sans_modele() -> Self {
        Self::avec(|_| ())
    }

    fn prete() -> Self {
        let scene = Self::sans_modele();
        fs::create_dir_all(scene.banc.chemin("ordi/modeles")).unwrap();
        fs::write(scene.modele(""), contenu_du_modele()).unwrap();
        scene
    }

    fn avec(retirer: impl FnOnce(&mut Programmes)) -> Self {
        let faux = tempfile::tempdir().unwrap();
        let faire = |nom: &str, lignes: &str| Some(script(&faux.path().join(nom), &lignes.replace("{faux}", faux.path().to_str().unwrap())));
        let mut programmes = Programmes { whisper: faire("whisper-cli", WHISPER), curl: faire("curl", CURL), ..programmes() };
        retirer(&mut programmes);
        fs::write(faux.path().join("resultat.json"), deux_phrases()).unwrap();
        fs::write(faux.path().join("serveur"), contenu_du_modele()).unwrap();
        let Banc { dossier, regie } = Banc::avec(programmes);
        let banc = Banc { dossier, regie: regie.avec_modele(attendu()) };
        banc.poser(FILM, media("film.mp4"), 0);
        banc.ajouter("clips", "dossier");
        let id = banc.fiches()["film"].id.clone();
        Self { banc, id, faux }
    }

    fn faux(&self, nom: &str) -> PathBuf {
        self.faux.path().join(nom)
    }

    /// `coupe`, `bloque`, `echoue`.
    fn regler(&self, conduite: &str) {
        fs::write(self.faux(conduite), "").unwrap();
    }

    fn deregler(&self, conduite: &str) {
        fs::remove_file(self.faux(conduite)).unwrap();
    }

    /// Le faux programme est lancé, et le précédent numéro oublié.
    fn attendre_le_programme(&self) -> PathBuf {
        let numero = self.faux("numero");
        attendre("le programme", || fs::read_to_string(&numero).ok().filter(|n| n.ends_with('\n')));
        numero
    }

    fn modele(&self, suite: &str) -> PathBuf {
        self.banc.chemin(&format!("ordi/modeles/{NOM}{suite}"))
    }

    /// Ce qui est dans le dossier du modèle : rien de passage ne doit y rester.
    fn rangement(&self) -> Vec<String> {
        let mut noms: Vec<String> = fs::read_dir(self.banc.chemin("ordi/modeles")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        noms.sort();
        noms
    }

    fn entendra(&self, resultat: Vec<u8>) {
        fs::write(self.faux("resultat.json"), resultat).unwrap();
    }

    fn ecouter(&self) -> Result<Travail, Erreur> {
        self.travail(json!({ "type": "ecouter", "video": self.id, "langue": null }))
    }

    fn travail(&self, demande: Value) -> Result<Travail, Erreur> {
        match self.banc.agir(demande)? {
            Reponse::Ecouter(t) | Reponse::TelechargerModele(t) | Reponse::ChoisirModele(t) => Ok(t),
            autre => unreachable!("{autre:?}"),
        }
    }

    fn fin(&self, travail: Result<Travail, Erreur>) -> EtatTravail {
        let travail = travail.unwrap();
        if matches!(travail.etat, EtatTravail::Fini { .. }) { travail.etat } else { self.banc.fin(&travail.id) }
    }

    fn ecoutee(self) -> Self {
        self.reecouter();
        self
    }

    fn reecouter(&self) {
        assert_eq!(self.fin(self.ecouter()), EtatTravail::Fini { adresse: None });
    }

    fn vues(&self) -> ParolesVues {
        let Reponse::Paroles(p) = self.banc.ok(json!({ "type": "paroles", "video": self.id })) else { unreachable!() };
        p
    }

    fn ecoute(&self) -> EcouteVue {
        self.vues().ecoute.unwrap()
    }

    fn textes(&self) -> Vec<String> {
        self.vues().ecoute.into_iter().flat_map(|e| e.phrases).map(|p| p.texte()).collect()
    }

    fn corriger(&self, rang: usize, texte: &str) -> Result<Fait, Erreur> {
        let phrase = self.ecoute().phrases.remove(rang);
        self.recrire(&phrase.id, &phrase.texte(), texte)
    }

    fn recrire(&self, phrase: &Id, avant: &str, texte: &str) -> Result<Fait, Erreur> {
        match self.banc.agir(json!({ "type": "corriger_phrase", "video": self.id, "phrase": phrase, "avant": avant, "texte": texte }))? {
            Reponse::CorrigerPhrase(fait) => Ok(fait),
            autre => unreachable!("{autre:?}"),
        }
    }

    fn fichier(&self) -> PathBuf {
        self.banc.chemin(&format!("Regie/Données de Régie/paroles/{}.json", self.id))
    }

    fn gardees(&self) -> Paroles {
        serde_json::from_slice(&fs::read(self.fichier()).unwrap()).unwrap()
    }

    fn outil(&self) -> OutilEcoute {
        let Reponse::OutilEcoute(o) = self.banc.ok(json!({ "type": "outil_ecoute" })) else { unreachable!() };
        o
    }
}

fn refuse<T: std::fmt::Debug>(rendu: Result<T, Erreur>, phrase: &str) -> regie_formats::CodeErreur {
    let refus = rendu.unwrap_err();
    assert_eq!(refus.message, phrase);
    refus.code
}

fn echec(phrase: &str) -> EtatTravail {
    EtatTravail::Echec { message: phrase.into() }
}
