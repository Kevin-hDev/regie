// L'export quand la place manque ou que les mots s'allongent, et quand un réglage n'est pas encore enregistré.
import { retenir } from './bancJoue.ts';
import { FINI, avis, bouton, enCours, feuille, ouvrirAExporter, travailExport } from './exportDonnees.ts';
import { montagePlein, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { video } from './donneesEcrans.ts';
import { detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const COMMANDE = process.platform === 'darwin' ? 'Meta' : 'Control';
const lu = detail('vertical');
const LONG = `${'Recette du pain au levain de la voisine '.repeat(4).trim()}-finale.mp4`;
const FINIE = { ...lu, fiche: { ...lu.fiche, fabriques: { finale: { chemin: LONG, repere: { octets: 1, bouts: 'x' } } } } };

/** Plus large que sa place, ou sorti de ce qui le contient. */
const coupes = (page: Page, dans: string) => page.locator(dans).evaluate((racine) => {
	const cadre = racine.getBoundingClientRect();
	const larges = [...racine.querySelectorAll<HTMLElement>('*')].filter((un) => un.children.length === 0 && un.clientWidth > 0 && !un.matches('input') && un.closest('.lu-seulement') === null);
	return larges.filter((un) => { const { left, right } = un.getBoundingClientRect(); return un.scrollWidth > un.clientWidth + 1 || left < cadre.left - 1 || right > cadre.right + 1 || right > innerWidth + 1; }).map((un) => un.textContent);
});
const francais = /Exporter|Arrêter|Taille|Qualité|Images par|Conseillée|Fichier|Ranger|Environ|Renoncer|dépasse|coupé|pendant l|Il manque|enregistre|est prêt|Montrer|Voir/;

for (const langue of ['fr', 'en', 'es', 'it', 'ru', 'zh-Hant']) test(`en ${langue}, à 1280, 900 et 640 px, rien n’est coupé, du bouton à l’avis`, async ({ page }) => {
	const vu = montagePlein({ perdu: 'compost' });
	const pistes = vu.montage.pistes.map((une) => ({ ...une, coupee: une.sorte === 'bruitage' }));
	const { dire } = await ouvrirAExporter(page, { ...vu, montage: { ...vu.montage, pistes } }, { langue, video: FINIE, videos: [video(1, { id: 'v1', titre: 'Recette du pain', montage: true, affiche: null, etape: { type: 'a_trier' } })] });
	const regarder = async (ou: string, dans: string) => {
		expect(await coupes(page, dans), ou).toEqual([]);
		if (langue !== 'fr') expect(await page.locator(dans).innerText(), ou).not.toMatch(francais);
	};
	for (const [width, height] of [[1280, 800], [900, 640], [640, 480]]) {
		await page.setViewportSize({ width: width!, height: height! });
		// Un seul bouton à la fois, toujours à l'écran.
		await expect(bouton(page)).toHaveCount(1);
		await expect(bouton(page)).toBeInViewport({ ratio: 1 });
		await regarder(`bouton, à ${width}`, 'button.exporter');
		await bouton(page).click();
		const ici = page.locator('dialog[open]');
		await expect(ici.locator('.avertit')).toHaveCount(2);
		await expect(ici.locator('.souci')).toBeVisible();
		await regarder(`feuille, à ${width}`, 'dialog[open]');
		expect(await page.evaluate(() => { const feuille = document.querySelector('dialog[open]')!.getBoundingClientRect(); return feuille.top >= 0 && feuille.bottom <= innerHeight; }), `la feuille tient, à ${width}`).toBe(true);
		if (langue === 'fr' || langue === 'ru') await capture(page, `editeur-exporter-${langue}-${width}-${THEME}`);
		// Le bas de la feuille ne défile pas : ses deux boutons se voient toujours.
		await expect(ici.locator('.pied-export button').last()).toBeInViewport({ ratio: 1 });
		await ici.locator('.pied-export button').first().click();
		await dire(enCours(1, `x${width}`));
		await expect(page.locator('.rondeau').first()).toBeVisible();
		await expect(bouton(page)).toBeInViewport({ ratio: 1 });
		await regarder(`arrêt, à ${width}`, 'button.exporter');
		await regarder(`onglet, à ${width}`, '.onglets-fenetre li');
		if (langue === 'ru') await capture(page, `editeur-exporter-cours-ru-${width}`);
		await dire(travailExport(FINI, `x${width}`));
		await expect(avis(page)).toContainText(LONG);
		await regarder(`avis, à ${width}`, '.avis');
		if (langue === 'ru') await capture(page, `editeur-exporter-avis-ru-${width}`);
		await avis(page).getByRole('button').last().click();
	}
});

test('place étroite : le bouton reste dans la colonne, les volets ouverts ou non, et la feuille passe le contrôle', async ({ page }) => {
	await ouvrirAExporter(page);
	await page.setViewportSize({ width: 640, height: 480 });
	for (const volet of ['Médias', 'Sons']) {
		await page.getByRole('navigation', { name: 'Ajouter' }).getByRole('button', { name: volet }).click();
		await expect(bouton(page)).toHaveCount(1);
		await expect(bouton(page)).toBeInViewport({ ratio: 1 });
	}
	await pose(page, 'b').click();
	await expect(bouton(page)).toHaveCount(1);
	await expect(bouton(page)).toBeInViewport({ ratio: 1 });
	await bouton(page).click();
	await sansFauteGrave(page);
});

test('un réglage tenu : la commande attend qu’il soit lâché, et l’export qu’il soit enregistré', async ({ page }) => {
	const { demandes, etat } = await ouvrirAExporter(page);
	await pose(page, 'b').click();
	const opacite = page.getByRole('slider', { name: 'Opacité' });
	const { x, y, width, height } = (await opacite.boundingBox())!;
	const lacher = await retenir(page, 'changer_montage');
	await page.mouse.move(x + width / 2, y + height / 2);
	await page.mouse.down();
	await page.mouse.move(x + width * 0.2, y + height / 2, { steps: 4 });
	await page.keyboard.press(`${COMMANDE}+e`);
	await expect(feuille(page)).toHaveCount(0);
	await page.mouse.up();
	await page.keyboard.press(`${COMMANDE}+e`);
	await expect(feuille(page)).toBeVisible();
	await page.keyboard.press('Enter');
	await expect(feuille(page).getByRole('button', { name: 'Exporter' })).toHaveAttribute('aria-busy', 'true');
	// Le moteur n'a pas encore répondu au réglage : rien ne part.
	await page.waitForTimeout(400);
	expect(demandes.filter(({ type }) => type === 'exporter_montage')).toEqual([]);
	lacher();
	await expect(feuille(page)).toHaveCount(0);
	expect(demandes.map(({ type }) => type).filter((type) => type === 'changer_montage' || type === 'exporter_montage')).toEqual(['changer_montage', 'exporter_montage']);
	expect(etat.vu.montage.plans.find(({ id }) => id === 'b')!.cadrage.opacite).toBeLessThan(0.5);
});
