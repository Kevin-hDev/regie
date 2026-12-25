//! Un fichier rangé en ligne par iCloud ou OneDrive : son nom est là, pas son contenu. L'ouvrir lancerait son téléchargement.
use std::fs::Metadata;

/// `SF_DATALESS`, dans `sys/stat.h` du système.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
const MAC: u32 = 0x4000_0000;
/// `RECALL_ON_DATA_ACCESS`, `RECALL_ON_OPEN` et `OFFLINE`, dans `windows-sys`.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
const WINDOWS: u32 = 0x0040_0000 | 0x0004_0000 | 0x1000;

/// Un vrai fichier rangé en ligne ne se fabrique pas : l'essai pose le drapeau « nodump » (0x1), sans autre effet.
#[cfg(all(target_os = "macos", test))]
const ESSAI: u32 = 0x1;
#[cfg(all(target_os = "macos", not(test)))]
const ESSAI: u32 = 0;

fn porte(drapeaux: u32, masque: u32) -> bool {
    drapeaux & masque != 0
}

#[cfg(target_os = "macos")]
pub(crate) fn dans_le_nuage(infos: &Metadata) -> bool {
    porte(std::os::macos::fs::MetadataExt::st_flags(infos), MAC | ESSAI)
}

#[cfg(windows)]
pub(crate) fn dans_le_nuage(infos: &Metadata) -> bool {
    porte(std::os::windows::fs::MetadataExt::file_attributes(infos), WINDOWS)
}

#[cfg(not(any(target_os = "macos", windows)))]
pub(crate) fn dans_le_nuage(_infos: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_drapeaux_decident() {
        assert!(porte(0x4000_0000, MAC) && porte(0x4000_8020, MAC) && !porte(0x0000_8020, MAC));
        for (attributs, attendu) in [(0x20, false), (0x40_0020, true), (0x4_0020, true), (0x1020, true), (0x10, false), (0x400, false)] {
            assert_eq!(porte(attributs, WINDOWS), attendu, "{attributs:#x}");
        }
    }
}
