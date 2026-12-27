// Les images arrêtées, sur la règle du temps.
import { dit } from '../langue/dire.ts';

export const IMAGES_ARRETEES = dit('Images arrêtées');
export const VOULU = dit("C'est voulu");
export const voulue = (phrase: string): string => dit`${phrase} (voulue)`;
export const NOTE_VOULU = dit('Image arrêtée notée comme voulue');
export const PLUS_VOULU = dit("Cette image arrêtée n'est plus notée comme voulue");
