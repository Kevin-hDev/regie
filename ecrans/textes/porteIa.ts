// La porte des IA : la section des réglages et l'avis quand une IA écrit.
import { fr } from './francais.ts';

export const CONNECTER_IA = 'Connecter une IA';
export const PHRASE = "Une IA installée sur cet ordinateur, comme Claude Code, peut lire tes vidéos et t'aider.";
export const LAISSER = 'Laisser une IA se connecter';
export const ELLE_PEUT = 'Elle peut';
export const PEUT = [
	'Lire tes vidéos : ce qui leur manque, leurs textes, leurs paroles, tes retours et leurs chiffres',
	'Lire tes idées et tes erreurs à ne plus refaire, et chercher dans ta bibliothèque',
	"Créer une vidéo, et changer l'étape de celles qui ne sont pas encore en ligne",
	"Savoir où est le dossier d'une vidéo, pour y ranger ce qu'elle fabrique",
	'Répondre à un retour et le passer à fait',
	'Écrire un script, une légende ou une idée',
	'Noter des chiffres',
	'Choisir la version à regarder',
];
export const TES_NOTES_COMPRISES = "Dans le dossier d'une vidéo, elle lit tous les fichiers texte, tes notes comprises. Les fichiers qu'elle y dépose elle-même, Régie ne peut pas les annuler.";
export const ELLE_NE_PEUT_PAS = 'Elle ne peut pas';
export const NE_PEUT_PAS = [
	'Supprimer quoi que ce soit dans Régie',
	'Publier, programmer, dire une vidéo en ligne ou envoyer au téléphone',
	'Changer tes réglages ou tes dossiers',
	'Lancer un programme',
];
export const POUR_CLAUDE = 'Pour Claude Code';
export const AIDE_CLAUDE = 'Colle cette ligne dans un terminal, une seule fois.';
export const POUR_AUTRE = 'Pour une autre IA';
export const AIDE_AUTRE = 'Ajoute ce réglage là où elle le demande.';
/** Ce que copie chaque bouton, pour un lecteur d'écran. */
export const LA_LIGNE = 'la ligne pour Claude Code';
export const LE_REGLAGE = 'le réglage pour une autre IA';
export const AUCUNE_DEMANDE = "Aucune demande depuis l'ouverture de Régie.";
export const derniereDemande = (quand: string): string => fr(`Dernière demande : ${quand}`);
export const RESTER_OUVERTE = 'Régie doit rester ouverte.';
export const uneIa = (quoi: string): string => `Une IA : ${quoi}`;
