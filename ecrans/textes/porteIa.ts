// La porte des IA : la section des réglages et l'avis quand une IA écrit.
import { fr } from './francais.ts';

export const CONNECTER_IA = 'Connecter une IA';
export const PHRASE = "Une IA installée sur cet ordinateur, comme Claude Code, peut tenir Régie à ta place.";
export const LAISSER = 'Laisser une IA se connecter';
export const ELLE_PEUT = 'Elle peut';
export const PEUT = [
	'Tout ce que tu fais dans Régie : trier, écrire, dater, poser une musique, relever des chiffres, ranger',
	"Agir sur beaucoup de vidéos d'un coup : tu annules le tout d'un geste, dans l'historique",
	'Lire tes vidéos, leurs textes et leurs paroles, tes idées et tes notes',
	"Te poser une question sans s'arrêter : tu y réponds dans l'accueil, quand tu reviens",
	'Ajouter à Régie un dossier de cet ordinateur',
	"Savoir où est le dossier d'une vidéo, pour y ranger ce qu'elle fabrique",
];
export const TES_NOTES_COMPRISES = "Dans le dossier d'une vidéo, elle lit tous les fichiers texte, tes notes comprises. Les fichiers qu'elle y dépose elle-même, Régie ne peut pas les annuler.";
export const ELLE_NE_PEUT_PAS = 'Elle ne peut pas';
export const NE_PEUT_PAS = [
	'Publier sur tes réseaux : Régie ne le fait pour personne',
	"Effacer une vidéo pour de bon : ce qu'elle jette va dans la corbeille",
	'Ouvrir ou fermer cette porte',
	"Répondre à ta place aux questions qu'elle te pose",
];
export const POUR_CLAUDE = 'Pour Claude Code';
export const CLAUDE_A_BRANCHER = "Un clic lui donne le mode d'emploi de Régie et ses outils, pour toutes ses conversations sur cet ordinateur.";
export const BRANCHER = 'Brancher Claude Code';
export const CLAUDE_BRANCHE = "Branché. Il connaît Régie dès sa prochaine conversation, et son mode d'emploi suit les mises à jour de Régie.";
export const DEBRANCHER = 'Débrancher Claude Code';
export const AIDE_CLAUDE = "Colle ces deux lignes dans un terminal, une seule fois. Elles lui donnent le mode d'emploi de Régie et ses outils.";
export const POUR_AUTRE = 'Pour une autre IA';
export const AIDE_AUTRE = 'Ajoute ce réglage là où elle le demande.';
/** Ce que copie chaque bouton, pour un lecteur d'écran. */
export const LES_LIGNES = 'les lignes pour Claude Code';
export const LE_REGLAGE = 'le réglage pour une autre IA';
export const AUCUNE_DEMANDE = "Aucune demande depuis l'ouverture de Régie.";
export const derniereDemande = (quand: string): string => fr(`Dernière demande : ${quand}`);
export const SE_REVEILLE = "Fermée, Régie se réveille sans fenêtre quand ton IA l'appelle.";
export const uneIa = (quoi: string): string => `Une IA : ${quoi}`;
