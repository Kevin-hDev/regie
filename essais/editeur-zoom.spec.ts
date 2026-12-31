// Agrandir les pistes d'un montage, et retrouver sa place en revenant sur l'onglet.
import { auTrait, montagePlein, ouvrirPlein, piste, partie, plan, pose, pxParS } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';

const outil = (page: Page, nom: string | RegExp) => page.getByRole('toolbar').getByRole('button', { name: nom });
const gauche = (page: Page) => page.locator('.pistes-montage .pistes-defile').evaluate((vue) => vue.scrollLeft);
const trait = async (page: Page) => (await page.locator('.pistes-montage .tete').boundingBox())!;

test('« Voir tout » d’abord ; agrandir garde le trait à sa place, jusqu’à une image pour 60 pixels', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrirPlein(page);
	await expect(outil(page, /^Voir tout : /)).toHaveAttribute('aria-disabled', 'true');
	const depart = await pxParS(page);
	// À 0:00, le trait se voit en entier, au bord des noms des pistes.
	expect((await trait(page)).x).toBeGreaterThanOrEqual((await page.locator('.piste.film .rail').boundingBox())!.x);
	const image = await page.locator('.lecteur .cadre').boundingBox();
	await auTrait(page, 12);
	const avant = await trait(page);
	await outil(page, 'Agrandir les pistes').click();
	await expect.poll(() => pxParS(page)).toBeCloseTo(depart * 1.5, 0);
	expect(Math.abs((await trait(page)).x - avant.x)).toBeLessThan(2);
	await page.getByRole('slider', { name: 'Zoom des pistes' }).fill('100');
	await expect(outil(page, /^Agrandir les pistes : /)).toHaveAttribute('aria-disabled', 'true');
	expect(Math.abs((await trait(page)).x - avant.x)).toBeLessThan(2);
	const c = (await page.locator('.morceau', { has: pose(page, 'c') }).boundingBox())!;
	expect(c.width / 6).toBeCloseTo(1800, -1);
	expect(await page.locator('.lecteur .cadre').boundingBox()).toEqual(image);
	// Des repères par image, et rien que ce qu'on voit.
	await expect(page.locator('.pistes-montage .graduations span', { hasText: /im\.$/ }).first()).toBeVisible();
	expect(await page.locator('.pistes-montage .graduations span').count()).toBeLessThan(80);
	await sansFauteGrave(page);
	await outil(page, 'Voir tout').click();
	await expect.poll(() => pxParS(page)).toBeCloseTo(depart, 0);
	expect(await gauche(page)).toBe(0);
	expect(erreurs).toEqual([]);
});

test('la molette avec la touche de commande agrandit autour de la souris ; sans elle, la page n’agrandit rien', async ({ page }) => {
	await ouvrirPlein(page);
	const depart = await pxParS(page);
	const { x, y, width, height } = (await pose(page, 'e').boundingBox())!;
	const vise = x + width / 2;
	await page.mouse.move(vise, y + height / 2);
	await page.mouse.wheel(0, -100);
	await page.waitForTimeout(100);
	expect(await pxParS(page)).toBeCloseTo(depart, 1);
	const tourner = () => page.locator('.pistes-montage .pistes-defile').evaluate((vue, clientX) => { vue.dispatchEvent(new WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX, bubbles: true, cancelable: true })); }, vise);
	for (let fois = 0; fois < 6; fois += 1) await tourner();
	await expect.poll(async () => (await pose(page, 'e').boundingBox())!.width).toBeCloseTo(width * 1.15 ** 6, -1);
	const apres = (await pose(page, 'e').boundingBox())!;
	expect(Math.abs(apres.x + apres.width / 2 - vise)).toBeLessThan(3);
});

test('revenir sur l’onglet rend le trait, le choix, le zoom et l’endroit', async ({ page }) => {
	await ouvrirPlein(page);
	await expect(pose(page, 'a')).toBeVisible();
	await auTrait(page, 12);
	await pose(page, 'c').click();
	for (let fois = 0; fois < 3; fois += 1) await outil(page, 'Agrandir les pistes').click();
	const [echelle, defile] = [(await pose(page, 'c').boundingBox())!.width, await gauche(page)];
	expect(defile).toBeGreaterThan(100);
	await page.getByRole('button', { name: 'Nouvel onglet' }).click();
	await expect(page.locator('main.montage')).toHaveCount(0);
	await page.getByRole('navigation', { name: 'Onglets', exact: true }).getByRole('button', { name: /Recette du pain/ }).first().click();
	await expect(pose(page, 'c')).toHaveAttribute('aria-pressed', 'true');
	await expect.poll(async () => (await pose(page, 'c').boundingBox())!.width).toBeCloseTo(echelle, 0);
	expect(Math.abs((await gauche(page)) - defile)).toBeLessThan(2);
	await expect(page.getByRole('slider', { name: 'Instant de la vidéo' })).toHaveAttribute('aria-valuenow', '12');
});

test('changer d’onglet arrête la lecture', async ({ page }) => {
	await ouvrirPlein(page);
	await page.getByRole('button', { name: 'Lire', exact: true }).click();
	await expect(page.getByRole('button', { name: 'Pause', exact: true })).toBeVisible();
	await expect.poll(async () => Number(await page.getByRole('slider', { name: 'Instant de la vidéo' }).getAttribute('aria-valuenow'))).toBeGreaterThan(0);
	await page.getByRole('button', { name: 'Nouvel onglet' }).click();
	await page.waitForTimeout(500);
	await page.getByRole('navigation', { name: 'Onglets', exact: true }).getByRole('button', { name: /Recette du pain/ }).first().click();
	await expect(page.getByRole('button', { name: 'Lire', exact: true })).toBeVisible();
	const ici = await page.getByRole('slider', { name: 'Instant de la vidéo' }).getAttribute('aria-valuenow');
	await page.waitForTimeout(1200);
	expect(await page.getByRole('slider', { name: 'Instant de la vidéo' }).getAttribute('aria-valuenow')).toBe(ici);
});

const PLANS = 500;
const LARGE = Array.from({ length: PLANS }, (_, rang) => plan(`g${rang}`, ['semis', 'arrosage', 'compost'][rang % 3], 2 + (rang % 4) * 0.5));
const DUREE_S = LARGE.reduce((total, { duree_s }) => total + duree_s, 0);
/** 300 sons sur 4 pistes, réguliers d'un bout à l'autre. */
const SONS = ['voix', 'voix', 'musique', 'bruitage'].map((sorte, rang) => piste(`t${rang}`, sorte as 'voix', ...Array.from({ length: 75 }, (_, place) => partie(`h${rang}-${place}`, ['v1', 'v2', 'matin', 'porte'][rang], (place * DUREE_S) / 75, sorte === 'bruitage' ? 1.5 : 5))));

test('500 plans et 300 sons : un geste sous 50 ms, moins de 200 éléments dans la page @charge', async ({ page }) => {
	test.setTimeout(120_000);
	const vivant = await ouvrirPlein(page, montagePlein({ plans: LARGE, pistes: SONS }));
	await expect(page.locator('.piste.film .rail canvas').first()).toBeVisible();
	const elements = () => page.locator('.pistes-montage .morceau').count();
	const compte: Record<string, number> = { 'éléments, tout en vue': await elements() };
	for (let fois = 0; fois < 9; fois += 1) await outil(page, /^Agrandir les pistes/).click({ force: true });
	compte['éléments, agrandi'] = await elements();
	await page.evaluate(() => {
		const longues: number[] = [];
		(window as unknown as { longues: number[] }).longues = longues;
		// Du pointeur à l'image d'après : ce que la personne attend à chaque mouvement.
		addEventListener('pointermove', ({ timeStamp }) => requestAnimationFrame(() => { const voie = new MessageChannel(); voie.port1.onmessage = () => longues.push(performance.now() - timeStamp); voie.port2.postMessage(0); }), { capture: true });
	});
	const prendre = async (cible: string, dx: number, dy = 0) => {
		const { x, y, width, height } = (await page.locator(cible).first().boundingBox())!;
		await page.mouse.move(x + width / 2, y + height / 2);
		await page.mouse.down();
		await page.evaluate(() => { (window as unknown as { longues: number[] }).longues.length = 0; });
		for (let pas = 1; pas <= 40; pas += 1) { await page.mouse.move(x + width / 2 + (dx * pas) / 40, y + height / 2 + (dy * pas) / 40); await page.evaluate(() => new Promise(requestAnimationFrame)); }
		const longues = (await page.evaluate(() => (window as unknown as { longues: number[] }).longues)).toSorted((une, autre) => une - autre);
		await page.mouse.up();
		return { milieu: longues[Math.floor(longues.length / 2)], pire: longues.at(-1)! };
	};
	const visible = async (sorte: string) => `[data-partie="${await page.locator(`${sorte} [data-partie]`).evaluateAll((boutons) => boutons.find((bouton) => { const { left, right } = bouton.getBoundingClientRect(); return left > 420 && right < innerWidth - 200; })?.getAttribute('data-partie'))}"]`;
	for (const [nom, cible] of [['plan', await visible('.piste.film')], ['son', await visible('.piste.voix')]] as const) {
		const { milieu, pire } = await prendre(cible, 150);
		compte[`tirer un ${nom}, au milieu (ms)`] = milieu;
		compte[`tirer un ${nom}, au pire (ms)`] = pire;
	}
	await expect.poll(() => vivant.gestes.length).toBe(2);
	// À plusieurs : entourer depuis le vide au bout des pistes, puis tirer ce qu'on a entouré, puis les 800.
	await page.keyboard.press('Shift+Z');
	const mesurer = async (nom: string, cible: string, dx: number, dy: number) => { const { milieu, pire } = await prendre(cible, dx, dy); compte[`${nom}, au milieu (ms)`] = milieu; compte[`${nom}, au pire (ms)`] = pire; };
	await page.evaluate(() => { const vide = document.createElement('i'); vide.id = 'vide'; vide.style.cssText = 'position:absolute;right:1px;top:50%;width:2px;height:2px;pointer-events:none'; document.querySelector('.piste.bruitage .rail')!.append(vide); });
	await mesurer('entourer', '#vide', -700, -120);
	compte['choisis en entourant'] = Number.parseInt(await page.locator('.volet-reglages h2').innerText(), 10);
	await mesurer('tirer les entourés', '.piste.film .rail', -60, 0);
	await page.keyboard.press('ControlOrMeta+a');
	await expect(page.getByText('800 éléments choisis')).toBeVisible();
	await mesurer('tirer les 800', '.piste.film .rail', 60, 0);
	console.table(Object.fromEntries(Object.entries(compte).map(([nom, valeur]) => [nom, Math.round(valeur * 10) / 10])));
	expect(Math.max(compte['éléments, tout en vue'], compte['éléments, agrandi'])).toBeLessThan(200);
	expect(compte['tirer un plan, au milieu (ms)']).toBeLessThan(50);
	expect(compte['tirer un son, au milieu (ms)']).toBeLessThan(50);
	expect(compte['choisis en entourant']).toBeGreaterThan(200);
	expect(compte['entourer, au milieu (ms)']).toBeLessThan(50);
	expect(compte['tirer les entourés, au milieu (ms)']).toBeLessThan(50);
	expect(compte['tirer les 800, au milieu (ms)']).toBeLessThan(50);
});
