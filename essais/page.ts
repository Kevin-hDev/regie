// La page de tous les essais d'écran. Playwright dit la fenêtre redimensionnée avant que la page ait suivi : sa taille arrive
// d'abord, puis les écrans qui en dépendent, comme le menu de gauche. Un essai qui mesurait aussitôt jugeait la page d'avant,
// et laissait passer un nom coupé une fois sur deux.
import { test as base } from '@playwright/test';

export { expect, type Locator, type Page, type Request } from '@playwright/test';

const TRAMES = 4;

export const test = base.extend({
	page: async ({ page }, donner) => {
		const changer = page.setViewportSize.bind(page);
		page.setViewportSize = async (taille) => {
			await changer(taille);
			// Rappelée à chaque trame par Playwright, et non par la page : certains essais y arrêtent l'horloge.
			await page.waitForFunction(({ width, height, trames }) => {
				const vues = globalThis as { tramesVues?: number };
				if (innerWidth !== width || innerHeight !== height) return false;
				vues.tramesVues = (vues.tramesVues ?? 0) + 1;
				if (vues.tramesVues < trames) return false;
				delete vues.tramesVues;
				return true;
			}, { ...taille, trames: TRAMES });
		};
		await donner(page);
	},
});
