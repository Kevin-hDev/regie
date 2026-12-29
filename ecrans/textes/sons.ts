// Les sons trouvés dans les dossiers reliés, et les dossiers qui ne contiennent que des sons.
import { dit } from '../langue/dire.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';

export const DANS_TES_DOSSIERS = dit('Dans tes dossiers');
export const LECTURE_DOSSIERS = dit('Régie lit tes dossiers…');
export const SONS_TRONQUES = dit('Seuls les 5 000 premiers sons sont montrés.');
export const VOIR_LA_SUITE = dit('Voir la suite');
export const AJOUTER_AUX: Record<Exclude<Rayon, 'image'>, string> = { musique: dit('Ajouter aux musiques'), bruitage: dit('Ajouter aux bruitages'), voix: dit('Ajouter aux voix') };
export const ajouterAilleurs = (titre: string): string => dit`Choisir où ajouter « ${titre} »`;

export const QUESTION = dit('Ce dossier ne contient que des sons. Que veux-tu en faire ?');
export const EN_SONS = { titre: dit("M'en servir dans mes vidéos"), detail: dit('Tu les retrouves dans la Bibliothèque, sous « Dans tes dossiers ».') };
export const EN_VIDEOS = { titre: dit('Les finir et les publier'), detail: dit('Chaque son devient une vidéo à suivre, comme un podcast.') };
export const nombreSons = (nombre: number): string => (nombre === 0 ? dit('aucun son') : dit`${nombre} {0#son|sons}`);
export const sonsAjoutes = (nombre: number): string => dit`${nombre} {0#son ajouté|sons ajoutés}`;
