//! Un texte posé dans du XML n'y devient jamais une balise.

pub(crate) fn echapper(texte: &str) -> String {
    // L'esperluette en premier : les autres en écrivent.
    texte.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// Une notification telle que Windows la lit.
#[cfg(any(windows, test))]
pub(crate) fn carte(titre: &str, texte: &str) -> String {
    format!("<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>", echapper(titre), echapper(texte))
}

#[cfg(test)]
mod essais {
    #[test]
    fn un_titre_ne_sort_pas_de_sa_notification() {
        let carte = super::carte("Une question", "« A & B » : </text><image src=\"x\"/> l'autre ?");
        assert!(carte.ends_with("<text>« A &amp; B » : &lt;/text&gt;&lt;image src=&quot;x&quot;/&gt; l&apos;autre ?</text></binding></visual></toast>"), "{carte}");
    }
}
