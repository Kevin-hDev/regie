//! Les sauvegardes : quand elles se font, ce qu'elles contiennent, lesquelles restent.
use super::preferences::Faux;
use super::*;
use crate::ecriture::coupure;
use crate::horloge::AVANCE_MS;
use regie_formats::{CodeErreur, Evenement, MotifSauvegarde, SauvegardeVue};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) const NOTES: &str = "Regie/Données de Régie";
const JOUR_MS: u64 = 24 * 3600 * 1000;

impl Banc {
    pub(super) fn sauvegardes(&self) -> Vec<SauvegardeVue> {
        let Reponse::Sauvegardes(vues) = self.ok(json!({ "type": "sauvegardes" })) else { unreachable!() };
        vues.sauvegardes
    }

    /// Le nom de celle qui vient d'être faite.
    pub(super) fn sauvegarder(&self) -> String {
        let Reponse::Sauvegarder(vues) = self.ok(json!({ "type": "sauvegarder" })) else { unreachable!() };
        vues.sauvegardes.into_iter().find(|s| s.motif == MotifSauvegarde::Main).unwrap().nom
    }

    pub(super) fn dossier_des_sauvegardes(&self) -> PathBuf {
        let id = self.demarrage().atelier.unwrap().fiche.id;
        self.chemin("ordi/sauvegardes").join(id.as_str())
    }

    /// Le contenu de chaque fichier d'un dossier, par chemin dans ce dossier.
    pub(super) fn contenu(&self, dossier: &Path) -> BTreeMap<PathBuf, String> {
        let relatif = dossier.strip_prefix(self.chemin("")).unwrap_or(dossier).to_str().unwrap().to_owned();
        self.photo(&relatif).into_iter().map(|(c, empreinte)| (c.strip_prefix(dossier).unwrap().to_owned(), empreinte)).collect()
    }

    pub(super) fn notes(&self) -> BTreeMap<PathBuf, String> {
        self.contenu(&self.chemin(NOTES))
    }
}

fn noms(dossier: &Path) -> Vec<String> {
    fs::read_dir(dossier).map(|lus| lus.map(|e| e.unwrap().file_name().into_string().unwrap()).collect()).unwrap_or_default()
}

fn garder(banc: &Banc, nombre: u8) {
    banc.ok(json!({ "type": "changer_preference", "preference": { "nom": "sauvegardes_gardees", "valeur": nombre } }));
}

#[test]
fn un_echec_du_jour_se_montre_jusqu_a_la_prochaine_reussite() {
    let banc = Banc::pret();
    let occupe = banc.chemin("ordi/sauvegardes");
    fs::write(&occupe, "pas un dossier").unwrap();
    let recu = banc.ecouter();
    let message = banc.regie.sauvegarder_du_jour().unwrap_err().message;
    assert_eq!(banc.demarrage().sauvegarde_ratee, Some(message));
    // Le même échec une heure plus tard ne fait rien relire.
    assert!(banc.regie.sauvegarder_du_jour().is_err());
    assert_eq!(recu.try_iter().filter(|e| *e == Evenement::Sauvegardes).count(), 1);
    fs::remove_file(&occupe).unwrap();
    banc.sauvegarder();
    assert_eq!(banc.demarrage().sauvegarde_ratee, None);
}

#[test]
fn une_par_jour_entiere_et_la_plus_recente_d_abord() {
    let mut banc = Banc::pret();
    let id = banc.poser_fiches(2).remove(0);
    fs::write(banc.chemin(NOTES).join("fiches/.un.regie-tmp"), "à moitié").unwrap();
    let recu = banc.ecouter();
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    assert_eq!(recu.try_iter().collect::<Vec<_>>(), [Evenement::Sauvegardes]);
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(false));
    assert!(recu.try_iter().next().is_none());

    let dossier = banc.dossier_des_sauvegardes();
    let mut voulu = banc.notes();
    voulu.remove(Path::new("fiches/.un.regie-tmp"));
    let faite = banc.sauvegardes().remove(0);
    assert_eq!((banc.contenu(&dossier.join(&faite.nom)), faite.motif), (voulu, MotifSauvegarde::Jour));
    assert!(!dossier.join(&faite.nom).join(".verrou").exists());
    let octets: u64 = walkdir::WalkDir::new(dossier.join(&faite.nom)).into_iter().map(|e| e.unwrap().metadata().unwrap()).filter(|m| m.is_file()).map(|m| m.len()).sum();
    assert_eq!(faite.octets, octets);
    assert_eq!(faite.faite_le.replace(':', "-").trim_end_matches('Z'), &faite.nom[..19]);

    banc.ok(json!({ "type": "renommer", "video": id, "titre": "Neuf" }));
    banc.sauvegarder();
    AVANCE_MS.set(JOUR_MS);
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    let Reponse::Sauvegardes(vues) = banc.ok(json!({ "type": "sauvegardes" })) else { unreachable!() };
    assert_eq!(vues.sauvegardes.iter().map(|s| s.motif).collect::<Vec<_>>(), [MotifSauvegarde::Jour, MotifSauvegarde::Main, MotifSauvegarde::Jour]);
    assert!(vues.sauvegardes.is_sorted_by(|a, b| a.faite_le > b.faite_le));
    assert_eq!(dunce::canonicalize(&vues.a_lieu).unwrap(), dossier);
    // Rouverte, Régie les retrouve.
    banc.relancer();
    assert_eq!(banc.sauvegardes(), vues.sauvegardes);
}

#[test]
fn le_jour_est_celui_d_ici() {
    for (decalage_s, neuve) in [(0, true), (3600, false), (-3600, false)] {
        let mut banc = Banc::pret();
        banc.regie.fermer();
        let mut ordinateur = Faux::default();
        ordinateur.decalage_s = decalage_s;
        banc.regie = ouvrir(banc.dossier.path(), "ordi").avec_ordinateur(Arc::new(ordinateur));
        banc.demarrage();
        // 23 h 30 à l'heure universelle, puis une heure plus tard.
        let avance = JOUR_MS - crate::horloge::millis() % JOUR_MS + JOUR_MS - 1_800_000;
        AVANCE_MS.set(avance);
        assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
        AVANCE_MS.set(avance + 3_600_000);
        assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(neuve), "{decalage_s}");
        AVANCE_MS.set(0);
    }
}

#[test]
fn sans_atelier_ni_dans_l_exemple_rien_ne_s_ecrit() {
    let banc = Banc::nu();
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(false));
    assert_eq!(code(banc.agir(json!({ "type": "sauvegarder" }))), CodeErreur::PasDAtelier);
    banc.essayer().unwrap();
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(false));
    assert!(banc.sauvegardes().is_empty());
    for demande in [json!({ "type": "sauvegarder" }), json!({ "type": "revenir_a_sauvegarde", "nom": "2026-12-27T08-05-09-main" })] {
        assert_eq!(code(banc.agir(demande)), CodeErreur::DemandeInvalide);
    }
    assert!(!banc.chemin("ordi/sauvegardes").exists());
}

/// Baisser la limite n'efface rien sur-le-champ : l'utilisateur peut encore la remonter.
#[test]
fn la_limite_baissee_vaut_a_la_suivante_et_pour_chaque_motif() {
    let banc = Banc::pret();
    let depart = banc.sauvegarder();
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": depart }));
    // Rien d'autre ne s'écrit à une heure avancée : les identifiants datés sont communs à tous les essais.
    for jour in 0..4 {
        AVANCE_MS.set(jour * JOUR_MS);
        assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    }
    let combien = |motif| banc.sauvegardes().iter().filter(|s| s.motif == motif).count();
    let toutes = || MotifSauvegarde::TOUS.map(combien);
    assert_eq!(toutes(), [4, 1, 1, 0, 0]);
    garder(&banc, 2);
    assert_eq!(toutes(), [4, 1, 1, 0, 0]);
    let recente = banc.sauvegardes().remove(0).nom;
    for _ in 0..3 {
        banc.sauvegarder();
    }
    // Trois demandées de suite : ni les jours passés, ni l'état d'avant le retour ne partent avec la première.
    assert_eq!(toutes(), [2, 2, 1, 0, 0]);
    assert!(banc.sauvegardes().iter().any(|s| s.nom == recente));
    garder(&banc, 1);
    let derniere = banc.sauvegarder();
    assert_eq!(toutes(), [1, 1, 1, 0, 0]);
    assert!(banc.sauvegardes().iter().any(|s| s.nom == derniere));
}

/// Ni en répétant sa demande, ni une fois la limite baissée.
#[test]
fn celles_d_une_ia_ne_chassent_que_les_siennes() {
    let banc = Banc::pret();
    garder(&banc, 2);
    banc.sauvegarder();
    let depart = banc.sauvegarder();
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": depart }));
    let siennes = banc.sauvegardes();
    let _ia = crate::auteur::au_nom_de_l_ia(None);
    let celles_de_l_ia = |attendues: usize| {
        (0..3).for_each(|_| drop(banc.ok(json!({ "type": "sauvegarder" }))));
        let faites = banc.sauvegardes();
        assert_eq!((faites.len(), siennes.iter().all(|s| faites.contains(s))), (siennes.len() + attendues, true), "{faites:?}");
    };
    celles_de_l_ia(2);
    garder(&banc, 1);
    celles_de_l_ia(1);
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": depart }));
    assert!(siennes.iter().all(|s| banc.sauvegardes().contains(s)));
}

/// Le travail que son retour a défait n'est plus que dans la copie faite juste avant.
#[test]
fn l_etat_d_avant_le_retour_d_une_ia_survit_a_ses_sauvegardes() {
    let banc = Banc::pret();
    garder(&banc, 1);
    let depart = banc.sauvegarder();
    let avant = banc.sauvegardes();
    let _ia = crate::auteur::au_nom_de_l_ia(None);
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": depart }));
    let defait = banc.sauvegardes().into_iter().find(|s| !avant.contains(s)).unwrap();
    assert_eq!(defait.motif, MotifSauvegarde::RetourIa);
    (0..3).for_each(|_| drop(banc.ok(json!({ "type": "sauvegarder" }))));
    assert!(banc.sauvegardes().contains(&defait), "{:?}", banc.sauvegardes());
}

/// La première copie d'un jour porte ce que l'utilisateur avait fait : les retours suivants de l'IA ne la chassent pas, même si l'utilisateur n'en garde qu'une.
#[test]
fn une_ia_qui_revient_sans_cesse_ne_chasse_pas_l_etat_d_avant_son_premier_retour() {
    let banc = Banc::pret();
    garder(&banc, 1);
    let depart = banc.sauvegarder();
    let passee = |jour: u32, seconde: u32| format!("2026-01-{jour:02}T10-00-{seconde:02}-retour-ia");
    for (jour, seconde) in (1..=9).flat_map(|jour| (0..12).map(move |seconde| (jour, seconde))) {
        fs::create_dir(banc.dossier_des_sauvegardes().join(passee(jour, seconde))).unwrap();
    }
    let ia = crate::auteur::au_nom_de_l_ia(None);
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": depart }));
    drop(ia);
    let mut restent: Vec<_> = banc.sauvegardes().into_iter().filter(|s| s.motif == MotifSauvegarde::RetourIa).map(|s| s.nom).collect();
    // Les sept dernières, celle d'aujourd'hui comprise, et la première de chacun des sept derniers jours.
    restent.remove(0);
    let voulues: Vec<_> = (6..12).rev().map(|seconde| passee(9, seconde)).chain((4..=9).rev().map(|jour| passee(jour, 0))).collect();
    assert_eq!(restent, voulues);
}

#[test]
fn une_horloge_dereglee_ne_les_arrete_pas_et_ne_chasse_pas_la_neuve() {
    let banc = Banc::pret();
    AVANCE_MS.set(400 * JOUR_MS);
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    let fausse = banc.sauvegardes().remove(0).nom;
    AVANCE_MS.set(0);
    garder(&banc, 1);
    assert_eq!(banc.regie.sauvegarder_du_jour(), Ok(true));
    let restent = banc.sauvegardes();
    assert!(restent.len() == 1 && restent[0].nom != fausse, "{restent:?}");
}

/// Coupée à chaque pas : dans la liste elle est entière ou absente, et ses restes partent avec la suivante.
#[test]
fn coupee_elle_n_apparait_jamais_a_moitie() {
    let mut finie = false;
    for pas in 0..200 {
        let banc = Banc::pret();
        banc.poser_fiches(2);
        garder(&banc, 1);
        let ancienne = banc.sauvegarder();
        let (dossier, voulu) = (banc.dossier_des_sauvegardes(), banc.notes());
        coupure::apres(Some(pas));
        let rendu = banc.agir(json!({ "type": "sauvegarder" }));
        coupure::apres(None);
        // Une coupure de courant, elle, ne laisse pas le temps de ranger.
        fs::create_dir_all(dossier.join(".coupee.regie-tmp/fiches")).unwrap();
        let faites = banc.sauvegardes();
        assert!(!faites.is_empty(), "plus aucune au pas {pas}");
        for faite in &faites {
            assert_eq!(banc.contenu(&dossier.join(&faite.nom)), voulu, "{} au pas {pas}", faite.nom);
        }
        assert!(rendu.is_err() || faites.iter().any(|f| f.nom != ancienne), "dite faite au pas {pas}");
        let derniere = banc.sauvegarder();
        assert_eq!(noms(&dossier), [derniere], "au pas {pas}");
        if rendu.is_ok() && faites.len() == 1 {
            finie = true;
            break;
        }
    }
    assert!(finie);
}

/// Un disque débranché se lit comme un dossier vide : il ne donne pas une sauvegarde vide, et n'en chasse aucune.
#[cfg(unix)]
#[test]
fn un_dossier_debranche_ne_donne_pas_une_sauvegarde_vide() {
    let banc = Banc::pret();
    garder(&banc, 1);
    let faite = banc.sauvegarder();
    let dossier = banc.dossier_des_sauvegardes();
    fs::rename(banc.chemin("Regie"), banc.chemin("debranche")).unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "sauvegarder" }))), CodeErreur::Disque);
    assert_eq!(noms(&dossier), [faite]);
}

#[cfg(unix)]
#[test]
fn un_lien_n_est_pas_suivi() {
    use std::os::unix::fs::symlink;
    let banc = Banc::pret();
    banc.poser("perso/secret/journal.txt", "à moi", 1);
    symlink(banc.chemin("perso/secret"), banc.chemin(NOTES).join("dehors")).unwrap();
    symlink(banc.chemin("perso/secret/journal.txt"), banc.chemin(NOTES).join("dehors.txt")).unwrap();
    super::fabrique::tube(&banc.chemin(NOTES).join("tube"));
    let faite = banc.dossier_des_sauvegardes().join(banc.sauvegarder());
    for nom in ["dehors", "dehors.txt", "tube"] {
        assert!(faite.join(nom).symlink_metadata().is_err(), "{nom}");
    }
    // Au retour, il n'est pas suivi non plus : ce qu'il y a au bout reste.
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": faite.file_name().unwrap().to_str().unwrap() }));
    assert_eq!(fs::read_to_string(banc.chemin("perso/secret/journal.txt")).unwrap(), "à moi");
    assert!(banc.chemin(NOTES).join("dehors.txt").is_symlink());
}

/// Ce que l'utilisateur, ou celui qui lui a donné ce dossier, a posé à côté : ni copié, ni effacé, et illisible il n'arrête rien.
#[cfg(unix)]
#[test]
fn seul_ce_que_regie_ecrit_est_copie() {
    let banc = Banc::pret();
    banc.poser_fiches(1);
    banc.poser("Regie/Données de Régie/perso/journal.txt", "à moi", 1);
    banc.poser("Regie/Données de Régie/note.txt", "à moi", 1);
    let ferme = banc.chemin(NOTES).join("ferme");
    fs::create_dir(&ferme).unwrap();
    super::fabrique::droits(&ferme, 0o000);
    let faite = banc.sauvegarder();
    let copie = banc.dossier_des_sauvegardes().join(&faite);
    let mut dedans = noms(&copie);
    dedans.retain(|nom| !["atelier.json", "fiches", "historique"].contains(&nom.as_str()));
    assert_eq!(dedans, [""; 0]);
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": faite }));
    super::fabrique::droits(&ferme, 0o755);
    assert!(ferme.is_dir() && banc.chemin(NOTES).join("perso/journal.txt").is_file() && banc.chemin(NOTES).join("note.txt").is_file());
}

#[cfg(unix)]
#[test]
fn trop_grosse_ou_sans_place_elle_se_refuse_avant_de_copier() {
    use crate::pose::place::essai::place_libre;
    let banc = Banc::pret();
    banc.poser_fiches(2);
    banc.sauvegarder();
    let avant = banc.photo("ordi/sauvegardes");
    place_libre(Some(10));
    assert_eq!(code(banc.agir(json!({ "type": "sauvegarder" }))), CodeErreur::Disque);
    place_libre(None);
    assert_eq!(banc.photo("ordi/sauvegardes"), avant);
    // Creux : il annonce sa taille sans occuper le disque.
    let gros = banc.chemin(NOTES).join("bibliotheque/gros.wav");
    fs::create_dir_all(gros.parent().unwrap()).unwrap();
    fs::File::create(&gros).unwrap().set_len(regie_formats::bornes::SAUVEGARDE_OCTETS).unwrap();
    assert_eq!(code(banc.agir(json!({ "type": "sauvegarder" }))), CodeErreur::DemandeInvalide);
    assert_eq!(banc.photo("ordi/sauvegardes"), avant);
}

#[test]
fn ni_le_menage_ni_le_deplacement_n_y_touchent() {
    let banc = Banc::pret();
    banc.poser_fiches(1);
    let faite = banc.sauvegarder();
    let (dossier, avant) = (banc.dossier_des_sauvegardes(), banc.photo("ordi/sauvegardes"));
    for reste in ["cache", "versions"] {
        banc.ok(json!({ "type": "vider_reste", "reste": reste }));
    }
    fs::create_dir(banc.chemin("projet")).unwrap();
    let lieu = banc.autoriser("projet");
    banc.ok(json!({ "type": "deplacer_atelier", "lieu": lieu }));
    assert_eq!((banc.photo("ordi/sauvegardes"), banc.dossier_des_sauvegardes()), (avant, dossier));
    // Elles suivent l'atelier, pas son emplacement.
    banc.ok(json!({ "type": "revenir_a_sauvegarde", "nom": faite }));
    assert!(banc.chemin("projet/Regie/Données de Régie/atelier.json").is_file() && !banc.chemin("Regie").exists());
}
