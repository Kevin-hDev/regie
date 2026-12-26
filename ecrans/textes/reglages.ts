// Les réglages.
import type { Auteur } from '../plateforme/contrat/Auteur.ts';
import type { Bilan } from '../plateforme/contrat/Bilan.ts';
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import { combien } from './francais.ts';

export const DOSSIERS = 'Mes dossiers de vidéos';
export const AUCUN_DOSSIER = 'Aucun dossier. Ajoute celui qui contient tes vidéos.';
export const ABSENT = 'Absent de cet ordinateur';
export const RETROUVER = 'Le retrouver';
export const RELIRE = 'Relire maintenant';
export const AJOUTER = 'Ajouter un dossier';
export const retirerDossier = (nom: string): string => `Retirer ${nom} de Régie`;
export const DOSSIER_RETIRE = 'Dossier retiré de Régie. Tes fichiers restent à leur place.';
export const bilan = ({ ajoutees, retrouvees, introuvables, sources_absentes }: Bilan): string => {
	const parties = [
		ajoutees > 0 && combien(ajoutees, 'vidéo ajoutée', 'vidéos ajoutées'),
		retrouvees > 0 && combien(retrouvees, 'fichier retrouvé', 'fichiers retrouvés'),
		introuvables > 0 && combien(introuvables, 'fichier introuvable', 'fichiers introuvables'),
		sources_absentes > 0 && combien(sources_absentes, 'dossier absent', 'dossiers absents'),
	].filter(Boolean);
	return parties.length === 0 ? 'Tout est à jour.' : `${parties.join(', ')}.`;
};

export const ETAPES = 'Étapes';
export const AIDE_ETAPES = 'Chaque vidéo suit une liste. À la dernière étape, elle est prête et quitte « À finir ». Tu peux dire ce qu’il faut avoir avant de sortir d’une étape.';
export const NOM_LISTE = 'Nom de la liste';
export const nomEtapeSaisie = (rang: number): string => `Nom de l'étape ${rang}`;
export const POUR_SORTIR = 'Pour en sortir';
export const RIEN_A_AVOIR = 'Rien';
export const EXIGENCES: Record<Exigence, string> = { video: 'La vidéo', script: 'Le script', couverture: 'La couverture', legende: 'La légende', musique: 'La musique', aucun_retour: 'Aucun retour ouvert', controle: 'Le contrôle passé' };
export const exigences = (liste: Exigence[]): string => liste.map((une, rang) => (rang === 0 ? EXIGENCES[une] : EXIGENCES[une].toLowerCase())).join(', ') || RIEN_A_AVOIR;
export const monter = (nom: string): string => `Monter ${nom}`;
export const descendre = (nom: string): string => `Descendre ${nom}`;
export const retirerEtape = (nom: string): string => `Retirer l'étape ${nom}`;
export const AJOUTER_ETAPE = 'Ajouter une étape';
export const NOUVELLE_ETAPE = 'Nouvelle étape';
export const AJOUTER_LISTE = 'Ajouter une liste';
export const NOUVELLE_LISTE = 'Nouvelle liste';
export const retirerListe = (nom: string): string => `Retirer la liste ${nom}`;
export const AU_MOINS = 'Une liste garde au moins 2 étapes.';
export const AU_PLUS = 'Une liste a 12 étapes au plus.';
export const ETAPES_CHANGEES = 'Étapes modifiées.';

export const HISTORIQUE = 'Historique';
export const AUCUNE_ACTION = "Rien pour l'instant. Ce que tu changes s'inscrit ici, pour pouvoir l'annuler.";
export const PAR: Record<Auteur, string> = { utilisateur: 'toi', ia: 'une IA', metricool: 'Metricool' };
export const annulerQuoi = (quoi: string): string => `Annuler : ${quoi}`;

export const DOSSIER_REGIE = 'Le dossier de Régie';
export const DOSSIER_AIDE = "Régie y garde tes étapes, tes retours et ce que tu crées avec elle. Tu peux le mettre dans un projet : il s'y déplace en entier, et les dossiers de vidéos que tu as ajoutés restent où ils sont.";
export const DEPLACER = 'Le déplacer';
export const deplace = (lieu: string): string => `Le dossier de Régie est maintenant ici : ${lieu}`;
export const ILLISIBLES = "Fiches que Régie n'arrive pas à lire. Elles sont mises de côté, jamais effacées.";
export const CONFLITS = 'Copies en conflit laissées par ton service de synchronisation. Régie ne les mélange pas toute seule.';
