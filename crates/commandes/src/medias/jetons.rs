//! Les adresses des médias : au hasard, donc impossibles à deviner, et rien d'autre qu'elles n'ouvre un fichier.
//! Son verrou est à part : servir une image n'attend jamais une action.
use crate::reperes::empreinte;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

const JETONS_MAX: usize = 20_000;
/// En tête de chaque adresse ; le lecteur la redonne telle quelle.
const TETE: &str = "m/";

struct Place {
    chemin: PathBuf,
    usage: u64,
}

#[derive(Default)]
struct Registre {
    par_jeton: HashMap<String, Place>,
    par_chemin: HashMap<PathBuf, String>,
    usages: u64,
}

#[derive(Default)]
pub(crate) struct Jetons(Mutex<Registre>);

/// 128 bits au hasard : les 122 d'un seul UUID n'y suffisent pas.
fn hasard() -> String {
    let (a, b) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
    let mut jeton = empreinte(&[a.into_bytes(), b.into_bytes()].concat());
    jeton.truncate(32);
    jeton
}

impl Registre {
    /// D'un coup un dixième des moins demandés : trier à chaque ajout coûterait plus que d'ajouter.
    fn oublier(&mut self) {
        let mut usages: Vec<u64> = self.par_jeton.values().map(|p| p.usage).collect();
        usages.sort_unstable();
        let seuil = usages[usages.len() / 10];
        self.par_jeton.retain(|_, p| p.usage > seuil);
        let par_jeton = &self.par_jeton;
        self.par_chemin.retain(|_, jeton| par_jeton.contains_key(jeton));
    }
}

impl Jetons {
    /// Le même fichier garde la même adresse tant qu'il est au registre. `chemin` : déjà réel, liens résolus.
    pub(crate) fn adresse(&self, chemin: PathBuf) -> String {
        let mut registre = self.0.lock().unwrap_or_else(|e| e.into_inner());
        registre.usages += 1;
        let usage = registre.usages;
        if let Some(jeton) = registre.par_chemin.get(&chemin).cloned() {
            if let Some(place) = registre.par_jeton.get_mut(&jeton) {
                place.usage = usage;
            }
            return format!("{TETE}{jeton}");
        }
        if registre.par_jeton.len() >= JETONS_MAX {
            registre.oublier();
        }
        let jeton = hasard();
        registre.par_chemin.insert(chemin.clone(), jeton.clone());
        registre.par_jeton.insert(jeton.clone(), Place { chemin, usage });
        format!("{TETE}{jeton}")
    }

    pub(crate) fn vider(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Registre::default();
    }

    pub(crate) fn chemin(&self, adresse: &str) -> Option<PathBuf> {
        let registre = self.0.lock().unwrap_or_else(|e| e.into_inner());
        registre.par_jeton.get(adresse.strip_prefix(TETE)?).map(|p| p.chemin.clone())
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_jeton_par_fichier_au_hasard_et_en_nombre_borne() {
        let jetons = Jetons::default();
        let chemin = |i: usize| PathBuf::from(format!("/films/{i}.mp4"));
        let premier = jetons.adresse(chemin(0));
        let second = jetons.adresse(chemin(1));
        assert!(premier != second && premier.len() == 2 + 32);
        for i in 0..JETONS_MAX + 500 {
            jetons.adresse(chemin(i));
            // Toujours demandé, le premier reste ; laissé de côté, le second est oublié.
            assert_eq!(jetons.adresse(chemin(0)), premier);
        }
        assert_eq!((jetons.chemin(&premier), jetons.chemin(&second)), (Some(chemin(0)), None));
        let registre = jetons.0.lock().unwrap();
        assert!(registre.par_jeton.len() <= JETONS_MAX && registre.par_chemin.len() == registre.par_jeton.len());
    }
}
