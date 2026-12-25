//! Ce que des fichiers mal nommés et des légendes piégées deviennent dans la page.
use super::*;
use crate::code;

#[test]
fn un_nom_ou_une_legende_n_ecrit_jamais_dans_la_page() {
    #[cfg(unix)]
    let nom = "l'été \"<script>alert(1)<\n>&.mp4";
    #[cfg(not(unix))]
    let nom = "l'été &.mp4";
    let texte = "</p><script>alert(2)</script>\n\n#été <!--ferme_le--> <!--corps-->";
    let essai = Essai::ouvrir(DELAIS, &[(nom, b"film")], vec![Legende { titre: "Légende <b>".into(), texte: texte.into() }]);
    let page = essai.prendre("");
    let page = page.texte();
    assert_eq!((page.matches("<script>").count(), page.matches("</script>").count(), page.matches("<b>").count()), (1, 1, 0));
    assert!(page.contains("<p class=\"texte\">&lt;/p&gt;&lt;script&gt;alert(2)&lt;/script&gt;\n\n#été &lt;!--ferme_le--&gt; &lt;!--corps--&gt;</p>"));
    assert!(page.contains("<h2>Légende &lt;b&gt;</h2>") && page.contains("data-le=\"2026-12-25T17:42:00Z\""));
    let disposition = essai.prendre("f/0").entete("content-disposition").to_owned();
    #[cfg(unix)]
    {
        assert!(page.contains("<h2>l&#39;été &quot;&lt;script&gt;alert(1)&lt;\n&gt;&amp;.mp4</h2>"));
        assert_eq!(disposition, "attachment; filename*=UTF-8''l%27%C3%A9t%C3%A9%20%22%3Cscript%3Ealert%281%29%3C%0A%3E%26%2Emp4");
    }
    #[cfg(not(unix))]
    assert_eq!(disposition, "attachment; filename*=UTF-8''l%27%C3%A9t%C3%A9%20%26%2Emp4");
}

#[test]
fn chaque_sorte_de_fichier_a_son_apercu() {
    let essai = Essai::avec(&[("a.mov", b"x"), ("b.JPG", b"x"), ("c.mp3", b"x"), ("d.srt", b"x")]);
    let page = essai.prendre("");
    let sections: Vec<&str> = page.texte().split("<section>").skip(1).collect();
    let balises = ["<video ", "<img ", "<audio "];
    let vues: Vec<Vec<bool>> = sections.iter().map(|s| balises.iter().map(|b| s.contains(b)).collect()).collect();
    assert_eq!(vues, [[true, false, false], [false, true, false], [false, false, true], [false; 3]]);
    assert!(sections.iter().enumerate().all(|(rang, s)| s.contains(&format!("href=\"f/{rang}\" download"))));
    // Sans légende, rien à copier.
    assert!(!page.texte().contains("<button"));
}

/// Deux codes que le lecteur de macOS a relus, un par masque : un code changé par mégarde ne se scannerait plus.
#[test]
fn le_code_reste_celui_qu_un_lecteur_a_su_lire() {
    let temoins: [(&str, [u64; 33]); 2] = [
        ("http://192.168.1.20:52001/0123456789abcdef0123456789abcdef/", [0x1fc5a2f7f, 0x1054f4941, 0x174190d5d, 0x175d4d05d, 0x174802f5d, 0x105b2c041, 0x1fd55557f, 0xe57a00, 0x1f7a2c3aa, 0x1985d3fe3, 0x15f4fd030, 0xc11b1d94, 0x166d6c030, 0xc0813f6b, 0x166b20dea, 0x171275974, 0x18e62c012, 0x5b5d3feb, 0xbe0f1d3a, 0x78182d44, 0x3d56c01a, 0x188c13fe7, 0x10f72850e, 0x148a46b24, 0x15d62c1f9, 0x19d3f11, 0x1fd0f975e, 0x1049a0d17, 0x17556c1f9, 0x175c1b717, 0x175f35be0, 0x105e64a74, 0x1fde1f152]),
        ("http://255.255.255.255:65535/00000000048d159e242af37bc48d159c/", [0x1fde1197f, 0x1043d6441, 0x174ae3b5d, 0x174688c5d, 0x17474f15d, 0x104a89a41, 0x1fd55557f, 0x1983400, 0x1b492f441, 0x34f3392, 0xc79a5a79, 0x7a04d66c, 0x1fcf76eb, 0x2a570708, 0x1f4c72d18, 0x1e19d56f5, 0x1771625b, 0x17a63a1d3, 0x1fc9f7f51, 0x5b296367, 0x186eab688, 0x1731b7316, 0x1356bdabb, 0x179bb865c, 0x1d67b27f2, 0x10f571e, 0x1fc7baf5c, 0x104a35514, 0x1758643f2, 0x175bea127, 0x174627d37, 0x1051732d7, 0x1fd5ef5c0]),
    ];
    for (texte, attendu) in temoins {
        let lu: Vec<u64> = code(texte).unwrap().iter().map(|rangee| u64::from_str_radix(rangee, 2).unwrap()).collect();
        assert_eq!(lu, attendu, "{texte}");
    }
    assert!(code(&"a".repeat(78)).is_some_and(|c| c.len() == 33 && c.iter().all(|r| r.len() == 33)));
    assert_eq!(code(&"a".repeat(79)), None);
}

/// Entre les grands repères, une ligne et une colonne alternent noir et blanc, noir à chaque bout : un lecteur y compte les carrés.
#[test]
fn les_carres_qui_donnent_la_taille_alternent_d_un_bout_a_l_autre() {
    for longueur in [0, 40, 78] {
        let code = code(&"a".repeat(longueur)).unwrap();
        let noir = |x: usize, y: usize| code[y].as_bytes()[x] == b'1';
        assert!((8..=24).all(|i| noir(i, 6) == (i % 2 == 0) && noir(6, i) == (i % 2 == 0)), "{longueur} caractères");
    }
}
