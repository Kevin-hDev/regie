// Chaque touche d'un montage, avec le clavier d'un Mac puis avec celui de Windows ; et là où elle doit se taire.
import { auTrait, montagePlein, ouvrirPlein, pose, pxParS, suite } from './montagePlein.ts';
import { tirer } from './montageDonnees.ts';
import { expect, test, type Page } from './page.ts';

const DEPART = ['a 4', 'b 5', 'c 6', 'd 3', 'e 4', 'f 2'];
const NAVIGATEUR = 'AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36';
const outil = (page: Page, nom: string | RegExp) => page.getByRole('toolbar').getByRole('button', { name: nom });
const choisis = (page: Page) => page.locator('[data-partie][aria-pressed=true]');
const instant = (page: Page) => page.locator('.lecteur .instant');
const sons = (page: Page) => page.locator('.piste.voix .morceau');

for (const { clavier, commande, systeme } of [
	{ clavier: 'sur un Mac', commande: 'Meta', systeme: 'Macintosh; Intel Mac OS X 10_15_7' },
	{ clavier: 'sous Windows', commande: 'Control', systeme: 'Windows NT 10.0; Win64; x64' },
]) {
	test.describe(clavier, () => {
		test.use({ userAgent: `Mozilla/5.0 (${systeme}) ${NAVIGATEUR}` });

		test('couper, enlever avant, enlever après', async ({ page }) => {
			const vivant = await ouvrirPlein(page);
			await auTrait(page, 6);
			await page.keyboard.press(`${commande}+b`);
			await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'neuf 3', 'c 6', 'd 3', 'e 4', 'f 2']);
			await auTrait(page, 11);
			await page.keyboard.press('q');
			await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'neuf 3', 'c 4', 'd 3', 'e 4', 'f 2']);
			await auTrait(page, 12);
			await page.keyboard.press('w');
			await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'neuf 3', 'c 3', 'd 3', 'e 4', 'f 2']);
			expect(vivant.gestes.map(({ geste }) => geste)).toEqual(['couper', 'raccourcir', 'raccourcir']);
		});

		test('couper tout ce qui est sous le trait, plan et sons, en un seul envoi', async ({ page }) => {
			const vivant = await ouvrirPlein(page);
			await auTrait(page, 10);
			await page.keyboard.press(`${commande}+Shift+b`);
			await expect.poll(() => vivant.gestes.length).toBe(1);
			const { plans, pistes } = vivant.etat.vu.montage;
			expect([plans.length, ...pistes.map(({ parties }) => parties.length)]).toEqual([7, 4, 2, 2]);
		});

		test('supprimer, dupliquer, annuler, rétablir', async ({ page }) => {
			const vivant = await ouvrirPlein(page);
			await pose(page, 'b').click();
			await page.keyboard.press(`${commande}+d`);
			await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'neuf 5', 'c 6', 'd 3', 'e 4', 'f 2']);
			await page.keyboard.press(`${commande}+z`);
			await expect.poll(() => suite(vivant)).toEqual(DEPART);
			await page.keyboard.press(`${commande}+Shift+z`);
			await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'neuf 5', 'c 6', 'd 3', 'e 4', 'f 2']);
			await expect(page.locator('.morceau.plan')).toHaveCount(7);
			await page.keyboard.press('Delete');
			await expect.poll(() => suite(vivant)).toEqual(DEPART);
			await pose(page, 'sv1').click();
			await page.keyboard.press('Backspace');
			await expect.poll(() => vivant.etat.vu.montage.pistes[0].parties.map(({ id }) => id)).toEqual(['sv2', 'sv3']);
			await expect(sons(page)).toHaveCount(2);
		});

		test('reculer, avancer, lire', async ({ page }) => {
			await ouvrirPlein(page);
			await expect(pose(page, 'a')).toBeVisible();
			for (let fois = 0; fois < 6; fois += 1) await page.keyboard.press('Shift+ArrowRight');
			await expect(instant(page)).toHaveText(/^0:01[.,]0$/);
			for (let fois = 0; fois < 6; fois += 1) await page.keyboard.press('ArrowRight');
			await expect(instant(page)).toHaveText(/^0:01[.,]2$/);
			for (let fois = 0; fois < 3; fois += 1) await page.keyboard.press('ArrowLeft');
			await expect(instant(page)).toHaveText(/^0:01[.,]1$/);
			await page.keyboard.press('Shift+ArrowLeft');
			await expect(instant(page)).toHaveText(/^0:00[.,]9$/);
			await page.keyboard.press(' ');
			await expect(page.getByRole('button', { name: 'Pause', exact: true })).toBeVisible();
			await page.keyboard.press('ArrowRight');
			await expect(page.getByRole('button', { name: 'Lire', exact: true }), 'avancer d’une image met en pause').toBeVisible();
		});

		test('l’aimant, le zoom des pistes et la vue entière', async ({ page }) => {
			await ouvrirPlein(page);
			const depart = await pxParS(page);
			await page.keyboard.press('p');
			await expect(outil(page, 'Aimant')).toHaveAttribute('aria-pressed', 'false');
			for (const retour of ['Shift+Z', `${commande}+0`]) {
				await page.keyboard.press(`${commande}+=`);
				await page.keyboard.press(`${commande}+=`);
				await expect.poll(() => pxParS(page)).toBeGreaterThan(depart * 1.5);
				const agrandi = await pxParS(page);
				await page.keyboard.press(`${commande}+-`);
				await expect.poll(() => pxParS(page)).toBeLessThan(agrandi);
				await page.keyboard.press(retour);
				await expect.poll(() => pxParS(page)).toBeCloseTo(depart, 1);
			}
		});

		test('chaque bouton dit sa touche, et la liste des raccourcis les a toutes', async ({ page }) => {
			await ouvrirPlein(page);
			await pose(page, 'b').click();
			await outil(page, 'Dupliquer').hover();
			await expect(page.getByRole('tooltip')).toContainText(commande === 'Meta' ? '⌘D' : 'Ctrl + D');
			await page.keyboard.press('?');
			const liste = page.getByRole('dialog').locator('section', { has: page.getByRole('heading', { name: 'Dans un montage' }) });
			await expect(liste.locator('dt')).toHaveCount(25);
			await expect(liste).toContainText('Exporter');
			await expect(liste).toContainText(commande === 'Meta' ? '⌘' : 'Ctrl');
		});
	});
}

test('en azerty, W et Q sont les lettres écrites, pas leur place', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 11);
	const ecrire = (key: string, code: string) => page.evaluate((touche) => { document.body.dispatchEvent(new KeyboardEvent('keydown', { ...touche, bubbles: true, cancelable: true })); }, { key, code });
	await ecrire('z', 'KeyW');
	await ecrire('a', 'KeyQ');
	await page.waitForTimeout(200);
	expect(vivant.gestes).toHaveLength(0);
	await ecrire('w', 'KeyZ');
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'c 2', 'd 3', 'e 4', 'f 2']);
});

test('dans un champ, sous une feuille ou sous un menu, aucune touche ne part', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 11);
	await pose(page, 'b').click();
	const avant = await instant(page).textContent();
	const taper = async () => {
		for (const touche of ['q', 'w', 'p', 'Delete', 'Backspace', 'ArrowLeft', 'Shift+ArrowLeft', 'Alt+ArrowRight', 'Meta+b', 'Meta+Shift+b', 'Meta+d', 'Shift+Z', 'Meta+=', 'Meta+-', ' ']) await page.keyboard.press(touche);
		await page.waitForTimeout(200);
		expect(vivant.gestes).toHaveLength(0);
		await expect(choisis(page)).toHaveAttribute('data-partie', 'b');
		await expect(instant(page)).toHaveText(avant!);
		await expect(outil(page, 'Aimant')).toHaveAttribute('aria-pressed', 'true');
		await expect(page.locator('.lecteur').getByRole('button', { name: 'Lire', exact: true, includeHidden: true })).toBeAttached();
	};
	const champ = page.getByPlaceholder('Rechercher').first();
	await champ.click();
	await taper();
	await expect(champ).toHaveValue(/Z/);
	await champ.fill('');
	await champ.blur();
	await page.keyboard.press('?');
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.getByRole('dialog').locator('h3').first().click();
	await taper();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await pose(page, 'b').click({ button: 'right' });
	await expect(page.getByRole('menu')).toBeVisible();
	for (const touche of ['q', 'w', 'Delete', 'Meta+b']) await page.keyboard.press(touche);
	await page.waitForTimeout(200);
	expect(vivant.gestes).toHaveLength(0);
});

test('tenue, une touche déplace à chaque pas et n’envoie qu’une fois ; couper ne se répète pas', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await page.keyboard.down('Alt');
	for (let fois = 0; fois < 3; fois += 1) await page.keyboard.down('ArrowRight');
	const gauche = async (id: string) => (await pose(page, id).boundingBox())!.x;
	await expect.poll(async () => (await gauche('b')) > (await gauche('e')), { message: 'on le voit bouger avant de lâcher' }).toBe(true);
	expect(vivant.gestes).toHaveLength(0);
	await page.keyboard.up('ArrowRight');
	await page.keyboard.up('Alt');
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'c 6', 'd 3', 'e 4', 'b 5', 'f 2']);
	expect(vivant.gestes).toHaveLength(1);
	expect(vivant.gestes[0]).toMatchObject({ geste: 'deplacer', changements: [{ quoi: 'poser_plan', rang: 4 }] });
	await page.keyboard.down('Meta');
	for (let fois = 0; fois < 4; fois += 1) await page.keyboard.down('d');
	await page.keyboard.up('d');
	await page.keyboard.up('Meta');
	await expect.poll(() => vivant.etat.vu.montage.plans.length).toBe(7);
	await page.waitForTimeout(200);
	expect(vivant.gestes).toHaveLength(2);
});

test('un son se déplace d’une image, de cinq avec Maj, et change de piste', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montagePlein());
	const son = () => { const piste = vivant.etat.vu.montage.pistes.find(({ parties }) => parties.some(({ id }) => id === 'sv2'))!; return { piste: piste.id, images: Math.round(piste.parties.find(({ id }) => id === 'sv2')!.debut_s * 30) }; };
	await pose(page, 'sv2').click();
	await page.keyboard.press('Alt+ArrowRight');
	await expect.poll(son).toEqual({ piste: 'pv', images: 211 });
	await page.keyboard.press('Alt+Shift+ArrowLeft');
	await expect.poll(son).toEqual({ piste: 'pv', images: 206 });
	await page.keyboard.press('Alt+ArrowDown');
	await expect.poll(() => son().piste).not.toBe('pv');
	expect(son().images).toBe(206);
	await expect(page.getByText('Voix 2', { exact: true })).toBeVisible();
	await expect(pose(page, 'sv2')).toBeFocused();
});

test('pendant qu’on tient un plan à la souris, une touche ne fait rien ; Échap le rend à sa place', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const avant = await pose(page, 'b').boundingBox();
	await tirer(page, pose(page, 'b'), 6.5 * (await pxParS(page)), 0, { tenir: true });
	for (const touche of ['Delete', 'q', 'Meta+d', 'Alt+ArrowRight']) await page.keyboard.press(touche);
	await page.keyboard.press('Escape');
	await page.mouse.up();
	await expect.poll(() => pose(page, 'b').boundingBox()).toEqual(avant);
	expect(vivant.gestes).toHaveLength(0);
});
