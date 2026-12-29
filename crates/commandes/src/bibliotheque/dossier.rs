//! Le texte du dossier de preuve : ce qu'on sait d'un élément, lisible sans Régie, même par quelqu'un qui ne la connaît pas.
use crate::noms::{coupe_la_ligne, retourne};
use regie_langues::dit;
use super::credit::{credit, texte_de_la_licence};
use regie_formats::{Element, LicenceNotee, Preuve, Rayon, Reclamation, Reglee, Reseau, VersionCc, VideoLiee};

pub(super) struct Piece<'p> {
    pub preuve: &'p Preuve,
    /// Son nom dans le `.zip` ; `None` : elle n'a pas pu y être mise.
    pub range: Option<String>,
    pub intacte: bool,
}

pub(super) struct Dossier<'d> {
    pub element: &'d Element,
    pub pieces: &'d [Piece<'d>],
    pub videos: &'d [VideoLiee],
    /// Le titre de la vidéo de chaque réclamation, si elle est encore là.
    pub reclamations: &'d [(Reclamation, Option<String>)],
    pub le: &'d str,
}

/// « 2026-12-25T… » → « 25/12/2026 », selon la langue. Une date retouchée à la main reste telle quelle.
fn jour(date: &str) -> String {
    let morceaux: Vec<&str> = date.get(..10).unwrap_or(date).split('-').collect();
    if let [annee, mois, jour] = morceaux[..] { regie_langues::en_chiffres(annee, mois, jour) } else { date.to_owned() }
}

fn reseau(reseau: Reseau) -> &'static str {
    match reseau {
        Reseau::Tiktok => "TikTok",
        Reseau::Instagram => "Instagram",
        Reseau::Youtube => "YouTube",
        Reseau::Facebook => "Facebook",
        Reseau::Linkedin => "LinkedIn",
        Reseau::X => "X",
        Reseau::Autre => dit!("autre réseau"),
    }
}

fn reglee(reglee: Reglee) -> &'static str {
    match reglee {
        Reglee::Oui => dit!("oui"),
        Reglee::Non => dit!("non"),
        Reglee::AVerifier => dit!("à vérifier dans le texte de la licence"),
    }
}

fn note<'t>(texte: &'t str, sinon: &'t str) -> &'t str {
    if texte.is_empty() { sinon } else { texte }
}

impl Dossier<'_> {
    pub(super) fn ecrire(&self) -> String {
        let element = self.element;
        let nature = match element.rayon {
            Rayon::Musique => dit!("musique"),
            Rayon::Bruitage => dit!("bruitage"),
            Rayon::Voix => dit!("voix"),
            Rayon::Image => dit!("image"),
        };
        let mut lignes = vec![
            dit!("DOSSIER DE PREUVE").to_owned(),
            dit!("Préparé par Régie le {}, d'après ce que son utilisateur a noté.", jour(self.le)),
            String::new(),
            dit!("Titre : {}", element.titre),
            dit!("Auteur : {}", note(&element.auteur, dit!("pas noté"))),
            dit!("Source : {}", note(&element.lien, dit!("pas notée"))),
            dit!("Nature : {nature}"),
        ];
        let mut section = |titre: &str, contenu: Vec<String>| {
            lignes.extend([String::new(), titre.to_owned()]);
            lignes.extend(contenu);
        };
        section(dit!("LICENCE"), element.licence.as_ref().map_or_else(|| vec![dit!("Pas encore notée.").into()], licence));
        section(dit!("CRÉDIT"), credit(element, false).map_or_else(|| vec![dit!("Aucune phrase d'attribution n'est notée.").into()], |c| en_retrait("", &c)));
        section(
            dit!("FICHIER"),
            vec![
                dit!("Nom : {}", element.fichier),
                dit!("Taille : {} octets", element.octets),
                dit!("Ajouté dans Régie le {}", jour(&element.cree_le)),
                dit!("Empreinte SHA-256 : {}", element.empreinte),
                dit!("Cette empreinte est calculée sur le fichier entier, à son ajout : un fichier qui a la même est le même, à l'octet près. Il n'est pas joint à ce dossier.").into(),
            ],
        );
        section(dit!("PREUVES"), ou_rien(dit!("Aucune."), self.pieces.iter().enumerate().flat_map(|(rang, p)| piece(rang + 1, p)).collect()));
        section(dit!("RÉCLAMATIONS"), ou_rien(dit!("Aucune."), self.reclamations.iter().flat_map(|(r, titre)| reclamation(r, titre.as_deref())).collect()));
        section(dit!("VIDÉOS OÙ IL SERT"), ou_rien(dit!("Aucune."), self.videos.iter().map(|v| format!("- {}", v.titre)).collect()));
        lignes.push(String::new());
        lignes.iter().map(|l| une_ligne(l)).collect::<Vec<_>>().join("\n")
    }
}

/// Un titre peut venir d'un nom de dossier, ou d'un atelier écrit par quelqu'un d'autre : à la ligne, il ajouterait de fausses preuves.
fn une_ligne(texte: &str) -> String {
    texte.chars().filter(|c| !retourne(*c)).map(|c| if coupe_la_ligne(c) { ' ' } else { c }).collect()
}

/// Un texte libre garde ses retours à la ligne, en retrait pour ne pas passer pour une rubrique.
fn en_retrait(tete: &str, texte: &str) -> Vec<String> {
    texte.lines().enumerate().map(|(rang, ligne)| if rang == 0 { format!("{tete}{ligne}") } else { format!("  {ligne}") }).collect()
}

fn ou_rien(rien: &str, lignes: Vec<String>) -> Vec<String> {
    if lignes.is_empty() { vec![rien.to_owned()] } else { lignes }
}

fn licence(notee: &LicenceNotee) -> Vec<String> {
    let connue = notee.licence.connue();
    let cc = notee.licence.code_cc().is_some();
    let mut lignes = vec![if cc { dit!("Nom : {}", format!("{} {}", connue.nom, notee.version_cc.numero())) } else { dit!("Nom : {}", connue.nom) }];
    if !notee.precision.is_empty() {
        lignes.push(dit!("Précision : {}", notee.precision));
    }
    lignes.push(dit!("Ce qu'elle demande : {}", connue.resume));
    lignes.push(dit!("Citer l'auteur : {}", reglee(connue.citer)));
    lignes.push(dit!("Usage commercial permis : {}", reglee(connue.commercial)));
    lignes.push(dit!("Version modifiée permise : {}", reglee(connue.modifier)));
    if let Some(lien) = texte_de_la_licence(notee) {
        lignes.push(dit!("Texte de la licence : {lien}"));
    }
    if let Some(lu) = connue.lu_le {
        // Les versions d'avant n'ont pas été relues : ne pas le laisser croire.
        lignes.push(if cc && notee.version_cc != VersionCc::Quatre { dit!("Texte de la version 4.0 lu par l'équipe de Régie le {}", jour(lu)) } else { dit!("Texte lu par l'équipe de Régie le {}", jour(lu)) });
    }
    if let Some(fin) = &notee.fin {
        lignes.push(dit!("Dernier jour : {}", jour(fin)));
    }
    lignes
}

fn piece(numero: usize, piece: &Piece<'_>) -> Vec<String> {
    let preuve = piece.preuve;
    let mut lignes = vec![
        format!("{numero}. {}", preuve.nom),
        dit!("   Ajoutée dans Régie le {}", jour(&preuve.ajoutee_le)),
        dit!("   Empreinte SHA-256 à son ajout : {}", preuve.empreinte),
    ];
    lignes.push(match &piece.range {
        Some(range) if piece.intacte => dit!("   Jointe et inchangée : {range}"),
        Some(range) => dit!("   ABÎMÉE : le fichier joint n'est plus celui qui avait été ajouté : {range}"),
        None => dit!("   ABÎMÉE : le fichier a disparu, ou ne se lit plus. Il n'est pas joint.").into(),
    });
    lignes
}

fn reclamation(reclamation: &Reclamation, video: Option<&str>) -> Vec<String> {
    let mut tete = vec![jour(&reclamation.cree_le)];
    tete.extend(reclamation.reseau.map(|r| reseau(r).to_owned()));
    tete.extend(video.map(|titre| dit!("vidéo « {titre} »")));
    tete.push(if reclamation.reglee { dit!("réglée") } else { dit!("ouverte") }.into());
    en_retrait(&format!("- {}", dit!("{} : ", tete.join(dit!(", ")))), &reclamation.texte)
}
