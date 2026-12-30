// Les mots des idées et des accroches.
import { dit, enSuite } from '../langue/dire.ts';
import { ETIQUETTE_CARACTERES, ETIQUETTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { GenreIdee } from '../plateforme/contrat/GenreIdee.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { phrase } from './chiffres.ts';
import { RESEAUX } from './francais.ts';

export const GENRES: Record<GenreIdee, string> = { idee: dit('Idées'), accroche: dit('Accroches') };
/** Une seule, quand on la nomme dans une liste mêlée. */
export const NOM_GENRE: Record<GenreIdee, string> = { idee: dit('Idée'), accroche: dit('Accroche') };
export const GENRE = dit('Montrer');
export const AJOUTER = dit('Ajouter');
export const AJOUTER_UNE: Record<GenreIdee, string> = { idee: dit('Ajouter une idée'), accroche: dit('Ajouter une accroche') };
export const NOUVELLE: Record<GenreIdee, string> = { idee: dit('Nouvelle idée'), accroche: dit('Nouvelle accroche') };
export const MODIFIER: Record<GenreIdee, string> = { idee: dit("Modifier l'idée"), accroche: dit("Modifier l'accroche") };
export const VIDE: Record<GenreIdee, string> = {
	idee: dit("Aucune idée notée. Note ici ce qui te vient, puis fais-en une vidéo quand tu veux."),
	accroche: dit("Aucune accroche notée. Garde ici les premières phrases qui donnent envie de rester, puis commence une vidéo avec."),
};
export const VIDE_ETIQUETTE = dit('Rien avec cette étiquette.');
export const TOUTES_ETIQUETTES = dit('Toutes les étiquettes');
export const ETIQUETTE = dit('Étiquette');
export const QUOI = dit('Ce que tu notes');
export const UNE: Record<GenreIdee, string> = { idee: dit('Une idée'), accroche: dit('Une accroche') };
export const PHRASE = dit('En une phrase');
export const PHRASE_EXEMPLE: Record<GenreIdee, string> = { idee: dit('Montrer comment je répare une chaise en dix minutes'), accroche: dit('Tu jettes encore tes chaises cassées ?') };
export const PHRASE_VIDE = dit('Écris au moins une phrase.');
export const NOTES = dit('Notes (facultatif)');
export const ETIQUETTES = dit('Étiquettes (facultatif)');
export const ETIQUETTES_AIDE = dit('Sépare-les par des virgules.');
export const TROP_D_ETIQUETTES = dit`${ETIQUETTES_MAX} étiquettes au plus, de ${ETIQUETTE_CARACTERES} caractères chacune.`;
export const LIEN = dit('Lien (facultatif)');
export const NOTER = dit('Noter');
export const ENREGISTRER = dit('Enregistrer');
export const NOTEE: Record<GenreIdee, string> = { idee: dit('Idée notée.'), accroche: dit('Accroche notée.') };
export const CHANGEE: Record<GenreIdee, string> = { idee: dit('Idée modifiée.'), accroche: dit('Accroche modifiée.') };
export const RETIREE: Record<GenreIdee, string> = { idee: dit('Idée retirée.'), accroche: dit('Accroche retirée.') };
export const actions = (phrase: string): string => dit`Actions : ${phrase}`;
export const EN_FAIRE_UNE_VIDEO = dit('En faire une vidéo');
export const NOUVELLE_VIDEO = dit('Nouvelle vidéo');
export const RATTACHER = dit('Rattacher à une vidéo');
export const RATTACHEE: Record<GenreIdee, string> = { idee: dit('Vidéo rattachée à cette idée.'), accroche: dit('Vidéo rattachée à cette accroche.') };
/** La vidéo avait déjà une autre origine de ce genre. */
export const ETAIT_RATTACHEE: Record<GenreIdee, string> = { idee: dit("Elle venait d'une autre, qui n'y est plus rattachée."), accroche: dit("Elle commençait par une autre, qui n'y est plus rattachée.") };
export const DETACHER = dit("Détacher d'une vidéo");
export const DETACHEE = dit('Vidéo détachée.');
/** Une IA a pu noter ce lien : on dit quel site il ouvre. D'un nom trop long on garde la fin, la seule partie qui dit chez qui on va. */
export const ouvrirLeLien = (lien: string): string => {
	const site = URL.canParse(lien) ? new URL(lien).host : lien;
	return dit`Ouvrir le lien (${site.length > 40 ? `…${site.slice(-39)}` : site})`;
};
export const MODIFIER_COURT = dit('Modifier');
export const RETIRER = dit('Retirer');
export const VIDEOS = dit('Vidéos');
/** « 12 400 vues sur TikTok » */
export const vuesSur = (vues: number, reseau: Reseau): string => dit`${phrase('vues', vues)} sur ${RESEAUX[reseau]}`;

// La feuille « En faire une vidéo »
export const TITRE_VIDEO = dit('Titre de la vidéo');
export const TITRE_VIDE = dit('Donne un titre à la vidéo.');
export const ETAPES = dit("Liste d'étapes");
export const ACCROCHE = dit('Accroche');
export const SANS_ACCROCHE = dit('Aucune');
export const RANGER_DANS = dit('Ranger dans');
/** Pas « Mes vidéos », son nom sur le disque : le dossier de l'utilisateur s'appelle souvent comme ça aussi. */
export const CHEZ_REGIE = dit('Le dossier de Régie');
export const CREER = dit('Créer la vidéo');
export const CREEE = dit('Vidéo créée.');
export const AUTRE_DOSSIER = dit('Un autre dossier…');
export const AVEC_PLACES = dit('Avec les six sous-dossiers de Régie');
export const rangeeDans = (dossier: string): string => dit`La vidéo sera rangée dans « ${dossier} ».`;
export const SERA_SUIVI = dit('Elle suivra aussi le dossier choisi : chacun de ses sous-dossiers devient une vidéo.');
export const ceQuiSePasse = (places: boolean, accroche: boolean): string => {
	const dedans = places ? dit('une place pour chaque chose : script, images, clips, sons, montage et publication') : dit('un fichier pour ton script');
	return enSuite(dit`Régie crée un dossier pour cette vidéo, avec ${dedans}.`, accroche && dit('Le script commence par ton accroche.'));
};
