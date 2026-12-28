//! La preuve que Régie rend aux IA, contre une valeur publiée et une autre, calculées ailleurs.
use regie_formats::preuve;

#[test]
fn la_preuve_est_bien_un_hmac_sha_256() {
    // RFC 4231, deuxième exemple.
    assert_eq!(preuve("Jefe", "what do ya want for nothing?"), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    // Une clé plus longue qu'un bloc, d'après le module `hmac` de Python.
    assert_eq!(preuve(&"a".repeat(100), "b"), "19e9951b46c1804d4950242d17aad8a4899f71934134ed2b0ca34bc3caf7c287");
}
