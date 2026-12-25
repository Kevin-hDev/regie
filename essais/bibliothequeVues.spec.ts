// L'allure de la bibliothèque : ce qu'on regarde à côté de l'image de référence.
import { expect, test } from '@playwright/test';
import { chargee, element, ouvrirRayon } from './bibliothequeDonnees.ts';
import { capture, sansFauteGrave } from './regard.ts';

const musiques = () => [chargee().vu, ...Array.from({ length: 39 }, (_, rang) => element(rang + 1))];

for (const largeur of [640, 900, 1100, 1600]) {
	for (const theme of ['dark', 'light'] as const) {
		test(`musiques à ${largeur} px, thème ${theme === 'dark' ? 'sombre' : 'clair'}`, async ({ page }) => {
			await page.emulateMedia({ colorScheme: theme });
			await page.setViewportSize({ width: largeur, height: 890 });
			// Étroite, la fenêtre montrerait la fiche par-dessus la liste.
			await ouvrirRayon(page, { elements: musiques(), fiches: [chargee()], adresse: largeur > 860 ? 'musiques?element=m0' : 'musiques' });
			const nom = `bibliotheque-musiques-${largeur}-${theme === 'dark' ? 'sombre' : 'clair'}`;
			await expect(page.getByRole('option')).not.toHaveCount(0);
			if (largeur > 860) await expect(page.getByRole('heading', { name: 'Réclamations' })).toBeAttached();
			await capture(page, `${nom}-haut`);
			// Rien de coupé ni de superposé dans une ligne, quelle que soit la largeur.
			expect(await page.locator('.ligne-element').evaluateAll((lignes) => lignes.filter((ligne) => {
				const places = [...ligne.querySelectorAll('.nom, .risque, .servi, .duree')].map((morceau) => morceau.getBoundingClientRect()).filter(({ width, height }) => width > 0 && height > 0);
				const superposes = places.some((a, rang) => places.slice(rang + 1).some((b) => a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1));
				const coupes = [...ligne.querySelectorAll('.risque .coupe, .servi, .duree')].some((texte) => texte.scrollWidth > texte.clientWidth);
				return superposes || coupes || ligne.scrollHeight > ligne.parentElement!.clientHeight;
			}).map(({ textContent }) => textContent))).toEqual([]);
			await sansFauteGrave(page);
			await page.locator('.liste').evaluate((liste) => { (liste.closest('.defile, .virtuelle') ?? liste).scrollTop = 1e6; });
			await page.locator('.fiche').evaluateAll((fiches) => fiches.forEach((une) => { une.scrollTop = 1e6; }));
			await page.waitForTimeout(150);
			await capture(page, `${nom}-bas`);
		});
	}
}
