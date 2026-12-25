// Un morceau retiré ailleurs (une IA, un autre écran) pendant qu'on le tient : il s'en va, et ce geste ne le renvoie pas.
import { expect, test, type Page } from '@playwright/test';
import { montage, morceau, parSeconde, partie, piste, tirer } from './montageDonnees.ts';
import { suivreErreurs } from './regard.ts';
import { jouer } from './videoDonnees.ts';

const RESTE = piste('p2', partie('b', 'matin', 6, { duree_s: 5 }));
const TENU = piste('p1', partie('a', 'pluie', 0, { duree_s: 6, volume: [{ t: 1, db: -19 }, { t: 4, db: -6 }] }));

test('un morceau retiré ailleurs pendant qu’on le tire : rien ne part, rien ne casse', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await montage(page, { pistes: [TENU, RESTE] });
	await jouer(page);
	const s = await parSeconde(page);
	await tirer(page, morceau(page, 'a'), s, 0, { tenir: true });
	joue.etat.fiche.musique.pistes = [RESTE];
	await joue.dire();
	await expect(morceau(page, 'a')).toHaveCount(0);
	await page.mouse.move(400, 700);
	await page.mouse.up();
	expect(joue.envois('changer_musique')).toEqual([]);
	await expect(morceau(page, 'b')).toBeVisible();
	expect(erreurs).toEqual([]);
});

for (const [nom, tenu] of [['un curseur', (page: Page) => page.getByRole('slider', { name: 'Fondu de fin' })], ['un point de volume', (page: Page) => page.locator('.point-volume').first()]] as const) {
	test(`un morceau retiré ailleurs pendant qu’on tient ${nom} : la liste revient, rien ne part`, async ({ page }) => {
		const erreurs = suivreErreurs(page);
		const joue = await montage(page, { pistes: [TENU, RESTE] });
		await jouer(page);
		await morceau(page, 'a').click();
		await expect(page.getByRole('heading', { name: 'Pluie fine' })).toBeVisible();
		// Attend aussi la fin de la protection contre le double-clic, qui rend le volet sourd à la souris quand il s'ouvre.
		await tenu(page).hover();
		const avant = await tenu(page).getAttribute('aria-valuetext');
		await tirer(page, tenu(page), 12, nom === 'un curseur' ? 0 : 8, { tenir: true });
		await expect(tenu(page)).not.toHaveAttribute('aria-valuetext', avant!);
		joue.etat.fiche.musique.pistes = [RESTE];
		await joue.dire();
		await expect(morceau(page, 'a')).toHaveCount(0);
		await expect(page.getByPlaceholder('Rechercher')).toBeVisible();
		await page.mouse.move(400, 700);
		await page.mouse.up();
		expect(joue.envois('changer_musique')).toEqual([]);
		expect(erreurs).toEqual([]);
	});
}
