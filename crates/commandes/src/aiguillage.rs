//! Chaque action vers son domaine. Ce qui a changé est annoncé ensuite.
use regie_langues::dit;
use crate::etat::Etat;
use crate::erreurs::refus;
use crate::{automations, bibliotheque, bruitages_livres, comptes, controle, couverture, demarrage, emplacement, envoi, exemple, fewchat, historique, idees, lecons, legendes, medias, menage, metricool, mise_a_jour, modele_ecoute, montages::{self, export, prise}, musique, outils, paroles, questions, porte_ia, polices, pose, preferences, recherche, retours, sauvegardes, sorties, sources, textes, versions, videos, vues, Regie};
use regie_formats::{Action, CodeErreur, Erreur, Evenement, Fait, FormatExport, Reponse, Role};

/// Les actions qui lisent des dossiers ou attendent un travail prennent elles-mêmes le verrou, le temps qu'il faut.
/// Les autres le tiennent d'un bout à l'autre.
pub(crate) fn aiguiller(regie: &Regie, action: Action) -> Result<Reponse, Erreur> {
    Ok(match action {
        Action::Videos {} => Reponse::Videos(vues::videos(regie)?),
        Action::Video { video } => Reponse::Video(Box::new(vues::video(regie, &video)?)),
        Action::Rechercher { texte } => Reponse::Rechercher(recherche::rechercher(regie, &texte)?),
        Action::Travaux {} => Reponse::Travaux(regie.travaux.liste()),
        Action::ArreterTravail { travail } => {
            regie.travaux.arreter(&travail)?;
            Reponse::ArreterTravail(Fait { action: None })
        }
        Action::PreparerLecture { video, chemin } => Reponse::PreparerLecture(medias::preparer(regie, video, &chemin)?),
        Action::CopierDansAtelier { lieux } => Reponse::CopierDansAtelier(sources::copier(regie, &lieux)?),
        Action::ExaminerSource { lieu, decoupe } => Reponse::ExaminerSource(sources::examiner(regie, lieu, decoupe)?),
        Action::AjouterSource { lieu, nom, decoupe, usage, ignores } => Reponse::AjouterSource(sources::ajouter(regie, &lieu, nom, decoupe, usage, ignores)?),
        Action::RetrouverSource { source, lieu } => Reponse::RetrouverSource(sources::retrouver(regie, &source, &lieu)?),
        Action::RelireSources {} => Reponse::RelireSources(sources::relire(regie)?),
        Action::Designer { video, role: Role::Regarder, chemin: None } => Reponse::Designer(videos::rendre_le_choix(regie, video)?),
        Action::ExaminerDepot { lieux } => Reponse::ExaminerDepot(sources::examiner_depot(regie, &lieux)?),
        Action::EssayerExemple {} => Reponse::EssayerExemple(exemple::essayer(regie)?),
        Action::QuitterExemple {} => Reponse::QuitterExemple(exemple::quitter(regie)?),
        Action::Bibliotheque {} => Reponse::Bibliotheque(bibliotheque::lister(regie)?),
        Action::Element { element } => Reponse::Element(Box::new(bibliotheque::detail(regie, &element)?)),
        Action::AjouterElements { rayon, lieux } => Reponse::AjouterElements(bibliotheque::ajouter(regie, rayon, &lieux)?),
        Action::SonsTrouves { rayon, recherche, depuis } => Reponse::SonsTrouves(bibliotheque::lister_trouves(regie, rayon, &recherche, depuis)?),
        Action::PrendreSons { rayon, sons } => Reponse::PrendreSons(bibliotheque::prendre(regie, rayon, &sons)?),
        Action::AjouterPreuves { element, lieux } => Reponse::AjouterPreuves(bibliotheque::ajouter_preuves(regie, &element, &lieux)?),
        Action::ExporterPreuves { element, lieu } => Reponse::ExporterPreuves(bibliotheque::exporter(regie, &element, &lieu)?),
        Action::PoserMusique { video } => Reponse::PoserMusique(pose::lancer(regie, video)?),
        Action::Onde { video, chemin } => Reponse::Onde(medias::onde(regie, &video, &chemin)?),
        Action::FabriquerCouverture { video, depart } => Reponse::FabriquerCouverture(couverture::pour(regie, video, depart)?),
        Action::Analyser { video } => Reponse::Analyser(controle::analyser(regie, video)?),
        Action::Planche { video } => Reponse::Planche(controle::planche(regie, &video)?),
        Action::Juger { video, sujet, verdict, pour, raison } => Reponse::Juger(controle::juger(regie, video, sujet, verdict, pour, raison)?),
        Action::Vouloir { video, passage, voulu } => Reponse::Vouloir(controle::vouloir(regie, video, passage, voulu)?),
        Action::Paroles { video } => Reponse::Paroles(montages::voir_les_paroles(regie, &video)?),
        Action::Ecouter { video, langue } => Reponse::Ecouter(paroles::ecouter(regie, video, langue)?),
        Action::ExporterSousTitres { video, format, lieu } => Reponse::ExporterSousTitres(paroles::exporter(regie, &video, format, &lieu)?),
        Action::DupliquerVideo { video } => Reponse::DupliquerVideo(sources::dupliquer_la_video(regie, &video)?),
        Action::Monter { video } => Reponse::Monter(montages::monter(regie, video)?),
        Action::LireMontage { video } => Reponse::LireMontage(montages::voir(regie, &video)?),
        Action::ReprendreMontage { video } => Reponse::ReprendreMontage(montages::reprendre(regie, video)?),
        Action::PreparerMontage { video } => Reponse::PreparerMontage(montages::preparer(regie, video)?),
        Action::AjouterAuMontage { video, ajouts, copier, a_s, remplace } => Reponse::AjouterAuMontage(montages::ajouter(regie, video, ajouts, copier, a_s, remplace)?),
        Action::EcrireSousTitres { video, garder_corrigees } => Reponse::EcrireSousTitres(montages::ecrire_les_sous_titres(regie, video, garder_corrigees)?),
        Action::ExporterMontage { video, nom, taille, images_par_s, qualite, srt, format, dossier } => Reponse::ExporterMontage(match format {
            FormatExport::Video => export::lancer(regie, video, &nom, taille, images_par_s, qualite, srt, dossier.as_deref())?,
            FormatExport::M4a => export::son_seul::lancer(regie, video, &nom, pose::SorteSon::M4a, dossier.as_deref())?,
            FormatExport::Wav => export::son_seul::lancer(regie, video, &nom, pose::SorteSon::Wav, dossier.as_deref())?,
        }),
        Action::CommencerExport { travail, secours } => Reponse::CommencerExport(Box::new(export::commencer(regie, &travail, secours)?)),
        Action::FinirExport { travail, images, panne } => Reponse::FinirExport(export::finir(regie, &travail, images, panne)?),
        Action::CommencerPrise { video } => Reponse::CommencerPrise(prise::commencer(regie, &video)?),
        Action::FinirPrise { prise, video, a_s, remplace } => Reponse::FinirPrise(prise::finir(regie, &prise, video, a_s, remplace)?),
        Action::AbandonnerPrise { prise } => Reponse::AbandonnerPrise(regie.prises.abandonner(&prise)?),
        Action::LireBruitagesLivres {} => Reponse::LireBruitagesLivres(bruitages_livres::lister(&regie.medias)?),
        Action::LirePolices {} => Reponse::LirePolices(polices::lister(regie)?),
        Action::AjouterPolice { lieu } => Reponse::AjouterPolice(polices::ajouter(regie, &lieu)?),
        Action::OutilEcoute {} => Reponse::OutilEcoute(regie.modele.outil()),
        Action::TelechargerModele {} => Reponse::TelechargerModele(modele_ecoute::telecharger(regie)?),
        Action::ChoisirModele { lieu } => Reponse::ChoisirModele(modele_ecoute::choisir(regie, &lieu)?),
        Action::EffacerModele {} => Reponse::EffacerModele(modele_ecoute::effacer(regie)?),
        Action::ExaminerFichier { fichier } => Reponse::ExaminerFichier(outils::examiner(regie, &fichier)?),
        Action::Transformer { fichiers, outil } => Reponse::Transformer(outils::transformer(regie, &fichiers, outil)?),
        Action::Transformations {} => Reponse::Transformations(outils::lister(regie)),
        Action::ChercherMenage {} => Reponse::ChercherMenage(menage::chercher(regie)?),
        Action::Menage {} => Reponse::Menage(menage::voir(regie)?),
        Action::Jeter { fichiers } => Reponse::Jeter(menage::jeter(regie, &fichiers)?),
        Action::ViderReste { reste } => Reponse::ViderReste(menage::vider(regie, reste)?),
        Action::OuvrirEnvoi { fichiers, legende_de } => Reponse::OuvrirEnvoi(envoi::ouvrir(regie, &fichiers, legende_de)?),
        Action::PorteIa {} => Reponse::PorteIa(porte_ia::voir(regie)?),
        Action::OuvrirPorteIa { ouverte } => Reponse::OuvrirPorteIa(porte_ia::ouvrir(regie, ouverte)?),
        Action::ClaudeCode {} => Reponse::ClaudeCode(porte_ia::claude::voir(regie)?),
        Action::BrancherClaude { branche } => Reponse::BrancherClaude(porte_ia::claude::brancher(regie, branche)?),
        Action::Automations {} => Reponse::Automations(fewchat::voir(regie)?),
        Action::ConnecterFewchat { adresse, cle } => Reponse::ConnecterFewchat(fewchat::connecter(regie, &adresse, &cle)?),
        Action::LireFewchat {} => Reponse::LireFewchat(fewchat::relire(regie)?),
        Action::OublierFewchat {} => Reponse::OublierFewchat(fewchat::oublier(regie)?),
        Action::Metricool {} => Reponse::Metricool(metricool::voir(regie)?),
        Action::ConnecterMetricool {} => Reponse::ConnecterMetricool(metricool::connecter(regie)?),
        Action::LireMetricool {} => Reponse::LireMetricool(metricool::lire(regie)?),
        Action::OublierMetricool {} => Reponse::OublierMetricool(metricool::oublier(regie)?),
        Action::RelierPublications { choix } => Reponse::RelierPublications(metricool::relier(regie, choix)?),
        Action::RevoirPublications {} => Reponse::RevoirPublications(metricool::revoir(regie)?),
        Action::Langue {} => Reponse::Langue(regie_langues::courante()),
        Action::ChangerLangue { langue } => Reponse::ChangerLangue(crate::reglages::changer_langue(regie, langue)?),
        Action::Preferences {} => Reponse::Preferences(preferences::voir(regie)?),
        Action::ChangerPreference { preference } => Reponse::ChangerPreference(preferences::changer(regie, preference)?),
        Action::OuvrirAuDemarrage { oui } => Reponse::OuvrirAuDemarrage(preferences::ouvrir_au_demarrage(regie, oui)?),
        Action::DemanderNotifications {} => Reponse::DemanderNotifications(preferences::demander_notifications(regie)?),
        Action::Sauvegardes {} => Reponse::Sauvegardes(sauvegardes::voir(regie)?),
        Action::Sauvegarder {} => Reponse::Sauvegarder(sauvegardes::sauvegarder(regie)?),
        Action::RevenirASauvegarde { nom } => Reponse::RevenirASauvegarde(sauvegardes::revenir(regie, &nom)?),
        Action::Version {} => Reponse::Version(versions::voir(regie)?),
        Action::ChercherVersions { oui } => Reponse::ChercherVersions(versions::regler(regie, oui)?),
        Action::DemanderVersion {} => Reponse::DemanderVersion(versions::demander(regie)?),
        Action::MettreAJour {} => Reponse::MettreAJour(mise_a_jour::lancer(regie)?),
        Action::Envoi {} => Reponse::Envoi(regie.envois.voir()),
        Action::FermerEnvoi {} => Reponse::FermerEnvoi(regie.envois.fermer()?),
        courte => return sous_verrou(regie, courte),
    })
}

fn sous_verrou(regie: &Regie, action: Action) -> Result<Reponse, Erreur> {
    let etat = &mut *regie.etat()?;
    let (lieux, version) = (&regie.lieux, regie.version_appli.as_str());
    let donnees = &lieux.donnees;
    let sources = etat.sources();
    let siennes = porte_ia::droits::siennes_seulement(&etat.reglages.preferences);
    let reponse = match action {
        Action::Demarrage {} => Reponse::Demarrage(demarrage::demarrage(etat, lieux, version)?),
        Action::ChoisirAtelier { lieu, modele } => Reponse::ChoisirAtelier(emplacement::choisir_atelier(etat, lieux, &lieu, modele)?),
        Action::RetrouverAtelier { lieu } => Reponse::RetrouverAtelier(emplacement::retrouver_atelier(etat, lieux, &lieu)?),
        Action::DeplacerAtelier { .. } if regie.travaux.en_cours() => return Err(refus(CodeErreur::Occupe, dit!("Un travail est en cours dans le dossier de Régie. Attends qu'il finisse, ou arrête-le, puis recommence."))),
        Action::DeplacerAtelier { lieu } => Reponse::DeplacerAtelier(emplacement::deplacer_atelier(etat, lieux, &lieu)?),
        Action::ChangerListes { listes } => Reponse::ChangerListes(videos::changer_listes(etat.atelier(donnees)?, listes)?),
        Action::RetirerSource { source } => Reponse::RetirerSource(videos::retirer_source(etat.atelier(donnees)?, source)?),
        Action::ChoisirDossierDesNouvelles { source, lieu } => Reponse::ChoisirDossierDesNouvelles(sources::choisir_le_dossier_des_nouvelles(etat, donnees, source, lieu)?),
        Action::RetirerSonsTrouves { sons } => Reponse::RetirerSonsTrouves(sources::retirer_sons(etat, donnees, &sons)?),
        Action::RendreSonsTrouves { source } => Reponse::RendreSonsTrouves(sources::rendre_sons(etat.atelier(donnees)?, &source)?),
        Action::Classer { videos: v, etape } => Reponse::Classer(videos::classer(etat.atelier(donnees)?, v, etape)?),
        Action::Renommer { video, titre } => Reponse::Renommer(videos::renommer(etat.atelier(donnees)?, video, titre)?),
        Action::Designer { video, role, chemin } => Reponse::Designer(videos::designer(etat.atelier(donnees)?, &sources, video, role, chemin)?),
        Action::RetirerMontages { videos: v } => Reponse::RetirerMontages(montages::sortir(etat.atelier(donnees)?, v)?),
        Action::RetirerVideos { videos: v } => Reponse::RetirerVideos(videos::retirer(etat.atelier(donnees)?, v)?),
        Action::AjouterRetour { video, instant_s, texte, point } => Reponse::AjouterRetour(retours::ajouter(etat.atelier(donnees)?, &video, instant_s, texte, point)?),
        Action::ModifierRetour { video, retour, texte, etat: e, reponse } => Reponse::ModifierRetour(retours::modifier(etat.atelier(donnees)?, &video, &retour, texte, e, reponse)?),
        Action::RetirerRetour { video, retour } => Reponse::RetirerRetour(retours::retirer(etat.atelier(donnees)?, &video, &retour)?),
        Action::LireTexte { video, chemin } => Reponse::LireTexte(textes::lire(etat.atelier(donnees)?, &sources, &video, &chemin)?),
        Action::LireVersion { video, chemin, version } => Reponse::LireVersion(textes::lire_version(etat.atelier(donnees)?, &video, &chemin, &version)?),
        Action::EcrireTexte { video, chemin, contenu, empreinte } => Reponse::EcrireTexte(textes::ecrire_texte(etat.atelier(donnees)?, &sources, &video, &chemin, &contenu, &empreinte)?),
        Action::CreerTexte { video, nom, role } => Reponse::CreerTexte(textes::creer(etat.atelier(donnees)?, &sources, &video, &nom, role)?),
        Action::EcrireLegende { video, reseau, texte } => Reponse::EcrireLegende(legendes::ecrire(etat.atelier(donnees)?, &video, reseau, texte)?),
        Action::ChoisirMusique { video, choix, deja } => Reponse::ChoisirMusique(musique::choisir(etat.atelier(donnees)?, &video, choix, deja)?),
        Action::ChangerMusique { video, pistes, geste } => Reponse::ChangerMusique(musique::changer(etat.atelier(donnees)?, &video, pistes, geste)?),
        Action::RetirerPolice { cle } => Reponse::RetirerPolice(polices::retirer(etat.atelier(donnees)?, &cle)?),
        Action::Historique { video } => Reponse::Historique(historique::liste(etat.atelier(donnees)?, &sources, video.as_ref())?),
        Action::Annuler { action } => Reponse::Annuler(historique::annuler(etat.atelier(donnees)?, &sources, action, siennes, |lot| regie.travaux.arreter_lot(lot))?),
        Action::Retablir { action } => Reponse::Retablir(historique::retablir(etat.atelier(donnees)?, &sources, action, siennes)?),
        Action::RevenirA { video, action } => {
            let revenue = historique::revenir_a(etat.atelier(donnees)?, &sources, &video, action.as_ref(), siennes);
            // Arrêtée en route, elle a pu changer des choses avant.
            etat.annonces.extend([Evenement::Atelier, Evenement::Idees, Evenement::Videos { videos: Some(vec![video]) }]);
            revenue?;
            Reponse::RevenirA(Fait { action: None })
        }
        Action::ModifierElement { element, champ } => Reponse::ModifierElement(bibliotheque::modifier(etat.atelier(donnees)?, &element, champ)?),
        Action::RetirerElements { elements } => Reponse::RetirerElements(bibliotheque::retirer(etat.atelier(donnees)?, elements)?),
        Action::RetirerPreuve { element, preuve } => Reponse::RetirerPreuve(bibliotheque::retirer_preuve(etat.atelier(donnees)?, &element, &preuve)?),
        Action::AjouterReclamation { element, texte, video, reseau } => Reponse::AjouterReclamation(bibliotheque::ajouter_reclamation(etat.atelier(donnees)?, &element, texte, video, reseau)?),
        Action::ReglerReclamation { element, reclamation, reglee } => Reponse::ReglerReclamation(bibliotheque::regler_reclamation(etat.atelier(donnees)?, &element, &reclamation, reglee)?),
        Action::RetirerReclamation { element, reclamation } => Reponse::RetirerReclamation(bibliotheque::retirer_reclamation(etat.atelier(donnees)?, &element, &reclamation)?),
        Action::ChangerComptes { comptes: c } => Reponse::ChangerComptes(comptes::changer(etat.atelier(donnees)?, c)?),
        Action::Destiner { videos: v, compte, sans } => Reponse::Destiner(comptes::destiner(etat.atelier(donnees)?, v, compte, sans)?),
        Action::Lecons {} => Reponse::Lecons(lecons::lister(etat.atelier(donnees)?)),
        Action::EcrireLecon { lecon, consigne } => Reponse::EcrireLecon(lecons::ecrire(etat.atelier(donnees)?, lecon, consigne)?),
        Action::RetirerLecon { lecon } => Reponse::RetirerLecon(lecons::retirer(etat.atelier(donnees)?, &lecon)?),
        Action::CorrigerPhrase { video, phrase, avant, texte } => {
            let fait = paroles::corriger(etat.atelier(donnees)?, video.clone(), &phrase, &avant, &texte)?;
            if fait.action.is_some() {
                etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
            }
            Reponse::CorrigerPhrase(fait)
        }
        Action::ChangerMontage { video, revision, geste, aimant, changements } => {
            let change = montages::changer(etat.atelier(donnees)?, &video, revision, geste, aimant, &changements)?;
            if change.action.is_some() {
                etat.annonces.push(Evenement::Videos { videos: Some(vec![video]) });
            }
            Reponse::ChangerMontage(change)
        }
        Action::Planifier { video, reseaux, le } => Reponse::Planifier(sorties::planifier(etat.atelier(donnees)?, &video, reseaux, le)?),
        Action::Constater { video, le, liens } => Reponse::Constater(sorties::constater(etat.atelier(donnees)?, &video, le, liens)?),
        Action::NoterChiffres { video, reseau, releve, le, chiffres } => Reponse::NoterChiffres(sorties::noter_chiffres(etat.atelier(donnees)?, &video, reseau, releve, le, chiffres)?),
        Action::RetirerChiffres { video, reseau, releve } => Reponse::RetirerChiffres(sorties::retirer_chiffres(etat.atelier(donnees)?, &video, reseau, &releve)?),
        Action::Chiffres {} => Reponse::Chiffres(sorties::chiffres(etat.atelier(donnees)?)),
        Action::Idees {} => Reponse::Idees(idees::lister(etat.atelier(donnees)?)),
        Action::EcrireIdee { idee, note } => Reponse::EcrireIdee(idees::ecrire(etat.atelier(donnees)?, idee, note)?),
        Action::Questions {} => Reponse::Questions(questions::lister(etat.atelier(donnees)?)),
        Action::PoserQuestion { texte, video, choix } => Reponse::PoserQuestion(questions::poser(etat.atelier(donnees)?, texte, video, choix)?),
        Action::RepondreQuestion { question, reponse } => Reponse::RepondreQuestion(questions::repondre(etat.atelier(donnees)?, question, reponse)?),
        Action::RetirerQuestions { questions: q } => Reponse::RetirerQuestions(questions::retirer(etat.atelier(donnees)?, q)?),
        Action::NoterAutomation { automation, contenu } => Reponse::NoterAutomation(automations::noter(etat.atelier(donnees)?, automation, contenu)?),
        Action::RetirerAutomations { automations: a } => Reponse::RetirerAutomations(automations::retirer(etat.atelier(donnees)?, a)?),
        Action::RetirerIdees { idees: i } => Reponse::RetirerIdees(idees::retirer(etat.atelier(donnees)?, i)?),
        Action::Rattacher { video, idee, accroche } => Reponse::Rattacher(idees::rattacher(etat.atelier(donnees)?, &video, idee, accroche)?),
        Action::CreerVideo { titre, liste, idee, accroche, source, lieu, places, montage } => Reponse::CreerVideo(sources::creer(etat, donnees, sources::Projet { titre, liste, idee, accroche, source, lieu, places, montage })?),
        // Servies par `aiguiller`.
        Action::Bibliotheque {}
        | Action::Element { .. }
        | Action::AjouterElements { .. }
        | Action::SonsTrouves { .. }
        | Action::PrendreSons { .. }
        | Action::AjouterPreuves { .. }
        | Action::ExporterPreuves { .. }
        | Action::EssayerExemple {}
        | Action::QuitterExemple {}
        | Action::Videos {}
        | Action::Video { .. }
        | Action::Rechercher { .. }
        | Action::Travaux {}
        | Action::ArreterTravail { .. }
        | Action::PreparerLecture { .. }
        | Action::CopierDansAtelier { .. }
        | Action::ExaminerSource { .. }
        | Action::AjouterSource { .. }
        | Action::RetrouverSource { .. }
        | Action::RelireSources {}
        | Action::ExaminerDepot { .. }
        | Action::PoserMusique { .. }
        | Action::FabriquerCouverture { .. }
        | Action::Onde { .. }
        | Action::Juger { .. }
        | Action::Vouloir { .. }
        | Action::Analyser { .. }
        | Action::Planche { .. }
        | Action::Paroles { .. }
        | Action::Ecouter { .. }
        | Action::ExporterSousTitres { .. }
        | Action::DupliquerVideo { .. }
        | Action::Monter { .. }
        | Action::LireMontage { .. }
        | Action::PreparerMontage { .. }
        | Action::AjouterAuMontage { .. }
        | Action::ReprendreMontage { .. }
        | Action::EcrireSousTitres { .. }
        | Action::ExporterMontage { .. }
        | Action::CommencerExport { .. }
        | Action::FinirExport { .. }
        | Action::CommencerPrise { .. }
        | Action::FinirPrise { .. }
        | Action::AbandonnerPrise { .. }
        | Action::LireBruitagesLivres {}
        | Action::LirePolices {}
        | Action::AjouterPolice { .. }
        | Action::OutilEcoute {}
        | Action::TelechargerModele {}
        | Action::ChoisirModele { .. }
        | Action::EffacerModele {}
        | Action::ExaminerFichier { .. }
        | Action::Transformer { .. }
        | Action::Transformations {}
        | Action::ChercherMenage {}
        | Action::Menage {}
        | Action::Jeter { .. }
        | Action::ViderReste { .. }
        | Action::OuvrirEnvoi { .. }
        | Action::Envoi {}
        | Action::FermerEnvoi {}
        | Action::PorteIa {}
        | Action::OuvrirPorteIa { .. }
        | Action::ClaudeCode {}
        | Action::BrancherClaude { .. }
        | Action::Automations {}
        | Action::ConnecterFewchat { .. }
        | Action::LireFewchat {}
        | Action::OublierFewchat {}
        | Action::Metricool {}
        | Action::ConnecterMetricool {}
        | Action::LireMetricool {}
        | Action::OublierMetricool {}
        | Action::RelierPublications { .. }
        | Action::RevoirPublications {}
        | Action::Langue {}
        | Action::ChangerLangue { .. }
        | Action::Preferences {}
        | Action::ChangerPreference { .. }
        | Action::OuvrirAuDemarrage { .. }
        | Action::DemanderNotifications {}
        | Action::Sauvegardes {}
        | Action::Sauvegarder {}
        | Action::RevenirASauvegarde { .. }
        | Action::Version {}
        | Action::DemanderVersion {}
        | Action::MettreAJour {}
        | Action::ChercherVersions { .. } => return Err(refus(CodeErreur::Interne, dit!("Régie n'a pas pu faire cette action. Relance-la, puis recommence."))),
    };
    annoncer(etat, &reponse);
    Ok(reponse)
}

fn annoncer(etat: &mut Etat, reponse: &Reponse) {
    let evenement = match reponse {
        // Les règles du contrôle : ce qui est prêt ou non change avec elles.
        Reponse::ChangerComptes(f) | Reponse::EcrireLecon(f) | Reponse::RetirerLecon(f) if f.action.is_some() => {
            etat.annonces.push(Evenement::Atelier);
            Evenement::Videos { videos: None }
        }
        Reponse::ChoisirDossierDesNouvelles(_) => Evenement::Atelier,
        Reponse::RetirerSonsTrouves(f) | Reponse::RendreSonsTrouves(f) if f.action.is_some() => {
            etat.annonces.push(Evenement::Atelier);
            Evenement::Bibliotheque
        }
        // Les vidéos d'une idée se lisent dans les fiches ; ses sons ne se proposent plus.
        Reponse::RetirerSource(f) if f.action.is_some() => {
            etat.annonces.extend([Evenement::Idees, Evenement::Bibliotheque]);
            Evenement::Atelier
        }
        Reponse::Rattacher(f) | Reponse::RetirerVideos(f) if f.action.is_some() => {
            etat.annonces.push(Evenement::Idees);
            Evenement::Videos { videos: None }
        }
        Reponse::CreerVideo(_) => {
            etat.annonces.extend([Evenement::Atelier, Evenement::Idees]);
            Evenement::Videos { videos: None }
        }
        Reponse::EcrireIdee(f) | Reponse::RetirerIdees(f) if f.action.is_some() => Evenement::Idees,
        Reponse::PoserQuestion(f) | Reponse::RepondreQuestion(f) | Reponse::RetirerQuestions(f) if f.action.is_some() => Evenement::Questions,
        Reponse::NoterAutomation(f) | Reponse::RetirerAutomations(f) if f.action.is_some() => Evenement::Automations,
        Reponse::ChangerListes(f) | Reponse::RetirerPolice(f) if f.action.is_some() => Evenement::Atelier,
        Reponse::Classer(f) | Reponse::RetirerMontages(f) | Reponse::Renommer(f) | Reponse::AjouterRetour(f) | Reponse::ModifierRetour(f) | Reponse::RetirerRetour(f) | Reponse::EcrireLegende(f) if f.action.is_some() => Evenement::Videos { videos: None },
        Reponse::ModifierElement(f) | Reponse::RetirerElements(f) | Reponse::RetirerPreuve(f) | Reponse::AjouterReclamation(f) | Reponse::ReglerReclamation(f) | Reponse::RetirerReclamation(f) if f.action.is_some() => Evenement::Bibliotheque,
        Reponse::Planifier(f) | Reponse::Constater(f) | Reponse::NoterChiffres(f) | Reponse::RetirerChiffres(f) if f.action.is_some() => Evenement::Videos { videos: None },
        Reponse::ChoisirMusique(f) | Reponse::ChangerMusique(f) | Reponse::Destiner(f) if f.action.is_some() => Evenement::Videos { videos: None },
        // Rendre le choix à Régie change la fiche sans rien laisser à annuler.
        Reponse::Designer(_) | Reponse::CreerTexte(_) | Reponse::EcrireTexte(regie_formats::TexteEcrit::Ecrit { .. }) => Evenement::Videos { videos: None },
        Reponse::Annuler(a) | Reponse::Retablir(a) => {
            // Une fiche qui revient à son état d'avant peut désigner une autre idée.
            etat.annonces.extend([Evenement::Atelier, Evenement::Idees, Evenement::Questions, Evenement::Automations]);
            // Seule une action hors de toute vidéo a pu toucher la bibliothèque.
            if a.video.is_none() {
                etat.annonces.push(Evenement::Bibliotheque);
            }
            Evenement::Videos { videos: a.video.clone().map(|v| vec![v]) }
        }
        _ => return,
    };
    etat.annonces.push(evenement);
}
