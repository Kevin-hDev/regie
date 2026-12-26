//! L'envoi au téléphone, vu des écrans : une page qui s'ouvre, se voit, et porte ce qui a été choisi.
use super::fabrique::attendre;
use super::*;
use regie_formats::{CodeErreur, EnvoiVu, EtatTravail, Evenement, Fait, GenreTravail};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};

impl Banc {
    /// Le réseau d'un essai est cet ordinateur seul.
    pub(super) fn sur(self, reseau: Option<Ipv4Addr>) -> Self {
        let Self { dossier, regie } = self;
        Self { dossier, regie: regie.avec_reseau(Box::new(move || reseau)) }
    }

    pub(super) fn avec_deux_films() -> Self {
        let banc = Self::pret().sur(Some(Ipv4Addr::LOCALHOST));
        banc.poser("videos/lac.mp4", "le lac", 1);
        banc.poser("videos/v0/été.mp4", "l'été", 1);
        banc
    }

    pub(super) fn envoyer(&self, chemins: &[&str], legende_de: Option<&Id>) -> Result<EnvoiVu, Erreur> {
        let fichiers: Vec<Value> = chemins.iter().map(|c| json!({ "type": "source", "source": "s", "chemin": c })).collect();
        match self.agir(json!({ "type": "ouvrir_envoi", "fichiers": fichiers, "legende_de": legende_de }))? {
            Reponse::OuvrirEnvoi(vu) => Ok(vu),
            autre => unreachable!("{autre:?}"),
        }
    }

    pub(super) fn envoi(&self) -> Option<EnvoiVu> {
        let Reponse::Envoi(vu) = self.ok(json!({ "type": "envoi" })) else { unreachable!() };
        vu
    }

    pub(super) fn etats_d_envoi(&self) -> Vec<EtatTravail> {
        self.travaux().into_iter().filter(|t| t.genre == GenreTravail::Envoi).map(|t| t.etat).collect()
    }

    fn page(&self, video: &Id) -> String {
        demander(&self.envoyer(&["lac.mp4"], Some(video)).unwrap().adresse, "").1
    }
}

/// L'hôte et son port, puis le chemin.
pub(super) fn couper(adresse: &str) -> (&str, &str) {
    let reste = adresse.strip_prefix("http://").unwrap();
    reste.split_at(reste.find('/').unwrap())
}

pub(super) fn relier(adresse: &str, suite: &str) -> std::io::Result<TcpStream> {
    let (hote, chemin) = couper(adresse);
    let mut flux = TcpStream::connect(hote)?;
    write!(flux, "GET {chemin}{suite} HTTP/1.1\r\nHost: {hote}\r\n\r\n")?;
    Ok(flux)
}

/// Le statut et le corps.
pub(super) fn demander(adresse: &str, suite: &str) -> (u16, String) {
    let mut recu = String::new();
    relier(adresse, suite).unwrap().read_to_string(&mut recu).unwrap();
    let (tete, corps) = recu.split_once("\r\n\r\n").unwrap();
    (tete.split(' ').nth(1).unwrap().parse().unwrap(), corps.to_owned())
}

/// Plus personne n'écoute, et le port se reprend tout de suite.
pub(super) fn port_rendu(adresse: &str) {
    let hote = couper(adresse).0;
    let ferme = TcpStream::connect(hote).is_err();
    if ferme || cfg!(not(unix)) {
        assert!(ferme);
        TcpListener::bind(hote).unwrap();
        return;
    }
    // Sur Mac, un programme lancé par un autre essai à l'instant où le port s'ouvre en hérite et le garde, sans jamais y répondre.
    let (moi, port) = (std::process::id().to_string(), format!("-iTCP@{hote}"));
    let tenu = std::process::Command::new("/usr/sbin/lsof").args(["-a", "-nP", "-p", &moi, &port, "-sTCP:LISTEN"]).output().unwrap();
    assert!(tenu.stdout.is_empty(), "{}", String::from_utf8_lossy(&tenu.stdout));
}

#[test]
fn un_envoi_s_ouvre_se_voit_se_prend_et_se_ferme() {
    let banc = Banc::avec_deux_films();
    let recu = banc.ecouter();
    let annonces = || recu.try_iter().filter(|e| *e == Evenement::Envoi).count();
    assert_eq!(banc.envoi(), None);
    let avant = crate::horloge::millis();
    let vu = banc.envoyer(&["lac.mp4", "v0/été.mp4"], None).unwrap();
    assert_eq!((vu.fichiers.as_slice(), vu.legende, vu.ouvert), (["lac.mp4".to_owned(), "été.mp4".to_owned()].as_slice(), false, false));
    assert_eq!(Some(&vu.code), regie_telephone::code(&vu.adresse).as_ref());
    let ferme = crate::horloge::instant(&vu.ferme_le).unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    assert!((599_000..=601_000).contains(&(ferme - avant)), "{}", ferme - avant);
    let jeton = couper(&vu.adresse).1.trim_matches('/');
    assert!(vu.adresse.starts_with("http://127.0.0.1:") && jeton.len() == 32);
    assert_eq!((banc.envoi().as_ref(), annonces()), (Some(&vu), 1));

    let (statut, page) = demander(&vu.adresse, "");
    assert!(statut == 200 && page.contains("lac.mp4") && page.contains("été.mp4") && page.contains(&vu.ferme_le) && !page.contains("Copier la légende"));
    attendre("la page vue", || banc.envoi().filter(|e| e.ouvert));
    demander(&vu.adresse, "");
    assert_eq!(demander(&vu.adresse, "f/1"), (200, "l'été".to_owned()));
    assert!(matches!(banc.etats_d_envoi()[..], [EtatTravail::EnCours { .. }]));
    assert_eq!(annonces(), 1);

    let debut = std::time::Instant::now();
    let fermer = json!({ "type": "fermer_envoi" });
    assert_eq!(banc.ok(fermer.clone()), Reponse::FermerEnvoi(Fait { action: None }));
    // Avant de frapper au port : Windows insiste deux secondes sur un port fermé.
    let duree = debut.elapsed();
    port_rendu(&vu.adresse);
    assert!(duree.as_millis() < 1000, "{duree:?}");
    assert_eq!((banc.envoi(), annonces()), (None, 1));
    attendre("la fin du travail", || matches!(banc.etats_d_envoi()[..], [EtatTravail::Fini { .. }]).then_some(()));
    banc.ok(fermer);

    let journal = fs::read_to_string(banc.chemin("ordi/journal.jsonl")).unwrap();
    assert!(journal.contains("envoi_ouvert") && journal.contains("pris 1 sur 2"), "{journal}");
    for secret in [jeton, couper(&vu.adresse).0, "127.0.0.1", "lac.mp4", "été"] {
        assert!(!journal.contains(secret), "{secret}");
    }
}

/// Un signe invisible retourne la suite du nom : « gpj.mp4 » se lirait « 4pm.jpg » sur le téléphone.
#[test]
fn un_nom_qui_se_lirait_a_l_envers_part_remis_a_l_endroit() {
    let banc = Banc::avec_deux_films();
    fs::rename(banc.chemin("videos/lac.mp4"), banc.chemin("videos/lac\u{202e}gpj.mp4")).unwrap();
    let vu = banc.envoyer(&["lac\u{202e}gpj.mp4"], None).unwrap();
    let (_, page) = demander(&vu.adresse, "");
    assert_eq!(vu.fichiers, ["lacgpj.mp4"]);
    assert!(page.contains("<h2>lacgpj.mp4</h2>") && !page.contains('\u{202e}'));
}

#[test]
fn les_legendes_partent_une_fois_chacune_sous_leurs_reseaux() {
    let banc = Banc::avec_deux_films();
    let id = banc.poser_fiches(1).remove(0);
    assert!(!banc.envoyer(&["lac.mp4"], Some(&id)).unwrap().legende);
    let ecrire = |reseau: &str, texte: &str| banc.ok(json!({ "type": "ecrire_legende", "video": id, "reseau": reseau, "texte": texte }));
    let titres = |page: &str| -> Vec<String> { page.split("<h2>").skip(2).map(|b| b.split("</h2>").next().unwrap().to_owned()).collect() };
    ecrire("instagram", "À deux <b>\n#lac");
    assert_eq!(titres(&banc.page(&id)), ["Légende Instagram"]);
    ecrire("youtube", "À deux <b>\n#lac ");
    ecrire("tiktok", "Commune à tous");
    ecrire("facebook", "Seule");
    let page = banc.page(&id);
    assert_eq!(titres(&page), ["Légende TikTok", "Légende Instagram et YouTube", "Légende Facebook"]);
    assert!(page.contains("À deux &lt;b&gt;\n#lac</p>") && banc.envoi().unwrap().legende);

    // Un réseau qui répète la commune n'ajoute rien.
    banc.poser("videos/v0/legende.txt", "Commune à tous\r\n", 1);
    banc.ok(json!({ "type": "relire_sources" }));
    banc.ok(json!({ "type": "designer", "video": id, "role": "legende", "chemin": "v0/legende.txt" }));
    let page = banc.page(&id);
    assert_eq!(titres(&page), ["Légende commune", "Légende Instagram et YouTube", "Légende Facebook"]);
    assert_eq!(page.matches("Commune à tous").count(), 1);

    // Trop grosse pour en être une : le dire, plutôt que d'envoyer la vidéo sans elle.
    banc.poser("videos/v0/legende.txt", "a".repeat(100_000), 2);
    let avant = Some(attendre("la page vue", || banc.envoi().filter(|e| e.ouvert)));
    let refus = banc.envoyer(&["lac.mp4"], Some(&id)).unwrap_err();
    assert!(refus.code == CodeErreur::FichierIllisible && refus.message.contains("légende"));
    assert_eq!(banc.envoi(), avant);
}

#[test]
fn sans_adresse_privee_rien_ne_s_ouvre() {
    let phrase = "Cet ordinateur n'est sur aucun réseau. Connecte-le au même Wi-Fi que ton téléphone, puis recommence.";
    let adresses = [None, Some([8, 8, 8, 8]), Some([169, 254, 1, 1]), Some([100, 64, 0, 1]), Some([172, 32, 0, 1]), Some([0, 0, 0, 0]), Some([224, 0, 0, 251])];
    let refuse = |banc: &Banc| {
        let refus = banc.envoyer(&["lac.mp4"], None).unwrap_err();
        assert_eq!((refus.code, refus.message.as_str()), (CodeErreur::Introuvable, phrase));
        assert_eq!((banc.envoi(), banc.etats_d_envoi().len()), (None, 0));
    };
    let mut banc = Banc::pret();
    banc.poser("videos/lac.mp4", "le lac", 1);
    refuse(&banc);
    for adresse in adresses {
        banc = banc.sur(adresse.map(Ipv4Addr::from));
        refuse(&banc);
    }
}

#[test]
fn un_fichier_hors_de_portee_refuse_tout_et_laisse_l_envoi_en_place() {
    let banc = Banc::avec_deux_films();
    let vu = banc.envoyer(&["lac.mp4"], None).unwrap();
    for (chemin, code) in [("absent.mp4", CodeErreur::Introuvable), ("../ordi/journal.jsonl", CodeErreur::HorsLimites), ("v0", CodeErreur::DemandeInvalide)] {
        assert_eq!(banc.envoyer(&["lac.mp4", chemin], None).unwrap_err().code, code, "{chemin}");
    }
    let inconnue = Id::try_from("inconnue".to_owned()).unwrap();
    assert_eq!(banc.envoyer(&["lac.mp4"], Some(&inconnue)).unwrap_err().code, CodeErreur::Introuvable);
    assert_eq!((banc.envoi().as_ref(), demander(&vu.adresse, "f/0").0), (Some(&vu), 200));
}
