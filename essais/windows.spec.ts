// Sous Windows, les écrans dessinent la barre du haut et ses trois boutons.
import { expect, test } from '@playwright/test';
import { bancJoue, demarrage } from './bancJoue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0' });

const ATELIER = { fiche: { version: 1, id: 'a', revision: 1, listes: [], sources: [], comptes: [], lecons: [], cree_le: '' }, exemple: false, lieu: 'l', sources: [] };

for (const [nom, atelier, largeur] of [['ouverte', ATELIER, 1280], ['etroite', ATELIER, 640], ['lancement', null, 1280]] as const) {
	test(`les trois boutons de la fenêtre, ${nom}`, async ({ page }) => {
		const erreurs = suivreErreurs(page);
		const gestes: unknown[] = [];
		await page.setViewportSize({ width: largeur, height: 800 });
		await bancJoue(page, { demarrage: demarrage(atelier), videos: [], travaux: [], annuler: null });
		await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
		await page.goto('/');
		const boutons = page.getByRole('group', { name: 'Boutons de la fenêtre' });
		await expect(boutons.getByRole('button')).toHaveCount(3);
		for (const bouton of ['Réduire', 'Agrandir ou rétablir', 'Fermer']) await boutons.getByRole('button', { name: bouton }).click();
		expect(gestes).toEqual([{ geste: 'reduire' }, { geste: 'agrandir' }, { geste: 'fermer' }]);
		const { x, width } = (await boutons.boundingBox())!;
		expect(x + width).toBeLessThanOrEqual(largeur);
		// Rien ne passe dessous.
		const recouverts = await page.locator('.outils > *').evaluateAll((elements, bord) => elements.filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.top < 40 && r.right > bord; }).length, x);
		expect(recouverts).toBe(0);
		await capture(page, `windows-${nom}`);
		await sansFauteGrave(page);
		expect(erreurs).toEqual([]);
	});
}
