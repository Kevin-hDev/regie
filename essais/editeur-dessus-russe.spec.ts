// En russe, les mots les plus longs : les volets, les réglages et les trois rangées des pistes, à regarder.
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { STYLES_DE_TEXTE } from '../ecrans/ecrans/montage/styles/stylesDeTexte.ts';
import { montagePlein, ouvrirPlein, pose } from './montagePlein.ts';
import { expect, test } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';

function troisRangees(): MontageVu {
	const vu = montagePlein();
	const dessus = (id: string, debut_s: number) => ({ id, debut_s, duree_s: 6, x: 0, y: 0, rotation: 0, opacite: 1, arrivee: 'aucune' as const, depart: 'aucune' as const, contenu: { sorte: 'texte' as const, texte: 'Arroser le soir', style: STYLES_DE_TEXTE.find(({ cle }) => cle === 'etiquette')!.style } });
	vu.montage.dessus = [dessus('t1', 0), dessus('t2', 2)];
	const mots = ['puis', 'on', 'arrose'].map((texte, rang) => ({ texte, debut_s: rang, fin_s: rang + 1 }));
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: [{ id: 's1', debut_s: 0, fin_s: 3, corrigee: false, mots }] }] };
	return vu;
}

test('en russe : rien n’est coupé', async ({ page }) => {
	await ouvrirPlein(page, troisRangees(), { langue: 'ru' } as never);
	const volet = page.locator('.rail-ajouts').getByRole('button');
	await expect(page.locator('.pistes-montage .dessus-piste')).toHaveCount(3);
	await volet.nth(2).click();
	await pose(page, 't1').click();
	await expect(page.locator('.volet-reglages textarea')).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `c1-russe-textes-${THEME}`);
	await volet.nth(3).click();
	await pose(page, 'v1/s1').click();
	await sansFauteGrave(page);
	await capture(page, `c1-russe-sous-titres-${THEME}`);
});
