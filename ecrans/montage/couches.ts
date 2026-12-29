// Ce qu'il faut peindre à un instant du montage, sans rien peindre : l'aperçu, l'export et les images pour une IA partent d'ici.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { cadrage, type Matrice, type Rectangle, type Taille } from './cadrage.ts';
import { instantDuMedia, mediaDe, planA } from './temps.ts';

/** `instantS` : dans le média. `matrice` et `coupe` : voir `cadrage`. */
export type Couche = { plan: Id; media: Id; instantS: number; matrice: Matrice; coupe: Rectangle; opacite: number };

/** De la plus basse à la plus haute. Aucune passé la fin : il ne reste que le fond. */
export function couches(montage: Montage, t: number, cadre: Taille): Couche[] {
	const ici = planA(montage, t);
	if (ici === null) return [];
	const { plan, place } = ici;
	// Sans mesures, l'image remplit le cadre : déformée, elle se voit et se corrige ; absente, on la croirait noire.
	const { largeur, hauteur } = mediaDe(montage, plan.media)?.mesures ?? { largeur: null, hauteur: null };
	const source = largeur && hauteur ? { l: largeur, h: hauteur } : cadre;
	return [{ plan: plan.id, media: plan.media, instantS: instantDuMedia(plan, place, t), ...cadrage(plan.cadrage, source, cadre), opacite: plan.cadrage.opacite }];
}
