// Les 16 pages de l'exemple avec leur explication ouverte : en grand, à l'étroit, et dans la plus petite fenêtre permise.
import { expect } from '@playwright/test';
import { EXPLICATIONS, EXPLIQUER } from '../ecrans/textes/explications.ts';
import { fr } from '../ecrans/textes/francais.ts';
import { DEJA_LUES } from './dejaLues.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

for (const [largeur, hauteur, nom] of [[1280, 800, 'large'], [640, 800, 'etroit'], [640, 480, 'bas']] as const) {
	test(`chaque page s'explique, ${nom}`, async ({ page, reel }) => {
		test.setTimeout(90_000);
		const erreurs = suivreErreurs(page);
		await page.setViewportSize({ width: largeur, height: hauteur });
		await page.addInitScript((cle) => { if (location.protocol === 'http:') localStorage.setItem(cle, '{"version":1,"valeurs":{}}'); }, DEJA_LUES.name);
		await reel.lancer('Films');
		await page.goto(reel.adresse);
		await page.getByRole('button', { name: 'Essayer avec un exemple', exact: true }).click();
		await expect(page.getByText("Tu es dans l'exemple.")).toBeVisible();
		for (const [adresse, textes] of Object.entries(EXPLICATIONS)) {
			await page.goto(`${reel.adresse}/#/${adresse}`);
			const bande = page.getByRole('region', { name: EXPLIQUER, exact: true });
			for (const texte of Object.values(textes)) await expect(bande).toContainText(fr(texte));
			const cache = await bande.evaluate((zone) => ({ dessous: zone.scrollHeight - zone.clientHeight, cote: zone.scrollWidth - zone.clientWidth }));
			expect(cache.cote, adresse).toBe(0);
			// Dans la plus petite fenêtre, la bande défile plutôt que de prendre la place de la page.
			if (nom !== 'bas') expect(cache.dessous, adresse).toBe(0);
			expect((await page.getByRole('main').boundingBox())!.height, adresse).toBeGreaterThan(hauteur * .4);
			// Le bouton « ? » ne prend pas la place du titre : seul le mois du calendrier, le plus long, se coupe à l'étroit.
			if (adresse !== 'calendrier') expect(await page.locator('header h1').evaluate((titre) => titre.scrollWidth - titre.clientWidth), adresse).toBeLessThanOrEqual(0);
			await expect(page.locator('main [aria-busy="true"]')).toHaveCount(0);
			await capture(page, `explique-${nom}-${adresse.replace('/', '-')}`);
			await sansFauteGrave(page);
		}
		expect(erreurs).toEqual([]);
	});
}
