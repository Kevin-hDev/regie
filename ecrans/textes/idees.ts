// Les mots des idées et des accroches.
import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { GenreIdee } from '../plateforme/contrat/GenreIdee.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { phrase } from './chiffres.ts';
import { RESEAUX } from './francais.ts';

export const GENRES: Record<GenreIdee, string> = { idee: 'Idées', accroche: 'Accroches' };
/** Une seule, quand on la nomme dans une liste mêlée. */
export const NOM_GENRE: Record<GenreIdee, string> = { idee: 'Idée', accroche: 'Accroche' };
export const GENRE = 'Montrer';
export const AJOUTER = 'Ajouter';
export const AJOUTER_UNE: Record<GenreIdee, string> = { idee: 'Ajouter une idée', accroche: 'Ajouter une accroche' };
export const NOUVELLE: Record<GenreIdee, string> = { idee: 'Nouvelle idée', accroche: 'Nouvelle accroche' };
export const MODIFIER: Record<GenreIdee, string> = { idee: "Modifier l'idée", accroche: "Modifier l'accroche" };
export const VIDE: Record<GenreIdee, string> = {
	idee: "Aucune idée notée. Note ici ce qui te vient, puis fais-en une vidéo quand tu veux.",
	accroche: "Aucune accroche notée. Garde ici les premières phrases qui donnent envie de rester, puis commence une vidéo avec.",
};
export const VIDE_ETIQUETTE = 'Rien avec cette étiquette.';
export const TOUTES_ETIQUETTES = 'Toutes les étiquettes';
export const ETIQUETTE = 'Étiquette';
export const QUOI = 'Ce que tu notes';
export const UNE: Record<GenreIdee, string> = { idee: 'Une idée', accroche: 'Une accroche' };
export const PHRASE = 'En une phrase';
export const PHRASE_EXEMPLE: Record<GenreIdee, string> = { idee: 'Montrer comment je répare une chaise en dix minutes', accroche: 'Tu jettes encore tes chaises cassées ?' };
export const PHRASE_VIDE = 'Écris au moins une phrase.';
export const NOTES = 'Notes (facultatif)';
export const ETIQUETTES = 'Étiquettes (facultatif)';
export const ETIQUETTES_AIDE = 'Sépare-les par des virgules.';
export const TROP_D_ETIQUETTES = `${ETIQUETTES_MAX} étiquettes au plus, de ${ETIQUETTE_CARACTERES} caractères chacune.`;
export const LIEN = 'Lien (facultatif)';
export const NOTER = 'Noter';
export const ENREGISTRER = 'Enregistrer';
export const NOTEE: Record<GenreIdee, string> = { idee: 'Idée notée.', accroche: 'Accroche notée.' };
export const CHANGEE: Record<GenreIdee, string> = { idee: 'Idée modifiée.', accroche: 'Accroche modifiée.' };
export const RETIREE: Record<GenreIdee, string> = { idee: 'Idée retirée.', accroche: 'Accroche retirée.' };
export const actions = (phrase: string): string => `Actions : ${phrase}`;
export const EN_FAIRE_UNE_VIDEO = 'En faire une vidéo';
export const NOUVELLE_VIDEO = 'Nouvelle vidéo';
export const RATTACHER = 'Rattacher à une vidéo';
export const RATTACHEE: Record<GenreIdee, string> = { idee: 'Vidéo rattachée à cette idée.', accroche: 'Vidéo rattachée à cette accroche.' };
/** La vidéo avait déjà une autre origine de ce genre. */
export const ETAIT_RATTACHEE: Record<GenreIdee, string> = { idee: "Elle venait d'une autre, qui n'y est plus rattachée.", accroche: "Elle commençait par une autre, qui n'y est plus rattachée." };
export const DETACHER = "Détacher d'une vidéo";
export const DETACHEE = 'Vidéo détachée.';
/** Une IA a pu noter ce lien : on dit quel site il ouvre. D'un nom trop long on garde la fin, la seule partie qui dit chez qui on va. */
export const ouvrirLeLien = (lien: string): string => {
	const site = URL.canParse(lien) ? new URL(lien).host : lien;
	return `Ouvrir le lien (${site.length > 40 ? `…${site.slice(-39)}` : site})`;
};
export const MODIFIER_COURT = 'Modifier';
export const RETIRER = 'Retirer';
export const VIDEOS = 'Vidéos';
/** « 12 400 vues sur TikTok » */
export const vuesSur = (vues: number, reseau: Reseau): string => `${phrase('vues', vues)} sur ${RESEAUX[reseau]}`;

// La feuille « En faire une vidéo »
export const TITRE_VIDEO = 'Titre de la vidéo';
export const TITRE_VIDE = 'Donne un titre à la vidéo.';
export const ETAPES = "Liste d'étapes";
export const ACCROCHE = 'Accroche';
export const SANS_ACCROCHE = 'Aucune';
export const RANGER_DANS = 'Ranger dans';
/** Pas « Mes vidéos », son nom sur le disque : le dossier de l'utilisateur s'appelle souvent comme ça aussi. */
export const CHEZ_REGIE = 'Le dossier de Régie';
export const CREER = 'Créer la vidéo';
export const CREEE = 'Vidéo créée.';
export const AUTRE_DOSSIER = 'Un autre dossier…';
export const AVEC_PLACES = 'Avec les six sous-dossiers de Régie';
export const SERA_SUIVI = 'Elle suivra aussi le dossier choisi : chacun de ses sous-dossiers devient une vidéo.';
export const ceQuiSePasse = (places: boolean, accroche: boolean): string => {
	const dedans = places ? 'une place pour chaque chose : script, images, clips, sons, montage et publication' : 'un fichier pour ton script';
	return `Régie crée un dossier pour cette vidéo, avec ${dedans}.${accroche ? ' Le script commence par ton accroche.' : ''}`;
};
