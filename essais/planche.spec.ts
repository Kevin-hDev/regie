import { expect, test } from '@playwright/test';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

test.beforeEach(async ({ page }) => {
	await page.goto('/planche.html');
	await expect(page.getByRole('heading', { name: 'Planche des composants' })).toBeVisible();
});

test('la planche se lit de haut en bas, sans erreur ni faute grave', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const planche = page.locator('.planche');
	const { total, vue } = await planche.evaluate((zone) => ({ total: zone.scrollHeight, vue: zone.clientHeight }));
	for (let rang = 0, haut = 0; haut < total; rang += 1, haut += vue) {
		await planche.evaluate((zone, ici) => zone.scrollTo(0, ici), haut);
		await capture(page, `planche-${rang}`);
	}
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('les couches flottantes restent entières', async ({ page }) => {
	await page.getByRole('button', { name: 'Trier : Par date' }).click();
	await expect(page.getByRole('menu', { name: 'Trier' })).toBeInViewport({ ratio: 1 });
	await capture(page, 'planche-menu');
	await page.keyboard.press('Escape');
	await page.getByRole('button', { name: 'Avis avec annulation' }).click();
	await expect(page.getByRole('button', { name: 'Annuler' })).toBeInViewport({ ratio: 1 });
	await capture(page, 'planche-avis');
	await page.getByRole('button', { name: 'Ouvrir une fenêtre' }).click();
	await expect(page.getByRole('dialog')).toBeInViewport({ ratio: 1 });
	await sansFauteGrave(page);
	await capture(page, 'planche-fenetre');
});

test('une touche plus rapide que l’ouverture du menu garde la ligne qu’elle a choisie', async ({ page }) => {
	const choisie = await page.getByRole('button', { name: 'Vitesse', exact: true }).evaluate(async (bouton: HTMLButtonElement) => {
		const menu = bouton.popoverTargetElement as HTMLElement;
		const ouvert = new Promise((suite) => menu.addEventListener('toggle', suite, { once: true }));
		bouton.click();
		const autre = menu.querySelector<HTMLButtonElement>('[aria-checked="false"]')!;
		autre.focus();
		await ouvert;
		await new Promise(requestAnimationFrame);
		return document.activeElement === autre;
	});
	expect(choisie).toBe(true);
});

test('tout se parcourt au clavier, le focus toujours visible', async ({ page }) => {
	const invisibles: string[] = [];
	const vus = new Set<string>();
	for (let pas = 0; pas < 90; pas += 1) {
		await page.keyboard.press('Tab');
		const { nom, visible } = await page.evaluate(() => {
			const ici = document.activeElement as HTMLElement;
			const trait = (element: Element) => getComputedStyle(element).outlineStyle !== 'none';
			// La recherche porte son anneau sur son cadre, le curseur sur sa prise, la poignée sur son trait.
			const cadre = ici.closest('.recherche');
			const visible = trait(ici) || (cadre !== null && getComputedStyle(cadre).boxShadow !== 'none') || (ici.matches('input[type="range"]') && ici.matches(':focus-visible'))
				|| (ici.matches('.poignee') && getComputedStyle(ici, '::after').backgroundColor !== 'rgba(0, 0, 0, 0)');
			return { nom: `${ici.tagName} ${ici.getAttribute('aria-label') ?? ici.textContent?.slice(0, 30)}`, visible };
		});
		// Au bout de la page, la touche sort vers le navigateur.
		if (nom.startsWith('BODY')) continue;
		vus.add(nom);
		if (!visible) invisibles.push(nom);
	}
	expect(vus.size).toBeGreaterThan(30);
	expect(invisibles).toEqual([]);
});

test('un menu ne s’affiche jamais ailleurs que contre son bouton', async ({ page }) => {
	await page.goto('/planche.html');
	// Ce que chaque image montre vraiment : relevé après les derniers calculs, juste avant qu'elle s'affiche.
	await page.evaluate(() => {
		const vus: number[] = [];
		const relever = () => {
			const menu = document.querySelector('.menu:popover-open');
			if (menu) new ResizeObserver((_, observe) => { vus.push(menu.getBoundingClientRect().left); observe.disconnect(); }).observe(menu);
			requestAnimationFrame(relever);
		};
		requestAnimationFrame(relever);
		Object.assign(window, { vus });
	});
	const bouton = page.locator('.bouton-menu').first();
	await bouton.click();
	await expect.poll(() => page.evaluate(() => (window as unknown as { vus: number[] }).vus.length)).toBeGreaterThan(3);
	const cote = (await bouton.boundingBox())!.x;
	expect(await page.evaluate(() => [...new Set((window as unknown as { vus: number[] }).vus.map(Math.round))])).toEqual([Math.round(cote)]);
});
