// Où va l'image d'un plan dans le cadre. Tout se compte en part de l'image et du cadre : l'aperçu en 540 de large et l'export en
// 2160 montrent la même chose, une copie légère et son original aussi.
import type { CadragePlan } from '../plateforme/contrat/CadragePlan.ts';

/** En part de l'image d'origine. */
export type Rectangle = { x: number; y: number; l: number; h: number };
/** Comme celle d'un canvas : x' = a·x + c·y + e ; y' = b·x + d·y + f. */
export type Matrice = readonly [a: number, b: number, c: number, d: number, e: number, f: number];
export type Taille = { l: number; h: number };

/**
 * `coupe` : ce qu'on garde de l'image. `matrice` : mène ce morceau, ramené à un carré de côté 1 centré sur l'origine, à sa place
 * dans le cadre, en points de `cadre`, l'axe des y vers le bas.
 */
export function cadrage({ mode, zoom, rotation, x, y, miroir, coupe }: CadragePlan, source: Taille, cadre: Taille): { matrice: Matrice; coupe: Rectangle } {
	const garde = { x: coupe.gauche, y: coupe.haut, l: 1 - coupe.gauche - coupe.droite, h: 1 - coupe.haut - coupe.bas };
	const [sl, sh] = [garde.l * source.l, garde.h * source.h];
	const echelle = zoom * (mode === 'remplir' ? Math.max(cadre.l / sl, cadre.h / sh) : Math.min(cadre.l / sl, cadre.h / sh));
	return { matrice: poser({ l: sl * echelle * (miroir ? -1 : 1), h: sh * echelle }, rotation, cadre.l * (0.5 + x), cadre.h * (0.5 + y)), coupe: garde };
}

/** Un rectangle de cette taille, tourné autour de son centre, qui tombe en `x`, `y`, en points du cadre. `rotation` : en degrés, dans le sens des aiguilles. */
export function poser({ l, h }: Taille, rotation: number, x: number, y: number): Matrice {
	const [cos, sin] = [Math.cos((rotation * Math.PI) / 180), Math.sin((rotation * Math.PI) / 180)];
	return [cos * l, sin * l, -sin * h, cos * h, x, y];
}

/** Grossi autour du centre du cadre. */
export const grossir = ([a, b, c, d, e, f]: Matrice, fois: number, cadre: Taille): Matrice =>
	[a * fois, b * fois, c * fois, d * fois, cadre.l / 2 + (e - cadre.l / 2) * fois, cadre.h / 2 + (f - cadre.h / 2) * fois];
