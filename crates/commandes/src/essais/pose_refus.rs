//! Ce que la pose refuse, et ce qu'elle laisse derrière elle quand elle ne va pas au bout : rien.
use super::fabrique::attendre;
use super::plateau::{ffmpeg_sans_place, script};
use super::studio::{partie, piste, Studio};
use super::*;
use crate::pose::place_libre;
use regie_formats::{CodeErreur, EtatTravail, Partie, Piste, Volume};
use std::process::Command;

const VOIX: &str = "sine=f=1000:r=48000,volume=0.5";
const MUET: &str = "Aucune musique ne s'entend : tout est muet à cet endroit, ou placé après la fin de la vidéo.";

/// Le vrai FFmpeg, sauf pour la commande qui contient `motif` : là, `lignes` passe avant. Chacun note son numéro.
fn piege(studio: &mut Studio, motif: &str, lignes: &str) -> PathBuf {
    let (faux, numeros) = (studio.banc.chemin("ffmpeg"), studio.banc.chemin("numeros"));
    fs::write(&numeros, "").unwrap();
    let vrai = "/opt/homebrew/bin/ffmpeg";
    studio.programmes.ffmpeg = Some(script(&faux, &format!("echo $$ >> '{}'\ncase \"$*\" in *{motif}*)\n{lignes}\n;; esac\nexec {vrai} \"$@\"", numeros.display())));
    numeros
}

fn aucun_vivant(numeros: &Path) {
    for numero in fs::read_to_string(numeros).unwrap().lines() {
        assert!(!Command::new("/bin/kill").args(["-0", numero]).stderr(std::process::Stdio::null()).status().unwrap().success(), "{numero} tourne encore");
    }
}

fn entiere(studio: &mut Studio) -> Vec<Piste> {
    let note = studio.morceau("la", "sine=f=440:r=48000:d=200");
    vec![piste(vec![partie(&note, 0.0)])]
}

#[test]
fn chaque_refus_dit_sa_phrase_et_ne_laisse_rien() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 3.0, VOIX);
    let note = studio.morceau("la", "sine=f=440:r=48000:d=4");
    let basse = studio.morceau("silence", "anullsrc=r=48000:cl=stereo,atrim=end=4");
    let seule = |partie: Partie| vec![piste(vec![partie])];

    studio.refuse(&video, &[], MUET);
    studio.refuse(&video, &seule(partie(&note, 3.5)), MUET);
    studio.refuse(&video, &seule(partie(&basse, 0.0)), MUET);
    studio.refuse(&video, &[Piste { coupee: true, ..piste(vec![partie(&note, 0.0)]) }], MUET);
    studio.refuse(&video, &seule(Partie { depart_s: 4.2, ..partie(&note, 0.0) }), "« Titre la » : le départ choisi est après la fin du morceau.");
    studio.refuse(&video, &seule(partie(&nouvel_id(), 0.0)), "Un morceau de cette musique n'est plus dans la bibliothèque. Remplace-le, puis recommence.");

    let perdu = studio.connaitre("perdu", studio.banc.chemin("videos/perdu.wav"));
    studio.refuse(&video, &seule(partie(&perdu, 0.0)), "« Titre perdu » : le fichier de ce morceau n'est plus là. Remplace-le, puis recommence.");
    fs::write(studio.banc.chemin("videos/texte.wav"), "pas un son").unwrap();
    let texte = studio.connaitre("texte", studio.banc.chemin("videos/texte.wav"));
    studio.refuse(&video, &seule(partie(&texte, 0.0)), "« Titre texte » ne se lit pas : ce fichier est abîmé, ou n'est pas un son. Remplace-le, puis recommence.");

    let muette = studio.fabriquer("muette.mov", "-f lavfi -i testsrc2=s=160x90:r=25:d=2 -c:v libx264 -preset ultrafast");
    studio.refuse(&muette, &seule(partie(&note, 0.0)), "Cette vidéo n'a pas de son : la musique ne peut pas être réglée sous la voix.");
    let illisible = studio.banc.chemin("videos/abimee.mov");
    fs::write(&illisible, "pas une vidéo").unwrap();
    studio.refuse(&illisible, &seule(partie(&note, 0.0)), "Cette vidéo ne se lit pas : elle est abîmée, ou pas finie d'écrire. Vérifie-la dans un autre lecteur.");
    assert_eq!(studio.poser(&studio.banc.chemin("videos/absente.mov"), &seule(partie(&note, 0.0))).map(|_| ()).unwrap_err().code, CodeErreur::Introuvable);
    // Un tube ne finit jamais : ouvert, il attendrait pour toujours.
    let tube = studio.banc.chemin("videos/tube.mov");
    super::fabrique::tube(&tube);
    assert_eq!(studio.poser(&tube, &seule(partie(&note, 0.0))).map(|_| ()).unwrap_err().code, CodeErreur::Introuvable);
    // Une fiche écrite par un autre programme peut porter n'importe quoi.
    for folle in [Partie { vitesse: 0.0, ..partie(&note, 0.0) }, Partie { debut_s: f64::NAN, ..partie(&note, 0.0) }, Partie { volume: Volume::Constant(300.0), ..partie(&note, 0.0) }] {
        assert_eq!(studio.poser(&video, &seule(folle)).map(|_| ()).unwrap_err().code, CodeErreur::DemandeInvalide);
    }
    assert_eq!(studio.restes(), Vec::<String>::new());
}

#[test]
fn un_arret_a_chaque_etape_ne_laisse_ni_fichier_ni_programme() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 25.0, VOIX);
    let pistes = entiere(&mut studio);
    let numeros = piege(&mut studio, "jamais", ":");
    for part in [0.04, 0.12, 0.24, 0.4, 0.77] {
        let travaux = &studio.banc.regie.travaux;
        let rendu = std::thread::scope(|fils| {
            fils.spawn(|| {
                // Le délai vaut pour chaque avancée, pas pour toute la pose : un ordinateur chargé met plus de dix secondes à atteindre la part.
                let (mut atteinte, mut id) = (-1.0, None);
                while atteinte < part {
                    let (travail, faite) = attendre("la pose avance", || travaux.liste().into_iter().find_map(|t| match t.etat {
                        EtatTravail::EnCours { part: faite } if faite > atteinte => Some((t.id, faite)),
                        _ => None,
                    }));
                    (atteinte, id) = (faite, Some(travail));
                }
                travaux.arreter(&id.unwrap()).unwrap();
            });
            studio.poser(&video, &pistes).map(|_| ())
        });
        assert_eq!(rendu.unwrap_err().code, CodeErreur::Arrete, "arrêté à {part}");
        assert_eq!(studio.restes(), Vec::<String>::new(), "arrêté à {part}");
        aucun_vivant(&numeros);
    }
}

#[test]
fn un_programme_tue_a_chaque_etape_ne_laisse_rien() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 5.0, VOIX);
    let pistes = entiere(&mut studio);
    let morceau = "« Titre la » ne se lit pas : ce fichier est abîmé, ou n'est pas un son. Remplace-le, puis recommence.";
    for (motif, lignes, phrase) in [
        ("la.wav", "head -c 90000 /dev/zero; kill -9 $$", morceau),
        ("loudnorm", "head -c 90000 > /dev/null; kill -9 $$", "Le niveau du son n'a pas pu être mesuré. Recommence."),
        ("faststart", "for sortie; do :; done; head -c 90000 > \"$sortie\"; kill -9 $$", "L'image de cette vidéo ne se range pas dans un fichier MP4 sans être recompressée. Exporte-la en H.264 ou en HEVC, puis recommence."),
    ] {
        let numeros = piege(&mut studio, motif, lignes);
        studio.refuse(&video, &pistes, phrase);
        aucun_vivant(&numeros);
    }
}

#[test]
fn un_disque_plein_se_dit_avant_de_commencer_ou_en_route() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 5.0, VOIX);
    let pistes = entiere(&mut studio);
    let plein = crate::erreurs::disque(std::io::ErrorKind::StorageFull.into()).message;
    // Avant : pas un octet de provisoire, et pas une seule lecture du morceau.
    let numeros = piege(&mut studio, "la.wav", "echo lu > \"$0.lu\"");
    place_libre(Some(60 << 20));
    studio.refuse(&video, &pistes, &plein);
    place_libre(None);
    assert!(!studio.banc.chemin("ffmpeg.lu").exists());
    // En route : pendant l'écriture du fichier final.
    piege(&mut studio, "faststart", "for sortie; do :; done; head -c 90000 > \"$sortie\"; echo 'No space left on device' >&2; exit 1");
    studio.refuse(&video, &pistes, &plein);
    aucun_vivant(&numeros);
    studio.programmes.ffmpeg = ffmpeg_sans_place(studio.banc.dossier.path()).0.ffmpeg;
    studio.refuse(&video, &pistes, &plein);
}

#[test]
fn un_fichier_rate_n_est_pas_garde() {
    let mut studio = Studio::nouveau();
    let video = studio.video("film.mov", 5.0, VOIX);
    let pistes = entiere(&mut studio);
    let remplacer = |avant: &str, apres: &str| format!("combien=$#; for a in \"$@\"; do case \"$a\" in {avant}) a={apres};; esac; set -- \"$@\" \"$a\"; done; shift $combien");
    let refus = |studio: &Studio| {
        let refus = studio.poser(&video, &pistes).map(|_| ()).unwrap_err();
        assert_eq!(studio.restes(), Vec::<String>::new());
        refus.message
    };
    piege(&mut studio, "faststart", &remplacer("copy", "libx264"));
    assert_eq!(refus(&studio), "La vidéo fabriquée n'est pas bonne, Régie ne l'a pas gardée : l'image n'est plus celle de départ.");
    piege(&mut studio, "faststart", &remplacer("alimiter*", "volume=0.1,atrim=end=4"));
    let phrase = refus(&studio);
    assert!(phrase.contains("le son dure 4.00 s au lieu de 5.00 s") && phrase.contains("LUFS au lieu de -14"), "{phrase}");
    // La vidéo de départ réexportée pendant ce temps : ce qu'on a posé n'est plus ce qu'elle est.
    piege(&mut studio, "loudnorm", &format!("echo encore >> '{}'", video.display()));
    assert_eq!(refus(&studio), "Cette vidéo a changé pendant la pose de la musique. Recommence quand elle est finie.");
}
