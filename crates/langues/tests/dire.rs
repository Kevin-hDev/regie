//! Un seul essai : la langue vaut pour tout le programme, deux essais en même temps se la disputeraient.
use regie_langues::{accorder, courante, dit, parler, LangueAppli};

#[test]
fn chaque_langue_dit_la_phrase_et_accorde_ses_mots() {
    assert_eq!(courante(), LangueAppli::Fr);
    let (nombre, nom) = (21_usize, "a");
    assert_eq!(dit!("Phrase d'essai sans traduction"), "Phrase d'essai sans traduction");
    assert_eq!(dit!("{nombre} essais de « {nom} » : {}", 3), "21 essais de « a » : 3");
    let formes = ["файл", "файла", "файлов"];
    for (langue, attendues) in [(LangueAppli::En, [1, 1, 0, 1]), (LangueAppli::Ru, [2, 1, 0, 2]), (LangueAppli::ZhHant, [0, 0, 0, 0])] {
        parler(langue);
        assert_eq!([0_u32, 3, 1, 11].map(|n| accorder(n, &formes)), attendues.map(|rang: usize| formes[rang]), "{langue:?}");
    }
    assert_eq!(LangueAppli::TOUTES.map(|langue| { parler(langue); courante() }), LangueAppli::TOUTES);
    parler(LangueAppli::Fr);
    let du = |l: &[&str]| LangueAppli::du_systeme(l.iter().copied());
    assert_eq!([du(&["de-DE", "it-IT"]), du(&["zh-Hans-CN"]), du(&["pt-BR"]), du(&[]), du(&["fr"])], [LangueAppli::It, LangueAppli::ZhHant, LangueAppli::En, LangueAppli::En, LangueAppli::Fr]);
}
