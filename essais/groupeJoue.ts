// Un montage avec un texte, une photo et des sous-titres en plus, et la main qui y entoure plusieurs éléments.
import type { Page } from '@playwright/test';
import type { Dessus } from '../ecrans/plateforme/contrat/Dessus.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { montagePlein, pxParS } from './montagePlein.ts';

const STYLE = { police: 'inter', gras: true, taille: 96, couleur: '#ffffff', contour: null, fond: null, alignement: 'centre' as const, largeur: 0.86 };
const dessus = (id: string, debut_s: number, duree_s: number, contenu: Dessus['contenu']): Dessus => ({ id, debut_s, duree_s, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune', depart: 'aucune', contenu });
export const phrase = (id: string, dit: string, debut_s: number, fin_s: number) => ({ id, debut_s, fin_s, corrigee: false, mots: [{ texte: dit, debut_s, fin_s }] });

/** Le montage plein, et par-dessus : un texte de 1 à 4 s, une photo de 3 à 6 s, deux sous-titres sur la première voix. */
export function montageGarni(suite: Partial<MontageVu> = {}): MontageVu {
	const vu = montagePlein({ suite });
	vu.montage = {
		...vu.montage,
		dessus: [dessus('t', 1, 3, { sorte: 'texte', texte: 'Semis de mars', style: STYLE }), dessus('p', 3, 3, { sorte: 'media', media: 'recolte', depart_s: 0, largeur: 0.4 })],
		sous_titres: { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: [phrase('s1', 'Au printemps on sème', 0, 2), phrase('s2', 'puis on arrose', 2.2, 4.8)] }] },
	};
	return vu;
}

type Point = { x: number; y: number };
/** L'instant `t` au milieu d'une rangée des pistes : « film », « pv », « dessus 0 »… */
export async function au(page: Page, rangee: string, t: number): Promise<Point> {
	const { x, y, height } = (await page.locator(`[data-rangee="${rangee}"] .rail`).boundingBox())!;
	return { x: x + t * await pxParS(page), y: y + height / 2 };
}
/** Tire de `de` à `a`, comme une main, et lâche sauf si on demande de tenir. */
export async function cerner(page: Page, de: Point, a: Point, { tenir = false } = {}): Promise<void> {
	await page.mouse.move(de.x, de.y);
	await page.mouse.down();
	await page.mouse.move(a.x, a.y, { steps: 8 });
	if (!tenir) await page.mouse.up();
}
export const choisisIci = (page: Page) => page.locator('[data-partie][aria-pressed=true]').evaluateAll((boutons) => boutons.map((bouton) => bouton.getAttribute('data-partie')).sort().join(' '));
