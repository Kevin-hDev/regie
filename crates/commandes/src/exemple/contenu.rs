//! Les fichiers de l'exemple, embarqués dans le programme. Fabriqués par `verifs/fabriquer-exemple.mjs`.

/// Le dossier de vidéos de l'exemple, et le nom sous lequel les écrans le montrent.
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
    pub octets: &'static [u8],
    /// Son âge en jours : c'est la date qui départage les exports d'une même vidéo.
    pub age: u64,
}

macro_rules! fichier {
    ($dossier:expr, $nom:expr, $age:literal, $depot:literal) => {
        Fichier { dossier: $dossier, nom: $nom, age: $age, octets: include_bytes!(concat!("../../../../exemple/", $depot)) }
    };
}

pub(super) const FICHIERS: &[Fichier] = &[
    fichier!(TOMATES, SCRIPT, 12, "tomates/script.txt"),
    fichier!(TOMATES, "tomates v1.mp4", 6, "tomates/tomates-v1.mp4"),
    fichier!(TOMATES, "tomates v2.mp4", 3, "tomates/tomates-v2.mp4"),
    fichier!(TOMATES, "tomates final.mp4", 1, "tomates/tomates-final.mp4"),
    fichier!(TOMATES, "couverture.jpg", 1, "tomates/couverture.jpg"),
    fichier!(TOMATES, "légende.txt", 1, "tomates/legende.txt"),
    fichier!(BASILIC, SCRIPT, 30, "basilic/script.txt"),
    fichier!(BASILIC, "basilic.mp4", 24, "basilic/basilic.mp4"),
    fichier!(BASILIC, "couverture.jpg", 23, "basilic/couverture.jpg"),
    fichier!(BASILIC, "légende.txt", 23, "basilic/legende.txt"),
    fichier!(RADIS, SCRIPT, 19, "radis/script.txt"),
    fichier!(RADIS, "radis.mp4", 9, "radis/radis.mp4"),
    fichier!(RADIS, "couverture.jpg", 8, "radis/couverture.jpg"),
    fichier!(RADIS, "légende.txt", 8, "radis/legende.txt"),
    fichier!(ARROSAGE, SCRIPT, 9, "arrosage/script.txt"),
    fichier!(ARROSAGE, "arrosage.mp4", 2, "arrosage/arrosage.mp4"),
    fichier!(MENTHE, SCRIPT, 11, "menthe/script.txt"),
    fichier!(MENTHE, "menthe.mp4", 4, "menthe/menthe.mp4"),
    fichier!(MENTHE, "couverture.jpg", 4, "menthe/couverture.jpg"),
    fichier!(FRAISES, "fraises.mp4", 1, "fraises/fraises.mp4"),
    fichier!(VACANCES, SCRIPT, 7, "vacances/script.txt"),
    fichier!(VACANCES, "ficelle.mp4", 5, "vacances/ficelle.mp4"),
    fichier!(SEMIS, SCRIPT, 2, "semis/script.txt"),
];
