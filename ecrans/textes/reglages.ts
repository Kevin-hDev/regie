// Les réglages.
import { dit } from '../langue/dire.ts';
import type { Auteur } from '../plateforme/contrat/Auteur.ts';
import type { Bilan } from '../plateforme/contrat/Bilan.ts';
import type { Exigence } from '../plateforme/contrat/Exigence.ts';

export const DOSSIERS = dit('Mes dossiers');
export const AUCUN_DOSSIER = dit('Aucun dossier. Ajoute celui qui contient tes vidéos.');
export const ABSENT = dit('Absent de cet ordinateur');
export const RETROUVER = dit('Le retrouver');
export const RELIRE = dit('Relire maintenant');
export const AJOUTER = dit('Ajouter un dossier');
export const retirerDossier = (nom: string): string => dit`Retirer ${nom} de Régie`;
export const DOSSIER_RETIRE = dit('Dossier retiré de Régie. Tes fichiers restent à leur place.');
export const bilan = ({ ajoutees, retrouvees, introuvables, sources_absentes }: Bilan): string => {
	const parties = [
		ajoutees > 0 && dit`${ajoutees} {0#vidéo ajoutée|vidéos ajoutées}`,
		retrouvees > 0 && dit`${retrouvees} {0#fichier retrouvé|fichiers retrouvés}`,
		introuvables > 0 && dit`${introuvables} {0#fichier introuvable|fichiers introuvables}`,
		sources_absentes > 0 && dit`${sources_absentes} {0#dossier absent|dossiers absents}`,
	].filter(Boolean);
	return parties.length === 0 ? dit('Tout est à jour.') : dit`${parties.join(dit(', '))}.`;
};

export const ETAPES = dit('Étapes');
export const AIDE_ETAPES = dit('Chaque vidéo suit une liste. À la dernière étape, elle est prête et quitte « À finir ». Tu peux dire ce qu’il faut avoir avant de sortir d’une étape.');
export const NOM_LISTE = dit('Nom de la liste');
export const nomEtapeSaisie = (rang: number): string => dit`Nom de l'étape ${rang}`;
export const POUR_SORTIR = dit('Pour en sortir');
const RIEN_A_AVOIR = dit('Rien');
export const EXIGENCES: Record<Exigence, string> = { video: dit('La vidéo'), script: dit('Le script'), couverture: dit('La couverture'), legende: dit('La légende'), musique: dit('La musique'), aucun_retour: dit('Aucun retour ouvert'), controle: dit('Le contrôle passé') };
export const exigences = (liste: Exigence[]): string => liste.map((une, rang) => (rang === 0 ? EXIGENCES[une] : EXIGENCES[une].toLowerCase())).join(dit(', ')) || RIEN_A_AVOIR;
export const monter = (nom: string): string => dit`Monter ${nom}`;
export const descendre = (nom: string): string => dit`Descendre ${nom}`;
export const retirerEtape = (nom: string): string => dit`Retirer l'étape ${nom}`;
export const AJOUTER_ETAPE = dit('Ajouter une étape');
export const NOUVELLE_ETAPE = dit('Nouvelle étape');
export const AJOUTER_LISTE = dit('Ajouter une liste');
export const NOUVELLE_LISTE = dit('Nouvelle liste');
export const retirerListe = (nom: string): string => dit`Retirer la liste ${nom}`;
export const AU_MOINS = dit('Une liste garde au moins 2 étapes.');
export const AU_PLUS = dit('Une liste a 12 étapes au plus.');
export const ETAPES_CHANGEES = dit('Étapes modifiées.');

export const HISTORIQUE = dit('Historique');
export const AUCUNE_ACTION = dit("Rien pour l'instant. Ce que tu changes s'inscrit ici, pour pouvoir l'annuler.");
export const PAR: Record<Auteur, string> = { utilisateur: dit('toi'), ia: dit('une IA'), metricool: 'Metricool' };
export const annulerQuoi = (quoi: string): string => dit`Annuler : ${quoi}`;
export const retablirQuoi = (quoi: string): string => dit`Rétablir : ${quoi}`;
/** Une action de l'historique. */
export const ANNULEE = dit('annulée');

export const DOSSIER_REGIE = dit('Le dossier de Régie');
export const DOSSIER_AIDE = dit("Régie y garde tes étapes, tes retours et ce que tu crées avec elle. Tu peux le mettre dans un projet : il s'y déplace en entier, et les dossiers de vidéos que tu as ajoutés restent où ils sont.");
export const DEPLACER = dit('Le déplacer');
export const deplace = (lieu: string): string => dit`Le dossier de Régie est maintenant ici : ${lieu}`;
export const ILLISIBLES = dit("Fiches que Régie n'arrive pas à lire. Elles sont mises de côté, jamais effacées.");
export const CONFLITS = dit('Copies en conflit laissées par ton service de synchronisation. Régie ne les mélange pas toute seule.');

export const nouvellesDans = (dossier: string): string => dit`Nouvelles vidéos dans : ${dossier}`;
export const nouvellesSansProjet = (dossier: string): string => dit`Nouvelles vidéos sans projet dans : ${dossier}`;
export const CHANGER_DOSSIER = dit('Changer…');
export const REMETTRE_DOSSIER = dit('Remettre');
export const changerLesNouvelles = (projet: string | null): string => (projet === null ? dit('Changer le dossier des nouvelles vidéos sans projet') : dit`Changer le dossier des nouvelles vidéos de ${projet}`);
export const remettreLesNouvelles = (projet: string | null): string => (projet === null ? dit('Remettre le dossier d’origine pour les vidéos sans projet') : dit`Remettre le dossier d’origine pour les vidéos de ${projet}`);
