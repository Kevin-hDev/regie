// Des sons, des sous-titres et un texte d'abord, une image ensuite : rien ne se coupe, rien ne bouge, et tout s'exporte avant même l'image.
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import { bouton, feuille, ouvrirAExporter } from './exportDonnees.ts';
import { montagePlein, partie, piste, plan, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture } from './regard.ts';

const PHRASES = Array.from({ length: 5 }, (_, rang) => ({
	id: `s${rang}`, debut_s: rang * 1.7, fin_s: rang * 1.7 + 1.5, corrigee: false, mots: [{ texte: `semis ${rang + 1}`, debut_s: rang * 1.7, fin_s: rang * 1.7 + 1.5 }],
}));
function sonsSeuls(): MontageVu {
	const vu = montagePlein({ plans: [], pistes: [piste('pv', 'voix', partie('sv', 'v2', 0, 9)), piste('pm', 'musique', partie('sm', 'matin', 0, null, { volume: -19, fondu_fin_s: 1.5 }))] });
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias: [{ media: 'v2', phrases: PHRASES }] };
	return vu;
}
const duree = (page: Page) => page.locator('.instant + .discret');
const sousTitres = (page: Page) => page.locator('.pistes-dessus').getByRole('button', { name: /semis \d/ });

test('une image posée sur des sons ne coupe ni la voix, ni la musique, ni les sous-titres', async ({ page }) => {
	const { ailleurs } = await ouvrirAExporter(page, sonsSeuls());
	await expect(sousTitres(page)).toHaveCount(5);
	await expect(duree(page)).toHaveText('/ 0:09');
	const place = async (id: string) => (await page.locator('.morceau', { has: pose(page, id) }).boundingBox())!;
	const [voix, musique, dernier] = [await place('sv'), await place('sm'), (await sousTitres(page).last().boundingBox())!];
	await capture(page, 'sons-d-abord-avant');

	await ailleurs((montage) => ({ ...montage, plans: [plan('image', 'recolte', 3)] }));
	await expect(pose(page, 'image')).toBeVisible();
	await expect(sousTitres(page)).toHaveCount(5);
	await expect(duree(page)).toHaveText('/ 0:09');
	const proches = (a: { x: number; width: number }, b: { x: number; width: number }) => {
		expect(Math.abs(a.x - b.x)).toBeLessThan(2);
		expect(Math.abs(a.width - b.width)).toBeLessThan(2);
	};
	proches(await place('sv'), voix);
	proches(await place('sm'), musique);
	proches((await sousTitres(page).last().boundingBox())!, dernier);
	await capture(page, 'sons-d-abord-apres');
});

test('des sons sans aucune image s’exportent', async ({ page }) => {
	await ouvrirAExporter(page, sonsSeuls());
	await expect(bouton(page)).toBeEnabled();
	await bouton(page).click();
	await expect(feuille(page).getByRole('button', { name: 'Exporter' })).toBeEnabled();
});
