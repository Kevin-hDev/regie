//! Les fichiers de l'exemple, embarqués dans le programme. Fabriqués par `verifs/fabriquer-exemple.mjs`.

use regie_langues::{courante, dit, LangueAppli};

/// Le dossier de vidéos de l'exemple. Les noms des dossiers et des fichiers ne changent pas avec la langue : l'exemple se quitte
/// en les retrouvant, même si l'utilisateur a changé de langue entre-temps.
pub(super) const NOM: &str = "Potager au balcon";

pub(super) const TOMATES: &str = "Tomates cerises en pot";
pub(super) const BASILIC: &str = "Basilic qui repart";
pub(super) const RADIS: &str = "Radis en 25 jours";
pub(super) const ARROSAGE: &str = "Arroser au bon moment";
pub(super) const MENTHE: &str = "La menthe à part";
const FRAISES: &str = "Fraises suspendues";
pub(super) const VACANCES: &str = "Ficelle et seau";
pub(super) const SEMIS: &str = "Semis en boîte à œufs";

pub(super) const SCRIPT: &str = "script.txt";

pub(super) struct Fichier {
    pub dossier: &'static str,
    pub nom: &'static str,
    pub octets: fn() -> &'static [u8],
    /// Son âge en jours : c'est la date qui départage les exports d'une même vidéo.
    pub age: u64,
}

/// Ce que l'écran montre à la place des noms de dossiers.
pub(super) fn titres() -> [(&'static str, &'static str); 8] {
    [
        (TOMATES, dit!("Tomates cerises en pot")),
        (BASILIC, dit!("Basilic qui repart")),
        (RADIS, dit!("Radis en 25 jours")),
        (ARROSAGE, dit!("Arroser au bon moment")),
        (MENTHE, dit!("La menthe à part")),
        (FRAISES, dit!("Fraises suspendues")),
        (VACANCES, dit!("Partir une semaine sans arroser")),
        (SEMIS, dit!("Semis en boîte à œufs")),
    ]
}

macro_rules! fichier {
    ($dossier:expr, $nom:expr, $age:literal, $depot:literal) => {
        Fichier { dossier: $dossier, nom: $nom, age: $age, octets: || include_bytes!(concat!("../../../../exemple/", $depot)) }
    };
}

macro_rules! texte {
    ($dossier:expr, $nom:expr, $age:literal, $depot:literal) => {
        Fichier {
            dossier: $dossier,
            nom: $nom,
            age: $age,
            octets: || match courante() {
                LangueAppli::Fr => include_bytes!(concat!("../../../../exemple/", $depot)),
                LangueAppli::En => include_bytes!(concat!("../../../../exemple/en/", $depot)),
                LangueAppli::Es => include_bytes!(concat!("../../../../exemple/es/", $depot)),
                LangueAppli::It => include_bytes!(concat!("../../../../exemple/it/", $depot)),
                LangueAppli::Ru => include_bytes!(concat!("../../../../exemple/ru/", $depot)),
                LangueAppli::ZhHant => include_bytes!(concat!("../../../../exemple/zh-Hant/", $depot)),
            },
        }
    };
}

pub(super) const FICHIERS: &[Fichier] = &[
    texte!(TOMATES, SCRIPT, 12, "tomates/script.txt"),
    fichier!(TOMATES, "tomates v1.mp4", 6, "tomates/tomates-v1.mp4"),
    fichier!(TOMATES, "tomates v2.mp4", 3, "tomates/tomates-v2.mp4"),
    fichier!(TOMATES, "tomates final.mp4", 1, "tomates/tomates-final.mp4"),
    fichier!(TOMATES, "couverture.jpg", 1, "tomates/couverture.jpg"),
    texte!(TOMATES, "légende.txt", 1, "tomates/legende.txt"),
    texte!(BASILIC, SCRIPT, 30, "basilic/script.txt"),
    fichier!(BASILIC, "basilic.mp4", 24, "basilic/basilic.mp4"),
    fichier!(BASILIC, "couverture.jpg", 23, "basilic/couverture.jpg"),
    texte!(BASILIC, "légende.txt", 23, "basilic/legende.txt"),
    texte!(RADIS, SCRIPT, 19, "radis/script.txt"),
    fichier!(RADIS, "radis.mp4", 9, "radis/radis.mp4"),
    fichier!(RADIS, "couverture.jpg", 8, "radis/couverture.jpg"),
    texte!(RADIS, "légende.txt", 8, "radis/legende.txt"),
    texte!(ARROSAGE, SCRIPT, 9, "arrosage/script.txt"),
    fichier!(ARROSAGE, "arrosage.mp4", 2, "arrosage/arrosage.mp4"),
    texte!(MENTHE, SCRIPT, 11, "menthe/script.txt"),
    fichier!(MENTHE, "menthe.mp4", 4, "menthe/menthe.mp4"),
    fichier!(MENTHE, "couverture.jpg", 4, "menthe/couverture.jpg"),
    fichier!(FRAISES, "fraises.mp4", 1, "fraises/fraises.mp4"),
    texte!(VACANCES, SCRIPT, 7, "vacances/script.txt"),
    fichier!(VACANCES, "ficelle.mp4", 5, "vacances/ficelle.mp4"),
    texte!(SEMIS, SCRIPT, 2, "semis/script.txt"),
];
