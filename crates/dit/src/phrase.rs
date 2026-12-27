//! Une traduction peut accorder un mot sur un nombre : `{nombre} {nombre#файл|файла|файлов}`, ou `{0#…}` pour la première valeur
//! donnée après la phrase. Le français n'en a pas besoin : son code choisit déjà entre le singulier et le pluriel.

/// Ce qui suit la phrase : tel qu'écrit, puis valeur par valeur avec son nom si elle en a un.
#[derive(Default)]
pub(crate) struct Valeurs {
    pub ecrites: String,
    pub une_a_une: Vec<(Option<String>, String)>,
}

impl Valeurs {
    fn de<'a>(&'a self, nom: &'a str) -> Result<&'a str, String> {
        if let Ok(rang) = nom.parse::<usize>() {
            return self.une_a_une.get(rang).map(|(_, valeur)| valeur.as_str()).ok_or_else(|| format!("pas de valeur numéro {rang}"));
        }
        Ok(self.une_a_une.iter().find(|(connu, _)| connu.as_deref() == Some(nom)).map_or(nom, |(_, valeur)| valeur))
    }
}

pub(crate) fn rendre(phrase: &str, remplie: bool, valeurs: &Valeurs) -> Result<String, String> {
    if !remplie {
        return Ok(format!("{phrase:?}"));
    }
    let (mut modele, mut accords, mut reste) = (String::new(), Vec::new(), phrase);
    while let Some(debut) = reste.find('{') {
        let fin = reste[debut..].find('}').ok_or_else(|| format!("accolade non fermée : {phrase}"))? + debut;
        modele += &reste[..debut];
        if let Some((nom, formes)) = reste[debut + 1..fin].split_once('#') {
            let formes = formes.split('|').map(|forme| format!("{forme:?}")).collect::<Vec<_>>().join(", ");
            let rang = accords.len();
            modele += &format!("{{accord{rang}}}");
            accords.push(format!(", accord{rang} = ::regie_langues::accorder({}, &[{formes}])", valeurs.de(nom)?));
        } else {
            modele += &reste[debut..=fin];
        }
        reste = &reste[fin + 1..];
    }
    modele += reste;
    Ok(format!("::std::format!({modele:?}{}{})", valeurs.ecrites, accords.concat()))
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_mot_s_accorde_sur_une_valeur_nommee_ou_numerotee() {
        let valeurs = Valeurs { ecrites: ", a.len(), n = b".into(), une_a_une: vec![(None, "a.len()".into()), (Some("n".into()), "b".into())] };
        let attendu = |modele: &str, sur: &str| Ok(format!("::std::format!({modele:?}, a.len(), n = b, accord0 = ::regie_langues::accorder({sur}, &[\"x\", \"y\"]))"));
        assert_eq!(rendre("{} {0#x|y}", true, &valeurs), attendu("{} {accord0}", "a.len()"));
        assert_eq!(rendre("{n} {n#x|y}", true, &valeurs), attendu("{n} {accord0}", "b"));
        assert_eq!(rendre("{ici#x|y}", true, &valeurs), attendu("{accord0}", "ici"));
        assert!(rendre("{4#x|y}", true, &valeurs).is_err() && rendre("{n", true, &valeurs).is_err());
        assert_eq!(rendre("sans blanc", false, &valeurs), Ok("\"sans blanc\"".into()));
    }
}
