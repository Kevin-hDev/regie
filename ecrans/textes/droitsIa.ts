// Les droits de l'IA : les cases des réglages, ce qu'elle peut toujours, ce qui reste à l'utilisateur.
import { dit } from '../langue/dire.ts';
import type { DroitIa } from '../plateforme/contrat/DroitIa.ts';

export const CE_QUE_TU_PERMETS = dit('Ce que tu permets à ton IA');
export const DECOCHE = dit("Décoche ce qu'elle ne doit pas faire : Régie le lui refusera, et lui dira pourquoi.");
/** Par groupe : le droit, sa case, ce qu'il couvre. */
export const DROITS: [string, [DroitIa, string, string][]][] = [
	[dit('Le travail sur tes vidéos'), [
		['videos', dit('Créer et ranger des vidéos'), dit('Les renommer, changer leur étape, choisir la version finale, dire pour quels réseaux elles sont.')],
		['textes', dit('Écrire des textes'), dit('Scripts, légendes, retours, idées, paroles corrigées, automations, erreurs à ne plus refaire.')],
		['fabriquer', dit('Fabriquer et ajouter des éléments'), dit('Musiques, couvertures, sous-titres, bibliothèque, boîte à outils.')],
		['sorties', dit('Noter les sorties et les chiffres'), dit('Dates, liens, vues, et la lecture de Metricool et de Fewchat.')],
	]],
	[dit('Ce qui retire ou défait'), [
		['retirer', dit('Retirer quelque chose de Régie'), dit("Une vidéo, un retour, une idée, un son. Les fichiers restent où ils sont, et ça s'annule.")],
		['jeter', dit('Mettre des fichiers à la corbeille'), dit("Ils restent dans la corbeille de l'ordinateur tant que tu ne la vides pas.")],
		['vider', dit("Vider l'historique et les anciennes versions"), dit("Et ce que Régie garde pour aller plus vite, dont le modèle qui écoute les paroles. Ça ne s'annule pas.")],
		['annuler', dit('Annuler ce que tu as fait'), dit('Et arrêter un travail que tu as lancé. Ce qu\'elle a fait elle-même, elle peut toujours l\'annuler.')],
		['sauvegardes', dit('Revenir à une sauvegarde'), dit("Et changer combien Régie en garde. Ton IA peut toujours en faire une de plus.")],
	]],
	[dit('Régie et ton ordinateur'), [
		['envoi', dit('Préparer un envoi vers ton téléphone'), dit("Elle choisit les fichiers et reçoit l'adresse de la page, qui se ferme au bout de dix minutes. Toi, tu scannes le code.")],
		['dossiers', dit('Désigner des dossiers et des fichiers'), dit('Ajouter ou retirer un dossier de vidéos, prendre un fichier de cet ordinateur, déplacer le dossier de Régie.')],
		['reglages', dit('Changer les réglages de Régie'), dit('Langue, thème, comptes, notifications, mises à jour. Pas ces cases.')],
	]],
];
export const TOUJOURS_PERMIS = dit('Toujours permis, porte ouverte');
export const PERMIS = [
	dit('Lire tes vidéos, leurs textes et leurs paroles, tes idées et tes notes'),
	dit("Te poser une question sans s'arrêter : tu y réponds dans l'accueil, quand tu reviens"),
	dit("Agir sur beaucoup de vidéos d'un coup : tu annules le tout d'un geste, dans l'historique"),
	dit("Savoir où est le dossier d'une vidéo, pour y ranger ce qu'elle fabrique"),
];
export const TES_NOTES_COMPRISES = dit("Dans le dossier d'une vidéo, elle lit tous les fichiers texte, tes notes comprises. Les fichiers qu'elle y dépose elle-même, Régie ne peut pas les annuler.");
export const TOUJOURS_A_TOI = dit('Toujours à toi');
export const A_TOI = [
	dit('Ouvrir ou fermer cette porte, et changer ces cases'),
	dit('Connecter ou déconnecter Metricool et Fewchat'),
	dit("Répondre à ta place aux questions qu'elle te pose"),
	dit('Débrancher Claude Code'),
	dit('Publier sur tes réseaux : Régie ne le fait pour personne'),
];
export const HORS_DE_REGIE = dit("Ces cases règlent ce qui passe par Régie. Une IA qui ouvre elle-même les fichiers de ton ordinateur n'est pas retenue par elles.");
