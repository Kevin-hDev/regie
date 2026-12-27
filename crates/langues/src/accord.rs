use crate::{courante, LangueAppli};

/// La forme du mot qui va avec ce nombre, parmi celles de la traduction : une au plus en chinois, deux en français, en anglais, en espagnol
/// et en italien (un, plusieurs), trois en russe (один файл, два файла, пять файлов).
pub fn accorder(nombre: impl TryInto<u64>, formes: &[&'static str]) -> &'static str {
    // Un nombre trop grand ou négatif n'arrive pas dans une phrase ; il prendrait le pluriel.
    let nombre = nombre.try_into().unwrap_or(u64::MAX);
    let rang = match courante() {
        LangueAppli::ZhHant => 0,
        LangueAppli::Ru => match (nombre % 10, nombre % 100) {
            (_, 11..=14) => 2,
            (1, _) => 0,
            (2..=4, _) => 1,
            _ => 2,
        },
        // « 0 vidéo », mais « 0 videos ».
        LangueAppli::Fr => usize::from(nombre > 1),
        _ => usize::from(nombre != 1),
    };
    formes.get(rang).or(formes.last()).copied().unwrap_or_default()
}
