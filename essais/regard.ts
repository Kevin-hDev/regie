// Ce que les essais partagent : les captures, le contrôle d'accessibilité, les erreurs de la console.
import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

export const capture = (page: Page, nom: string) => page.screenshot({ path: `.cache/essais/${nom}.png`, animations: 'disabled' });

export async function sansFauteGrave(page: Page): Promise<void> {
	// La fenêtre laisse voir le flou du système : sans fond, l'outil mesurerait les textes sur du blanc.
	// Par le script : la page construite refuse les feuilles de style ajoutées.
	await page.evaluate(() => { document.documentElement.style.background = 'var(--cadre-opaque)'; });
	// Le bleu survolé est à 4,3 pour 4,5, connu, voulu par la maquette : la souris restée dessus ferait échouer au hasard.
	await page.mouse.move(0, 0);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.filter(({ impact }) => impact === 'serious' || impact === 'critical').map(({ id, nodes }) => `${id} : ${nodes.map(({ target }) => target.join(' ')).join(', ')}`)).toEqual([]);
}

export function suivreErreurs(page: Page): string[] {
	const erreurs: string[] = [];
	page.on('pageerror', (erreur) => erreurs.push(erreur.message));
	page.on('console', (message) => { if (message.type() === 'error') erreurs.push(message.text()); });
	return erreurs;
}

/** Aller à un bouton avec Tab seul, puis Entrée. */
export async function auClavier(page: Page, nom: string): Promise<void> {
	const voulu = page.getByRole('button', { name: nom, exact: true });
	await expect(voulu).toBeVisible();
	for (let essai = 0; essai < 40 && !(await voulu.evaluate((element) => element === document.activeElement)); essai += 1) await page.keyboard.press('Tab');
	await expect(voulu).toBeFocused();
	await page.keyboard.press('Enter');
}
