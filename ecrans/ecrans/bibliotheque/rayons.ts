// Les trois rubriques de la bibliothèque sont un seul écran : l'adresse dit quel rayon il montre.
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';

export const CHEMINS: Record<Rayon, string> = { musique: 'musiques', bruitage: 'bruitages', image: 'images' };
export const RAYONS = Object.keys(CHEMINS) as Rayon[];

/** Le rayon qu'un écran montre ; undefined ailleurs que dans la bibliothèque. */
export const rayonDe = (chemin: string): Rayon | undefined => RAYONS.find((rayon) => CHEMINS[rayon] === chemin);
