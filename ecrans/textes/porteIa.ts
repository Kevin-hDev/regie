// La porte des IA : la section des réglages et l'avis quand une IA écrit.
import { dit } from '../langue/dire.ts';
import { fr } from './francais.ts';

export const CONNECTER_IA = dit('Connecter une IA');
export const PHRASE = dit("Une IA installée sur cet ordinateur, comme Claude Code, peut tenir Régie à ta place.");
export const LAISSER = dit('Laisser une IA se connecter');
export const ELLE_PEUT = dit('Elle peut');
export const PEUT = [
	dit('Tout ce que tu fais dans Régie : trier, écrire, dater, poser une musique, relever des chiffres, ranger'),
	dit("Agir sur beaucoup de vidéos d'un coup : tu annules le tout d'un geste, dans l'historique"),
	dit('Lire tes vidéos, leurs textes et leurs paroles, tes idées et tes notes'),
	dit("Te poser une question sans s'arrêter : tu y réponds dans l'accueil, quand tu reviens"),
	dit('Ajouter à Régie un dossier de cet ordinateur'),
	dit("Savoir où est le dossier d'une vidéo, pour y ranger ce qu'elle fabrique"),
];
export const TES_NOTES_COMPRISES = dit("Dans le dossier d'une vidéo, elle lit tous les fichiers texte, tes notes comprises. Les fichiers qu'elle y dépose elle-même, Régie ne peut pas les annuler.");
export const ELLE_NE_PEUT_PAS = dit('Elle ne peut pas');
export const NE_PEUT_PAS = [
	dit('Publier sur tes réseaux : Régie ne le fait pour personne'),
	dit("Effacer une vidéo pour de bon : ce qu'elle jette va dans la corbeille"),
	dit('Ouvrir ou fermer cette porte'),
	dit('Connecter ou déconnecter Metricool et Fewchat'),
	dit("Revenir à une sauvegarde : elle peut seulement en faire une"),
	dit("Répondre à ta place aux questions qu'elle te pose"),
];
export const POUR_CLAUDE = dit('Pour Claude Code');
export const CLAUDE_A_BRANCHER = dit("Un clic lui donne le mode d'emploi de Régie et ses outils, pour toutes ses conversations sur cet ordinateur.");
export const BRANCHER = dit('Brancher Claude Code');
export const CLAUDE_BRANCHE = dit("Branché. Il connaît Régie dès sa prochaine conversation, et son mode d'emploi suit les mises à jour de Régie.");
export const DEBRANCHER = dit('Débrancher Claude Code');
export const AIDE_CLAUDE = dit("Colle ces deux lignes dans un terminal, une seule fois. Elles lui donnent le mode d'emploi de Régie et ses outils.");
export const POUR_AUTRE = dit('Pour une autre IA');
export const AIDE_AUTRE = dit('Ajoute ce réglage là où elle le demande.');
/** Ce que copie chaque bouton, pour un lecteur d'écran. */
export const LES_LIGNES = dit('les lignes pour Claude Code');
export const LE_REGLAGE = dit('le réglage pour une autre IA');
export const AUCUNE_DEMANDE = dit("Aucune demande depuis l'ouverture de Régie.");
export const derniereDemande = (quand: string): string => fr(dit`Dernière demande : ${quand}`);
export const SE_REVEILLE = dit("Fermée, Régie se réveille sans fenêtre quand ton IA l'appelle.");
export const uneIa = (quoi: string): string => dit`Une IA : ${quoi}`;
