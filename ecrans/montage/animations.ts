// L'arrivée et le départ de ce qui est posé sur l'image. Sans rebond : l'élan se perd, il ne repart pas.
import { ANIMATION_S } from '../plateforme/contrat/bornes.ts';
import type { Animation } from '../plateforme/contrat/Animation.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';

/** `baisse` : en part de la hauteur du cadre. */
export type Presence = { opacite: number; echelle: number; baisse: number };

const ZOOM_DE = 0.8;
const GLISSE = 0.04;

const ralentir = (part: number) => 1 - (1 - Math.max(0, Math.min(1, part))) ** 3;

export function presence({ debut_s, duree_s, arrivee, depart }: Dessus, t: number): Presence {
	const dureeS = Math.min(ANIMATION_S, duree_s / 2);
	const [la, reste] = [anime(arrivee, (t - debut_s) / dureeS), anime(depart, (debut_s + duree_s - t) / dureeS)];
	return { opacite: la.opacite * reste.opacite, echelle: la.echelle * reste.echelle, baisse: la.baisse + reste.baisse };
}

function anime(animation: Animation, part: number): Presence {
	if (animation === 'aucune') return { opacite: 1, echelle: 1, baisse: 0 };
	const la = ralentir(part);
	return { opacite: la, echelle: animation === 'zoom' ? ZOOM_DE + (1 - ZOOM_DE) * la : 1, baisse: animation === 'glisser' ? GLISSE * (1 - la) : 0 };
}
