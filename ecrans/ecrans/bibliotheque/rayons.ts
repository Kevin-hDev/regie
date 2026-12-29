// Les rubriques de la bibliothèque sont un seul écran : l'adresse dit quel rayon il montre.
import { lien } from '../../coquille/route.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';

export const CHEMINS: Record<Rayon, string> = { musique: 'musiques', bruitage: 'bruitages', voix: 'voix', image: 'images' };
export const RAYONS = Object.keys(CHEMINS) as Rayon[];

/** La fiche d'un élément, dans sa rubrique. */
export const lienElement = (rayon: Rayon, id: string): string => lien(`${CHEMINS[rayon]}?element=${encodeURIComponent(id)}`);

/** Le rayon qu'un écran montre ; undefined ailleurs que dans la bibliothèque. */
export const rayonDe = (chemin: string): Rayon | undefined => RAYONS.find((rayon) => CHEMINS[rayon] === chemin);
