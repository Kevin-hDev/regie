// Choisir plusieurs éléments d'un montage : en les entourant, au clic avec une touche, au clavier. Et ce que l'écran en montre.
import { au, cerner, choisisIci, montageGarni, phrase } from './groupeJoue.ts';
import { auTrait, montagePlein, ouvrirPlein, partie, piste, pose, pxParS } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const cadre = (page: Page) => page.locator('.cerne');
const volet = (page: Page, nombre: number) => page.getByText(`${nombre} éléments choisis`, { exact: true });
const instant = (page: Page) => page.locator('.lecteur .instant');

test('un cadre tiré dans le vide choisit tout ce qu’il touche, sur toutes les pistes, pendant le geste', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { gestes } = await ouvrirPlein(page, montageGarni());
	await auTrait(page, 12);
	const avant = await instant(page).textContent();
	await expect(cadre(page)).toBeHidden();
	// D'après la fin des bruitages vers le haut : de 8 s à 3,5 s.
	await cerner(page, await au(page, 'pb', 8), await au(page, 'film', 5), { tenir: true });
	await expect(cadre(page)).toBeVisible();
	await expect.poll(() => choisisIci(page)).toBe('b sb1 sm sv1 sv2');
	const fin = await au(page, 'dessus 0', 3.5);
	await page.mouse.move(fin.x, fin.y, { steps: 5 });
	await expect.poll(() => choisisIci(page)).toBe('a b p sb1 sm sv1 sv2 t v1/s2');
	await capture(page, `groupe-cadre-${THEME}`);
	await page.mouse.up();
	await expect(cadre(page)).toBeHidden();
	await expect.poll(() => choisisIci(page)).toBe('a b p sb1 sm sv1 sv2 t v1/s2');
	await expect(volet(page, 9)).toBeVisible();
	await capture(page, `groupe-choisis-${THEME}`);
	await sansFauteGrave(page);
	expect(await instant(page).textContent(), 'le trait de lecture ne bouge pas').toBe(avant);
	expect(gestes).toHaveLength(0);
	expect(erreurs).toEqual([]);
});

test('un clic simple dans le vide, ou Échap, laisse tout ; Échap pendant le cadre rend le choix d’avant', async ({ page }) => {
	await ouvrirPlein(page, montageGarni());
	const [de, a] = [await au(page, 'pb', 8), await au(page, 'pv', 5)];
	await cerner(page, de, a);
	await expect.poll(() => choisisIci(page)).toBe('sb1 sm sv1 sv2');
	await page.mouse.click(de.x, de.y);
	await expect.poll(() => choisisIci(page)).toBe('');
	await cerner(page, de, a);
	await page.keyboard.press('Escape');
	await expect.poll(() => choisisIci(page)).toBe('');
	await pose(page, 'c').click();
	await cerner(page, de, a, { tenir: true });
	await expect.poll(() => choisisIci(page)).toBe('sb1 sm sv1 sv2');
	await page.keyboard.press('Escape');
	await expect(cadre(page)).toBeHidden();
	await page.mouse.up();
	await expect.poll(() => choisisIci(page)).toBe('c');
});

test('le cadre ne part ni d’un élément, ni de son bord, ni de la règle, ni de la marge', async ({ page }) => {
	await ouvrirPlein(page);
	await pose(page, 'sv3').click();
	const regle = (await page.locator('.pistes-montage .graduations').boundingBox())!;
	const film = await au(page, 'film', 7);
	for (const de of [film, await au(page, 'pv', 16.05), { x: regle.x + 60, y: regle.y + regle.height / 2 }]) {
		await cerner(page, de, { x: de.x + 90, y: de.y + 60 }, { tenir: true });
		await expect(cadre(page)).toBeHidden();
		await page.keyboard.press('Escape');
		await page.mouse.up();
	}
	// La marge à droite des pistes est à ce qui défile, comme sa barre : Chromium n'annonce aucun mouvement pendant qu'on tire la barre elle-même.
	const { x, y, width, height } = (await page.locator('.pistes-montage .pistes-defile').boundingBox())!;
	const marge = { x: x + width - 4, y: y + height / 2 };
	expect(await page.evaluate((ici) => document.elementFromPoint(ici.x, ici.y)!.className, marge)).toContain('pistes-defile');
	await cerner(page, marge, { x: marge.x - 90, y: marge.y + 40 }, { tenir: true });
	await expect(cadre(page)).toBeHidden();
	await page.mouse.up();
});

for (const { nom, hauteur, vu } of [
	{ nom: 'des pistes qui tiennent dans la hauteur', hauteur: 800, vu: montageGarni },
	{ nom: 'des pistes qui dépassent', hauteur: 620, vu: montageGarni },
	{ nom: 'une seule piste', hauteur: 800, vu: () => montagePlein({ pistes: [] }) },
]) test(`sous la dernière piste, tout le vide démarre un cadre : ${nom}`, async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: hauteur });
	await ouvrirPlein(page, vu());
	await expect(pose(page, 'a')).toBeVisible();
	for (let fois = 0; fois < 4; fois += 1) await page.keyboard.press('Meta+=');
	const { fin, bas, zone, barre } = await page.locator('.pistes-montage .pistes-defile').evaluate((vue: HTMLElement) => {
		vue.scrollTop = vue.scrollHeight;
		const du = (un: Element) => un.getBoundingClientRect().bottom;
		return { fin: du([...vue.querySelectorAll('.piste')].at(-1)!), bas: vue.getBoundingClientRect().top + vue.clientHeight, zone: du(vue.closest('.pistes-montage')!), barre: vue.offsetHeight - vue.clientHeight };
	});
	expect(bas - fin, 'la marge sous les pistes').toBeGreaterThanOrEqual(24);
	expect(zone - barre - bas, 'rien de vide qui ne réponde pas').toBeLessThanOrEqual(1);
	const { x } = await au(page, 'film', 1);
	for (const y of [fin + 3, (fin + bas) / 2, bas - 3]) {
		await cerner(page, { x, y }, { x: x + 60, y: fin - 60 }, { tenir: true });
		await expect(cadre(page)).toBeVisible();
		await expect.poll(() => choisisIci(page)).not.toBe('');
		await page.keyboard.press('Escape');
		await page.mouse.up();
	}
	await capture(page, `groupe-vide-${hauteur}-${vu().montage.pistes.length}-${THEME}`);
});

test('Maj ou la commande et un clic ajoutent, puis retirent ; un cadre avec Maj ajoute', async ({ page }) => {
	const { gestes } = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await pose(page, 'sv2').click({ modifiers: ['Shift'] });
	await expect.poll(() => choisisIci(page)).toBe('b sv2');
	await pose(page, 'sb2').click({ modifiers: ['ControlOrMeta'] });
	await expect.poll(() => choisisIci(page)).toBe('b sb2 sv2');
	await pose(page, 'b').click({ modifiers: ['Shift'] });
	await expect.poll(() => choisisIci(page)).toBe('sb2 sv2');
	await page.keyboard.down('Shift');
	await cerner(page, await au(page, 'pb', 2), await au(page, 'pb', 4.5));
	const vide = await au(page, 'pb', 8);
	await page.mouse.click(vide.x, vide.y);
	await page.keyboard.up('Shift');
	await expect.poll(() => choisisIci(page), 'Maj et un clic dans le vide ne lâchent rien').toBe('sb1 sb2 sv2');
	// Un clic simple sur l'un d'eux ne garde que lui, et son volet revient.
	await pose(page, 'sv2').click();
	await expect.poll(() => choisisIci(page)).toBe('sv2');
	await expect(page.getByText(/éléments choisis/)).toHaveCount(0);
	expect(gestes).toHaveLength(0);
});

test('au clavier : Maj et Entrée ajoutent celui où est le clavier, la commande et A prennent tout, Échap laisse tout', async ({ page }) => {
	await ouvrirPlein(page, montageGarni());
	await pose(page, 'a').click();
	await pose(page, 'sv1').focus();
	await page.keyboard.press('Shift+Enter');
	await expect.poll(() => choisisIci(page)).toBe('a sv1');
	await expect(pose(page, 'sv1')).toBeFocused();
	await page.keyboard.press('ControlOrMeta+a');
	await expect.poll(() => choisisIci(page)).toBe('a b c d e f p sb1 sb2 sm sv1 sv2 sv3 t v1/s1 v1/s2');
	await expect(volet(page, 16)).toBeVisible();
	await page.keyboard.press('Escape');
	await expect.poll(() => choisisIci(page)).toBe('');
	await expect(page.getByText(/éléments choisis/)).toHaveCount(0);
});

test('près d’un bord, les pistes défilent et le cadre suit', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 620 });
	await ouvrirPlein(page, montageGarni());
	await expect(pose(page, 'a')).toBeVisible();
	for (let fois = 0; fois < 4; fois += 1) await page.keyboard.press('Meta+=');
	const defile = page.locator('.pistes-montage .pistes-defile');
	const place = () => defile.evaluate((vue) => [vue.scrollLeft, vue.scrollTop]);
	await defile.evaluate((vue) => { [vue.scrollLeft, vue.scrollTop] = [0, vue.scrollHeight]; });
	const [, bas] = await place();
	expect(bas, 'les pistes dépassent en hauteur').toBeGreaterThan(20);
	const { x, y, width } = (await defile.boundingBox())!;
	const de = await au(page, 'pb', 1.5);
	await cerner(page, de, { x: x + width - 6, y: de.y }, { tenir: true });
	await expect.poll(async () => (await place())[0]).toBeGreaterThan(600);
	await page.mouse.move(x + width - 200, y + 32, { steps: 4 });
	await expect.poll(async () => (await place())[1], 'vers le haut aussi').toBe(0);
	await page.mouse.up();
	// Le cadre part toujours d'où la main a appuyé, sorti de la vue depuis.
	await defile.evaluate((vue) => { vue.scrollLeft = 0; });
	await expect(pose(page, 'sb1')).toHaveAttribute('aria-pressed', 'true');
	await expect(pose(page, 'sv1')).toHaveAttribute('aria-pressed', 'true');
});

test('des éléments trop serrés pour un bouton se choisissent et se voient choisis', async ({ page }) => {
	const sons = Array.from({ length: 80 }, (_, rang) => partie(`k${rang}`, 'secateur', rang * 0.3, 0.05));
	await ouvrirPlein(page, montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 10, 5.5)), piste('pb', 'bruitage', ...sons)] }));
	await cerner(page, await au(page, 'pv', 2), await au(page, 'pb', 8));
	await expect(volet(page, 20)).toBeVisible();
	const bandes = page.locator('[data-rangee="pb"] .etroits');
	await expect(bandes.first()).toBeVisible();
	await capture(page, `groupe-etroits-${THEME}`);
	const s = await pxParS(page);
	const [premiere, rail] = [(await bandes.first().boundingBox())!, (await page.locator('[data-rangee="pb"] .rail').boundingBox())!];
	expect(premiere.x - rail.x).toBeCloseTo(2.1 * s, 0);
	// Un clic de plus sur l'un d'eux, sans bouton à lui, le retire.
	const un = await au(page, 'pb', 3.025);
	await page.keyboard.down('Shift');
	await page.mouse.click(un.x, un.y);
	await page.keyboard.up('Shift');
	await expect(volet(page, 19)).toBeVisible();
});

test('au-delà de ce qu’un seul geste peut porter, rien ne part et l’écran le dit', async ({ page }) => {
	const vu = montagePlein();
	vu.montage.sous_titres = { ...vu.montage.sous_titres, medias: [{ media: 'v1', phrases: Array.from({ length: 1001 }, (_, rang) => phrase(`x${rang}`, 'sème', rang * 0.005, rang * 0.005 + 0.004)) }] };
	const { gestes } = await ouvrirPlein(page, vu);
	await expect(pose(page, 'a')).toBeVisible();
	await page.keyboard.press('ControlOrMeta+a');
	await page.keyboard.press('Delete');
	await expect(page.getByText(/^Ce geste change trop de choses d'un coup/).last()).toBeVisible();
	await expect(page.locator('.morceau.plan')).toHaveCount(6);
	await expect(page.getByText(/éléments choisis/)).toBeVisible();
	expect(gestes).toHaveLength(0);
});
