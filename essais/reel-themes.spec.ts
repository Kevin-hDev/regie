// Chaque page de l'exemple dans les deux thèmes : tout se lit, en haut comme en bas.
import AxeBuilder from '@axe-core/playwright';
import { expect } from '@playwright/test';
import { parcourir, VIDEOS } from './parcours.ts';
import { capture, suivreErreurs } from './regard.ts';
import { test } from './vraiBanc.ts';

for (const [nomTheme, colorScheme] of [['sombre', 'dark'], ['clair', 'light']] as const) {
	test(`thème ${nomTheme} : chaque page se lit`, async ({ page, reel }) => {
		test.setTimeout(180_000);
		const erreurs = suivreErreurs(page);
		await page.emulateMedia({ colorScheme });
		await reel.lancer('Films');
		await reel.agir<'essayer_exemple'>({ type: 'essayer_exemple' });
		const videos = await Promise.all(VIDEOS.map(reel.id));
		const auRepos = () => expect.poll(async () => (await reel.agir<'travaux'>({ type: 'travaux' })).filter(({ etat }) => etat.type === 'en_attente' || etat.type === 'en_cours').length, { timeout: 30_000 }).toBe(0);
		const illisibles: string[] = [];
		await parcourir(page, reel.adresse, videos, auRepos, async (nom) => {
			// La fenêtre laisse voir le flou du système : sans fond, l'outil mesurerait les textes sur du blanc.
			await page.evaluate(() => { document.documentElement.style.background = 'var(--cadre-opaque)'; });
			for (const bout of ['haut', 'bas']) {
				if (bout === 'bas') {
					await page.locator('.defile, .virtuelle').evaluateAll((zones) => zones.forEach((zone) => { zone.scrollTop = 1e6; }));
					await page.waitForTimeout(150);
				}
				await capture(page, `theme-${nomTheme}-${nom.replaceAll('/', '-')}-${bout}`);
				const { violations } = await new AxeBuilder({ page }).withRules(['color-contrast']).analyze();
				for (const { target, any } of violations.flatMap(({ nodes }) => nodes)) illisibles.push(`${nom} ${bout} : ${target.join(' ')} ${any[0]?.data?.contrastRatio} (${any[0]?.data?.fgColor} sur ${any[0]?.data?.bgColor})`);
			}
		});
		expect(erreurs).toEqual([]);
		expect([...new Set(illisibles)]).toEqual([]);
	});
}
