import { dit, virgule } from './dire.ts';

/** « Trier par : date » : l'espace, le signe et sa largeur changent d'une langue à l'autre. */
export const deuxPoints = (nom: string, valeur: string): string => dit`${nom} : ${valeur}`;

/** Un nombre tel qu'on l'écrit dans un champ, « -14,5 » ou « -14.5 » ; vide quand il manque. */
export const decimale = (valeur: number | null | undefined): string => String(valeur ?? '').replace('.', virgule());

/** Une énumération, sans virgule pour ce qui est absent. */
export const virgules = (morceaux: (string | false | null | undefined)[]): string => morceaux.filter(Boolean).join(dit(', '));
