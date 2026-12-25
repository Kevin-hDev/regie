// Ce que les essais partagent : les captures, le contrôle d'accessibilité, les erreurs de la console.
import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

export const capture = (page: Page, nom: string) => page.screenshot({ path: `.cache/essais/${nom}.png`, animations: 'disabled' });

export async function sansFauteGrave(page: Page): Promise<void> {
	// La fenêtre laisse voir le flou du système : sans fond, l'outil mesurerait les textes sur du blanc.
	await page.addStyleTag({ content: 'html { background: var(--cadre-opaque) }' });
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.filter(({ impact }) => impact === 'serious' || impact === 'critical').map(({ id, nodes }) => `${id} : ${nodes.map(({ target }) => target.join(' ')).join(', ')}`)).toEqual([]);
}

export function suivreErreurs(page: Page): string[] {
	const erreurs: string[] = [];
	page.on('pageerror', (erreur) => erreurs.push(erreur.message));
	page.on('console', (message) => { if (message.type() === 'error') erreurs.push(message.text()); });
	return erreurs;
}
