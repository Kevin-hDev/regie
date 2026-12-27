//! `dit!("phrase française")` : la phrase dans la langue de l'utilisateur. Les traductions sont dans `langues/<langue>.json`,
//! lues à la compilation : le compilateur contrôle ainsi que chacune remplit les mêmes blancs.
mod lire;
mod phrase;

use proc_macro::{TokenStream, TokenTree};

/// S'emploie comme `format!`. Sans blanc à remplir, rend un `&'static str`. Une phrase sans traduction reste en français ;
/// `verifs/langues.test.mjs` la signale.
#[proc_macro]
pub fn dit(entree: TokenStream) -> TokenStream {
    ecrire(entree).unwrap_or_else(|panne| format!("::core::compile_error!({panne:?})").parse().unwrap_or_default())
}

/// `, a, b = c` : la virgule d'une liste entre parenthèses n'en sépare pas deux.
fn separer(jetons: impl Iterator<Item = TokenTree>) -> phrase::Valeurs {
    let jetons: Vec<_> = jetons.collect();
    let est = |jeton: &TokenTree, signe: char| matches!(jeton, TokenTree::Punct(p) if p.as_char() == signe);
    let texte = |jetons: &[TokenTree]| jetons.iter().cloned().collect::<TokenStream>().to_string();
    let une = |jetons: &[TokenTree]| match jetons {
        [TokenTree::Ident(nom), egal, valeur @ ..] if est(egal, '=') => (Some(nom.to_string()), texte(valeur)),
        _ => (None, texte(jetons)),
    };
    phrase::Valeurs { ecrites: texte(&jetons), une_a_une: jetons.split(|j| est(j, ',')).filter(|j| !j.is_empty()).map(une).collect() }
}

fn ecrire(entree: TokenStream) -> Result<TokenStream, String> {
    let mut jetons = entree.into_iter();
    let Some(TokenTree::Literal(ecrit)) = jetons.next() else { return Err("dit! attend une phrase entre guillemets".into()) };
    let francais = lire::litteral(&ecrit.to_string())?;
    let valeurs = separer(jetons);
    let catalogues = lire::catalogues()?;
    let remplie = francais.contains('{') || !valeurs.une_a_une.is_empty();
    let mut code = String::from("match ::regie_langues::courante() {");
    for (variante, chemin, phrases) in catalogues {
        let traduite = phrases.get(&francais).unwrap_or(&francais);
        // Changer un catalogue refait ce qui s'en sert.
        let suivre = format!("const _: &[u8] = ::core::include_bytes!({chemin:?});");
        code += &format!("::regie_langues::LangueAppli::{variante} => {{ {suivre} {} }}", phrase::rendre(traduite, remplie, &valeurs)?);
    }
    code += &format!("::regie_langues::LangueAppli::Fr => {{ {} }} }}", phrase::rendre(&francais, remplie, &valeurs)?);
    code.parse().map_err(|panne| format!("dit! : {panne}"))
}
