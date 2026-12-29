// L'arrivée et le départ de ce qui est posé sur l'image. Sans rebond : l'élan se perd, il ne repart pas.
import { ANIMATION_S } from '../plateforme/contrat/bornes.ts';
import type { Animation } from '../plateforme/contrat/Animation.ts';
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Matrice, Rectangle } from './cadrage.ts';
import { compterMots, lettresDe } from './composition.ts';
import type { Vu } from './morceaux.ts';

/** Ce qu'on voit d'une image qui se découvre : sa part `part`, contre son bord du bas, contre celui du haut, ou autour de son milieu. */
export type Decouverte = { bord: 'bas' | 'haut' | 'milieu'; part: number };
/** `baisse` : en part de la hauteur du cadre. `tourne` : en degrés. `flou` : de 0, net, à 1. */
export type Presence = { opacite: number; echelle: number; baisse: number; tourne: number; flou: number; decouverte?: Decouverte };

const ZOOM_DE = 0.8;
const GLISSE = 0.04;
const TOURNE = 8;
/** Une lettre, un mot : ils ne vont plus vite que pour tenir dans la moitié de ce qui s'anime. */
const LETTRE_S = 0.045;
const MOT_S = 0.18;
/** Le fondu d'un mot. */
export const FONDU_S = 0.1;

const ralentir = (part: number) => 1 - (1 - Math.max(0, Math.min(1, part))) ** 3;
/** Où en est un fondu, par huitièmes : chaque pas est une image de plus à écrire. Il part de haut, sinon une image sortirait vide. */
export const fondre = (part: number): number => Math.round(8 * (0.4 + 0.6 * Math.max(0, Math.min(1, part)))) / 8;

export function presence({ debut_s, duree_s, arrivee, depart }: Dessus, t: number): Presence {
	const dureeS = Math.min(ANIMATION_S, duree_s / 2);
	const [la, reste] = [anime(arrivee, (t - debut_s) / dureeS, 'bas'), anime(depart, (debut_s + duree_s - t) / dureeS, 'haut')];
	return {
		opacite: la.opacite * reste.opacite, echelle: la.echelle * reste.echelle, baisse: la.baisse + reste.baisse, tourne: reste.tourne - la.tourne, flou: Math.max(la.flou, reste.flou),
		decouverte: la.decouverte ?? reste.decouverte,
	};
}

/** `monte` : le bord d'où part ce qui monte. Il arrive par le bas et s'en va par le haut. */
function anime(animation: Animation, part: number, monte: 'bas' | 'haut'): Presence {
	const la = ralentir(part);
	const [pose, enFondu] = [{ opacite: 1, echelle: 1, baisse: 0, tourne: 0, flou: 0 }, { opacite: la, echelle: 1, baisse: 0, tourne: 0, flou: 0 }];
	const decouvrir = (bord: Decouverte['bord']): Presence => (la < 1 ? { ...pose, decouverte: { bord, part: la } } : pose);
	switch (animation) {
		case 'fondu': return enFondu;
		case 'zoom': return { ...enFondu, echelle: ZOOM_DE + (1 - ZOOM_DE) * la };
		case 'glisser': return { ...enFondu, baisse: GLISSE * (1 - la) };
		case 'flou': return { ...enFondu, flou: 1 - la };
		case 'tourner': return { ...enFondu, tourne: TOURNE * (1 - la) };
		case 'monter': return decouvrir(monte);
		case 'descendre': return decouvrir(monte === 'bas' ? 'haut' : 'bas');
		case 'ouvrir': return decouvrir('milieu');
		case 'aucune': case 'lettres': case 'mots': return pose;
	}
}

/** Ce qui est écrit d'un texte dont les lettres ou les mots arrivent, ou s'en vont, un à un. Vide : tout. */
export function vuA(texte: string, { debut_s, duree_s, arrivee, depart }: Dessus, t: number): Vu {
	const [depuis, reste] = [t - debut_s, debut_s + duree_s - t];
	const ici = (sorte: Animation, combien: number, chaqueS: number) => {
		const pas = Math.min(chaqueS, duree_s / 2 / combien);
		const passes = Math.min(arrivee === sorte ? depuis / pas : Infinity, depart === sorte ? reste / pas : Infinity);
		return { rang: Math.floor(passes), entre: (passes % 1) * pas };
	};
	if (arrivee === 'lettres' || depart === 'lettres') {
		const lettres = lettresDe(texte).length;
		const { rang } = ici('lettres', lettres, LETTRE_S);
		if (rang + 1 < lettres) return { lettres: rang + 1 };
	}
	if (arrivee === 'mots' || depart === 'mots') {
		const mots = compterMots(texte);
		const { rang, entre } = ici('mots', mots, MOT_S);
		const vus = rang + fondre(entre / Math.min(FONDU_S, duree_s / 2 / mots));
		if (vus < mots) return { vus };
	}
	return {};
}

/** L'image à moitié découverte : ce qu'on en garde, et où cela va. Voir `cadrage`. */
export function decouvrir({ bord, part }: Decouverte, [a, b, c, d, e, f]: Matrice, coupe: Rectangle): { matrice: Matrice; coupe: Rectangle } {
	if (bord === 'milieu') return { matrice: [a * part, b * part, c, d, e, f], coupe: { ...coupe, x: coupe.x + (coupe.l * (1 - part)) / 2, l: coupe.l * part } };
	// Le bord reste en place ; l'image passe derrière lui.
	const decale = ((bord === 'bas' ? 1 : -1) * (1 - part)) / 2;
	return { matrice: [a, b, c * part, d * part, e + c * decale, f + d * decale], coupe: { ...coupe, y: bord === 'bas' ? coupe.y : coupe.y + coupe.h * (1 - part), h: coupe.h * part } };
}
