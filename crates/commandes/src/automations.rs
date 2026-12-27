//! `automations/<id>.json` : celles que l'utilisateur ou son IA a notées. Elles s'écrivent par `historique`, comme les fiches.
use regie_langues::dit;
use crate::atelier::Atelier;
use crate::erreurs::refus;
use crate::fiches::{self, Rangee, Rangees};
use crate::historique::{Changement, Defaire};
use crate::horloge::{id_date, maintenant};
use crate::videos::fait;
use regie_formats::bornes::{AUTOMATIONS_MAX, AUTOMATIONS_OCTETS, AUTOMATION_OCTETS};
use regie_formats::{Automation, AutomationVue, CodeErreur, ContenuAutomation, CopieFewchat, Erreur, Fait, Id, OrigineAutomation, VERSION_AUTOMATION};

pub(crate) const FEWCHAT: &str = "Fewchat";

pub(crate) fn chemin(id: &Id) -> String {
    fiches::chemin_de::<Automation>(id)
}

fn introuvable() -> Erreur {
    refus(CodeErreur::Introuvable, dit!("Cette automation n'est plus là."))
}

/// Les mêmes mots, à la casse et aux espaces du bord près.
fn pareils(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn est_la_meme(a: &ContenuAutomation, b: &ContenuAutomation) -> bool {
    pareils(&a.outil, &b.outil) && pareils(&a.compte, &b.compte) && pareils(&a.nom, &b.nom)
}

/// Celles de Fewchat d'abord lues, puis les notées. La même des deux côtés ne se montre qu'une fois : ce que dit Fewchat fait foi,
/// ce qu'il ne dit pas vient de la note.
pub(crate) fn lister(atelier: &Atelier, fewchat: Option<&CopieFewchat>) -> Vec<AutomationVue> {
    let mut notees: Vec<&Automation> = atelier.automations.par_id.values().collect();
    let mut vues = Vec::new();
    for lue in fewchat.iter().flat_map(|copie| &copie.automations) {
        let mut contenu = lue.contenu.clone();
        if let Some(rang) = notees.iter().position(|n| pareils(&n.contenu.outil, FEWCHAT) && pareils(&n.contenu.nom, &contenu.nom)) {
            completer(&mut contenu, &notees.swap_remove(rang).contenu);
        }
        let (adresse, le) = fewchat.map(|c| (c.adresse.as_str(), c.lu_le.clone())).unwrap_or_default();
        let origine = OrigineAutomation::Fewchat { page: format!("{adresse}/admin/flows/{}", lue.numero), le };
        vues.push(AutomationVue { cle: format!("fewchat-{}", lue.numero), contenu, origine });
    }
    vues.extend(notees.into_iter().map(|n| AutomationVue {
        cle: n.id.to_string(),
        contenu: n.contenu.clone(),
        origine: OrigineAutomation::Notee {
            automation: n.id.clone(),
            le: n.modifiee_le.clone(),
            disparue: fewchat.is_some() && pareils(&n.contenu.outil, FEWCHAT),
        },
    }));
    vues.sort_by_cached_key(|v| (matches!(v.origine, OrigineAutomation::Notee { disparue: true, .. }), v.contenu.etat, v.contenu.nom.to_lowercase(), v.cle.clone()));
    vues
}

fn completer(lue: &mut ContenuAutomation, notee: &ContenuAutomation) {
    for (vide, mot) in [(&mut lue.compte, &notee.compte), (&mut lue.publication, &notee.publication), (&mut lue.lien, &notee.lien)] {
        if vide.is_empty() {
            vide.clone_from(mot);
        }
    }
    lue.video.clone_from(&notee.video);
    lue.creee_le.clone_from(&notee.creee_le);
}

pub(crate) fn noter(atelier: &mut Atelier, automation: Option<Id>, contenu: ContenuAutomation) -> Result<Fait, Erreur> {
    if contenu.video.as_ref().is_some_and(|v| !atelier.fiches.par_id.contains_key(v)) {
        return Err(refus(CodeErreur::Introuvable, dit!("Cette vidéo n'est plus dans Régie.")));
    }
    let avant = match &automation {
        Some(id) => Some(atelier.automations.par_id.get(id).ok_or_else(introuvable)?),
        None => atelier.automations.par_id.values().find(|a| est_la_meme(&a.contenu, &contenu)),
    };
    let (voulue, quoi) = match avant {
        // Relue sans changement, elle a quand même été vérifiée aujourd'hui.
        Some(avant) if avant.contenu == contenu && avant.modifiee_le.get(..10) == maintenant().get(..10) => return Ok(Fait { action: None }),
        Some(avant) => {
            let quoi = dit!("Automation « {} » vérifiée", contenu.nom);
            (Automation { contenu, ..avant.clone() }, quoi)
        }
        None => {
            let (le, quoi) = (maintenant(), dit!("Automation « {} » notée", contenu.nom));
            (Automation { version: VERSION_AUTOMATION, id: id_date(), revision: 0, contenu, notee_le: le.clone(), modifiee_le: le }, quoi)
        }
    };
    fait(atelier, quoi, None, vec![Changement::Automation(voulue.id.clone(), Some(Box::new(voulue)))])
}

pub(crate) fn retirer(atelier: &mut Atelier, automations: Vec<Id>) -> Result<Fait, Erreur> {
    let connues = automations.iter().map(|id| atelier.automations.par_id.get(id).ok_or_else(introuvable)).collect::<Result<Vec<_>, _>>()?;
    let quoi = match connues[..] {
        [seule] => dit!("Automation « {} » retirée de Régie", seule.contenu.nom),
        _ => dit!("{} automations retirées de Régie", automations.len()),
    };
    fait(atelier, quoi, None, automations.into_iter().map(|id| Changement::Automation(id, None)).collect())
}

impl Rangee for Automation {
    const DOSSIER: &'static str = "automations";
    const VERSION: u32 = VERSION_AUTOMATION;
    const OCTETS: u64 = AUTOMATION_OCTETS;
    const OCTETS_EN_TOUT: u64 = AUTOMATIONS_OCTETS;
    const NOMBRE: usize = AUTOMATIONS_MAX;
    fn illisible() -> &'static str {
        dit!("Cette automation est illisible. Récupère une copie de sauvegarde du dossier de Régie.")
    }
    fn trop_lourdes() -> &'static str {
        dit!("Tes automations contiennent trop de texte en tout. Retires-en de Régie, puis recommence.")
    }

    fn trop_nombreuses() -> String {
        dit!("Régie garde {AUTOMATIONS_MAX} automations au plus. Retires-en, puis recommence.")
    }

    fn id(&self) -> &Id {
        &self.id
    }

    fn version(&self) -> u32 {
        self.version
    }

    fn ecriture(&mut self) -> (&mut u32, &mut String) {
        (&mut self.revision, &mut self.modifiee_le)
    }

    fn verifier(&self) -> Result<(), Erreur> {
        self.verifier()
    }

    fn defaire(id: Id, avant: Option<Box<Self>>, apres: Option<String>) -> Defaire {
        Defaire::Automation { id, avant, apres }
    }

    fn rangees(atelier: &mut Atelier) -> &mut Rangees<Self> {
        &mut atelier.automations
    }
}
