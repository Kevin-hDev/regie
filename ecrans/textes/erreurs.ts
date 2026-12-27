// Les erreurs à ne plus refaire : la feuille qui les note, et leur rubrique.
import { dit } from '../langue/dire.ts';
import type { Verification } from '../plateforme/contrat/Verification.ts';
import { duree } from './temps.ts';

export const NE_PLUS_REFAIRE = dit('Ne plus refaire');
export const NOTER = dit('Noter');
export const ENREGISTRER = dit('Enregistrer');
export const NOTEE = dit('Erreur notée : Régie la contrôlera avant chaque publication.');
export const CHANGEE = dit('Erreur modifiée');
export const MISE_AU_REPOS = dit('Erreur mise au repos');
export const REPRISE = dit('Erreur contrôlée de nouveau');
export const RETIREE = dit('Erreur retirée');

export const PHRASE = dit("L'erreur, en une phrase");
export const PHRASE_VIDE = dit("Écris l'erreur en une phrase.");
export const PHRASE_EXEMPLE = dit('Le logo est coupé en haut');
export const PHRASE_FIGE = dit('Image arrêtée trop longtemps');
export const exemple = (titre: string, instant: string): string => dit`Exemple : « ${titre} », à ${instant}`;
export const exempleA = (instant: string): string => dit`Exemple noté à ${instant}`;

export const VERIFICATION = dit('Comment la vérifier');
export const VERIFICATIONS: Record<Verification['type'], string> = { a_regarder: dit('À regarder¦vérification'), fige: dit('Image arrêtée'), volume: dit('Volume du son'), duree: dit('Durée'), format: dit("Taille de l'image") };
export const COMMENT: Record<Verification['type'], string> = {
	a_regarder: dit('Régie te demandera de regarder, avant chaque publication.'),
	fige: dit("Régie mesure les images arrêtées, sauf celles que tu dis voulues."),
	volume: dit('Régie mesure déjà le volume : le point du contrôle rappellera cette erreur.'),
	duree: dit('Régie mesure déjà la durée : le point du contrôle rappellera cette erreur.'),
	format: dit("Régie mesure déjà la taille de l'image : le point du contrôle rappellera cette erreur."),
};
export const SEUIL = dit('À partir de');
export const seuil = (secondes: number): string => duree(secondes, { dixieme: true });
export const direVerification = (verification: Verification): string => (verification.type === 'fige' ? dit`${VERIFICATIONS.fige} ${seuil(verification.des_s)} ou plus` : VERIFICATIONS[verification.type]);
export const POUR_QUI = dit('Pour qui');
export const TOUTES = dit('Toutes les vidéos');
export const COMPTE_RETIRE = dit('Un compte retiré');

export const VIDE = dit("Note ici les erreurs que tu ne veux plus revoir : Régie les contrôle avant chaque publication. La liste se remplit avec « Ne plus refaire », sur un retour ou sur une image arrêtée, ou avec « Ajouter ».");
export const AJOUTER = dit('Ajouter');
export const AJOUTER_UNE_ERREUR = dit('Ajouter une erreur');
export const MODIFIER = dit("Modifier l'erreur");
export const LISTE = dit('Erreurs notées');
export const ACTIONS = dit('Actions sur cette erreur');
export const CHANGER = dit('Modifier');
export const REPOSER = dit('Mettre au repos');
export const REPRENDRE = dit('Contrôler de nouveau');
export const RETIRER = dit('Retirer');
export const AU_REPOS = dit('Au repos');
export const revenueDans = (videos: number): string => (videos === 0 ? dit('Jamais revenue') : dit`Revenue dans ${videos} {0#vidéo|vidéos}`);
export const EXEMPLE_PARTI = dit("La vidéo de l'exemple n'est plus dans Régie.");
/** « Image arrêtée. Toutes tes vidéos. » */
export const porteSur = (verification: string, compte: string): string => dit`${verification}. ${compte}.`;
