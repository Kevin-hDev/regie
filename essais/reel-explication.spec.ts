// Les 16 pages de l'exemple avec leur explication ouverte, en grand et à l'étroit.
import { expect } from '@playwright/test';
import { EXPLICATIONS, EXPLIQUER } from '../ecrans/textes/explications.ts';
import { fr } from '../ecrans/textes/francais.ts';
import { DEJA_LUES } from './dejaLues.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

for (const [largeur, nom] of [[1280, 'large'], [640, 'etroit']] as const) {
	test(`chaque page s'explique, ${nom}`, async ({ page, reel }) => {
		test.setTimeout(90_000);
		const erreurs = suivreErreurs(page);
		await page.setViewportSize({ width: largeur, height: 800 });
		await page.addInitScript((cle) => { if (location.protocol === 'http:') localStorage.removeItem(cle); }, DEJA_LUES.name);
		await reel.lancer('Films');
		await page.goto(reel.adresse);
		await page.getByRole('button', { name: 'Essayer avec un exemple', exact: true }).click();
		await expect(page.getByText("Tu es dans l'exemple.")).toBeVisible();
		for (const [adresse, textes] of Object.entries(EXPLICATIONS)) {
			await page.goto(`${reel.adresse}/#/${adresse}`);
			const bande = page.getByRole('region', { name: EXPLIQUER, exact: true });
			for (const texte of Object.values(textes)) await expect(bande).toContainText(fr(texte));
			// Tout le texte se voit sans défiler, et rien ne dépasse sur le côté.
			expect(await bande.evaluate((zone) => [zone.scrollHeight - zone.clientHeight, zone.scrollWidth - zone.clientWidth]), adresse).toEqual([0, 0]);
			expect((await page.getByRole('main').boundingBox())!.height, adresse).toBeGreaterThan(300);
			// Le bouton « ? » ne prend pas la place du titre : seul le mois du calendrier, le plus long, se coupe à l'étroit.
			if (adresse !== 'calendrier') expect(await page.locator('header h1').evaluate((titre) => titre.scrollWidth - titre.clientWidth), adresse).toBeLessThanOrEqual(0);
			await expect(page.locator('main [aria-busy="true"]')).toHaveCount(0);
			await capture(page, `explique-${nom}-${adresse.replace('/', '-')}`);
			await sansFauteGrave(page);
		}
		expect(erreurs).toEqual([]);
	});
}
