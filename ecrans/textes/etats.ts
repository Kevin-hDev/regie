// Ce que dit une zone qui attend des données.
import { dit } from '../langue/dire.ts';

export const LECTURE = dit('Lecture en cours…');
export const LECTURE_LONGUE = dit('La lecture prend plus de temps que prévu. Patiente, ou réessaie.');
export const PEUT_ETRE_ANCIEN = dit('Les données tardent : ce que tu vois peut être ancien.');
export const depuisLaDerniereLecture = (message: string): string => dit`${message} Ce que tu vois date de la dernière lecture.`;
export const REESSAYER = dit('Réessayer');
export const PANNE = dit('Écran en panne');
export const ECRAN_EN_PANNE = dit("Cet écran n'a pas pu s'afficher. Tes vidéos ne sont pas touchées, et les autres écrans marchent. Réessaie, ou relance Régie si ça recommence.");
