// Les erreurs à ne plus refaire : la feuille qui les note, et leur rubrique.
import type { Verification } from '../plateforme/contrat/Verification.ts';
import { combien } from './francais.ts';
import { duree } from './temps.ts';

export const NE_PLUS_REFAIRE = 'Ne plus refaire';
export const NOTER = 'Noter';
export const ENREGISTRER = 'Enregistrer';
export const RENONCER = 'Renoncer';
export const NOTEE = 'Erreur notée : Régie la contrôlera avant chaque publication.';
export const CHANGEE = 'Erreur modifiée';
export const MISE_AU_REPOS = 'Erreur mise au repos';
export const REPRISE = 'Erreur contrôlée de nouveau';
export const RETIREE = 'Erreur retirée';

export const PHRASE = "L'erreur, en une phrase";
export const PHRASE_VIDE = "Écris l'erreur en une phrase.";
export const PHRASE_EXEMPLE = 'Le logo est coupé en haut';
export const PHRASE_FIGE = 'Image arrêtée trop longtemps';
export const exemple = (titre: string, instant: string): string => `Exemple : « ${titre} », à ${instant}`;
export const exempleA = (instant: string): string => `Exemple noté à ${instant}`;

export const VERIFICATION = 'Comment la vérifier';
export const VERIFICATIONS: Record<Verification['type'], string> = { a_regarder: 'À regarder', fige: 'Image arrêtée', volume: 'Volume du son', duree: 'Durée', format: "Taille de l'image" };
export const COMMENT: Record<Verification['type'], string> = {
	a_regarder: 'Régie te demandera de regarder, avant chaque publication.',
	fige: "Régie mesure les images arrêtées, sauf celles que tu dis voulues.",
	volume: 'Régie mesure déjà le volume : le point du contrôle rappellera cette erreur.',
	duree: 'Régie mesure déjà la durée : le point du contrôle rappellera cette erreur.',
	format: "Régie mesure déjà la taille de l'image : le point du contrôle rappellera cette erreur.",
};
export const SEUIL = 'Plus de';
export const seuil = (secondes: number): string => duree(secondes, { dixieme: true });
export const direVerification = (verification: Verification): string => (verification.type === 'fige' ? `${VERIFICATIONS.fige} plus de ${seuil(verification.max_s)}` : VERIFICATIONS[verification.type]);
export const POUR_QUI = 'Pour qui';
export const TOUTES = 'Toutes les vidéos';
export const COMPTE_RETIRE = 'Un compte retiré';

export const VIDE = "Note ici les erreurs que tu ne veux plus revoir : Régie les contrôle avant chaque publication. La liste se remplit avec « Ne plus refaire », sur un retour ou sur une image arrêtée, ou avec « Ajouter ».";
export const AJOUTER = 'Ajouter';
export const AJOUTER_UNE_ERREUR = 'Ajouter une erreur';
export const MODIFIER = "Modifier l'erreur";
export const LISTE = 'Erreurs notées';
export const ACTIONS = 'Actions sur cette erreur';
export const CHANGER = 'Modifier';
export const REPOSER = 'Mettre au repos';
export const REPRENDRE = 'Contrôler de nouveau';
export const RETIRER = 'Retirer';
export const AU_REPOS = 'Au repos';
export const revenueDans = (videos: number): string => (videos === 0 ? 'Jamais revenue' : `Revenue dans ${combien(videos, 'vidéo')}`);
export const EXEMPLE_PARTI = "La vidéo de l'exemple n'est plus dans Régie.";
