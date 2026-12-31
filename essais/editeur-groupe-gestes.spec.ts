// Agir sur plusieurs éléments d'un montage d'un coup : un seul envoi, donc une seule annulation, et les écarts gardés.
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { au, cerner, choisisIci, montageGarni } from './groupeJoue.ts';
import { auTrait, bout, montagePlein, ouvrirPlein, pose, pxParS, suite } from './montagePlein.ts';
import { tirer } from './montageDonnees.ts';
import type { Vivant } from './moteurMontage.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const DEPART = ['a 4', 'b 5', 'c 6', 'd 3', 'e 4', 'f 2'];
const COMMANDE = 'ControlOrMeta';
/** Le montage sans sa révision, qui monte aussi quand on annule. */
const contenu = ({ etat }: Vivant): Partial<Montage> => ({ ...etat.vu.montage, revision: undefined });
/** Où commence chaque son, au centième. */
const debuts = ({ etat }: Vivant) => Object.fromEntries(etat.vu.montage.pistes.flatMap(({ parties }) => parties.map(({ id, debut_s }) => [id, Math.round(debut_s * 100) / 100])));
const choisir = async (page: Page, ...ids: string[]) => {
	for (const [rang, id] of ids.entries()) await pose(page, id).click({ modifiers: rang === 0 ? [] : ['Shift'] });
	await expect.poll(() => choisisIci(page)).toBe(ids.toSorted().join(' '));
};

test('entourer, supprimer, annuler une fois : tout revient à l’identique', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montageGarni());
	const avant = contenu(vivant);
	await cerner(page, await au(page, 'pb', 8), await au(page, 'dessus 0', 3.5));
	await expect.poll(() => choisisIci(page)).toBe('a b p sb1 sm sv1 sv2 t v1/s2');
	await page.keyboard.press('Delete');
	await expect.poll(() => vivant.gestes.length).toBe(1);
	expect(suite(vivant)).toEqual(['c 6', 'd 3', 'e 4', 'f 2']);
	// Les 9 s de « a » et « b » parties, l'aimant garde les autres sons en face de leur image.
	expect(debuts(vivant)).toEqual({ sv3: 7, sb2: 5.8 });
	expect(vivant.etat.vu.montage.dessus).toEqual([]);
	await expect.poll(() => choisisIci(page)).toBe('');
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => suite(vivant)).toEqual(DEPART);
	expect(contenu(vivant)).toEqual(avant);
	await expect(page.locator('.morceau.plan')).toHaveCount(6);
	expect(vivant.gestes).toHaveLength(1);
});

test('tirés ensemble, les sons gardent leurs écarts, et aucun ne passe avant 0', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const avant = contenu(vivant);
	const s = await pxParS(page);
	await page.keyboard.press('p');
	await choisir(page, 'sv1', 'sb1', 'sv2');
	await tirer(page, pose(page, 'sb1'), 0.8 * s, 0, { tenir: true });
	expect(vivant.gestes).toHaveLength(0);
	await expect(page.locator('.pistes-montage')).toHaveAttribute('data-glisse', 'true');
	await page.mouse.up();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	const { sv1, sv2, sv3, sb1, sb2 } = debuts(vivant);
	expect(sv1).toBeCloseTo(1.3, 1);
	expect([sv2 - sv1, sb1 - sv1, sv3, sb2].map((ecart) => Math.round(ecart * 100) / 100)).toEqual([6.5, 3.4, 16, 14.8]);
	expect(suite(vivant)).toEqual(DEPART);
	await expect.poll(() => choisisIci(page)).toBe('sb1 sv1 sv2');
	await tirer(page, pose(page, 'sv2'), -5 * s);
	await expect.poll(() => vivant.gestes.length).toBe(2);
	expect(debuts(vivant)).toMatchObject({ sv1: 0, sv2: 6.5, sb1: 3.4 });
	await page.keyboard.press(`${COMMANDE}+z`);
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => contenu(vivant)).toEqual(avant);
});

test('les plans choisis passent ensemble, dans leur ordre, et emmènent ce qui est choisi avec eux', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const s = await pxParS(page);
	await choisir(page, 'a', 'c', 'sb1');
	const avant = await pose(page, 'a').boundingBox();
	await tirer(page, pose(page, 'a'), 14.5 * s, 0, { tenir: true });
	await expect(page.locator('.piste.film .tenue')).toBeVisible();
	expect((await pose(page, 'a').boundingBox())!.x).toBeGreaterThan(avant!.x + 4 * s);
	await capture(page, `groupe-tire-${THEME}`);
	await page.mouse.up();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	const ordre = suite(vivant).map((un) => un[0]).join('');
	expect(ordre).toMatch(/^b.*ac.*$/);
	const debutDe = (id: string) => { const { plans } = vivant.etat.vu.montage; return plans.slice(0, plans.findIndex((un) => un.id === id)).reduce((total, { duree_s }) => total + duree_s, 0); };
	expect(debuts(vivant).sb1).toBeCloseTo(3.9 + debutDe('a'), 2);
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => suite(vivant)).toEqual(DEPART);
	expect(debuts(vivant).sb1).toBe(3.9);
});

test('Échap rend le groupe tiré à sa place, et un clic sans bouger ne garde que lui', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await choisir(page, 'sv2', 'sv3');
	const avant = await pose(page, 'sv3').boundingBox();
	await tirer(page, pose(page, 'sv2'), 60, 0, { tenir: true });
	expect((await pose(page, 'sv3').boundingBox())!.x).toBeGreaterThan(avant!.x + 20);
	await page.keyboard.press('Escape');
	await page.mouse.up();
	expect(await pose(page, 'sv3').boundingBox()).toEqual(avant);
	await expect.poll(() => choisisIci(page)).toBe('sv2 sv3');
	await expect(bout(page, 'sv2', 'fin'), 'à plusieurs, les bords ne se tirent pas').toHaveCount(0);
	expect(vivant.gestes).toHaveLength(0);
	await pose(page, 'sv2').click();
	await expect.poll(() => choisisIci(page)).toBe('sv2');
	await expect(bout(page, 'sv2', 'fin')).toHaveCount(1);
});

test('copier et coller un groupe garde ses écarts ; couper pour coller ailleurs l’emporte', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const avant = contenu(vivant);
	await choisir(page, 'sv1', 'sb1');
	await page.keyboard.press(`${COMMANDE}+c`);
	expect(vivant.gestes).toHaveLength(0);
	await auTrait(page, 18);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => vivant.gestes.length).toBe(1);
	const neufs = Object.entries(debuts(vivant)).filter(([id]) => id.length > 3).map(([, debut]) => debut).sort((un, autre) => un - autre);
	expect(neufs).toHaveLength(2);
	expect(neufs[0]).toBeCloseTo(18, 1);
	expect(neufs[1] - neufs[0]).toBeCloseTo(3.4, 2);
	await expect(page.getByText('2 éléments choisis', { exact: true })).toBeVisible();
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => contenu(vivant)).toEqual(avant);
	await choisir(page, 'b', 'd');
	await page.keyboard.press(`${COMMANDE}+x`);
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'c 6', 'e 4', 'f 2']);
	await auTrait(page, 0);
	await page.keyboard.press(`${COMMANDE}+v`);
	await expect.poll(() => suite(vivant)).toEqual(['neuf 5', 'neuf 3', 'a 4', 'c 6', 'e 4', 'f 2']);
	expect(vivant.gestes).toHaveLength(3);
});

test('dupliquer un groupe le pose à la suite, choisi, en un seul envoi', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await choisir(page, 'a', 'b', 'sb1');
	await page.keyboard.press(`${COMMANDE}+d`);
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 5', 'neuf 4', 'neuf 5', 'c 6', 'd 3', 'e 4', 'f 2']);
	const copie = Object.entries(debuts(vivant)).find(([id]) => id.length > 3)!;
	expect(copie[1]).toBeCloseTo(3.9 + 9, 2);
	expect(vivant.gestes).toHaveLength(1);
	await expect(page.getByText('3 éléments choisis', { exact: true })).toBeVisible();
	await expect(pose(page, 'a')).toHaveAttribute('aria-pressed', 'false');
});

test('le menu et le volet agissent sur tous ; le menu d’un autre élément ne garde que lui', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await auTrait(page, 10);
	await choisir(page, 'c', 'sv2', 'sb1');
	for (const nom of ['Couper ici', 'Dupliquer', 'Copier', 'Couper pour coller ailleurs', 'Supprimer']) await expect(page.locator('.boutons-ligne').getByRole('button', { name: nom })).toBeEnabled();
	await page.locator('.boutons-ligne').getByRole('button', { name: 'Couper ici' }).click();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	expect([vivant.etat.vu.montage.plans.length, vivant.etat.vu.montage.pistes[0].parties.length, vivant.etat.vu.montage.pistes[2].parties.length]).toEqual([7, 4, 2]);
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => suite(vivant)).toEqual(DEPART);
	await page.keyboard.press('Escape');
	await choisir(page, 'b', 'sv3');
	await pose(page, 'b').click({ button: 'right' });
	await expect(page.getByRole('menu', { name: '2 éléments choisis' })).toBeVisible();
	await capture(page, `groupe-menu-${THEME}`);
	await sansFauteGrave(page);
	await page.getByRole('menuitem', { name: 'Supprimer' }).click();
	await expect.poll(() => vivant.gestes.length).toBe(2);
	expect(suite(vivant)).toEqual(['a 4', 'c 6', 'd 3', 'e 4', 'f 2']);
	expect(debuts(vivant).sv3).toBeUndefined();
	await choisir(page, 'a', 'c');
	await pose(page, 'd').click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Détacher le son' })).toHaveCount(0);
	await expect.poll(() => choisisIci(page)).toBe('d');
});

test('un montage à regarder seulement se choisit à plusieurs, se copie, et ne bouge pas', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montagePlein({ suite: { lecture_seule: true } }));
	await cerner(page, await au(page, 'pb', 8), await au(page, 'film', 5));
	await expect.poll(() => choisisIci(page)).toBe('b sb1 sm sv1 sv2');
	for (const nom of ['Couper ici', 'Dupliquer', 'Couper pour coller ailleurs', 'Supprimer']) await expect(page.locator('.boutons-ligne').getByRole('button', { name: nom })).toBeDisabled();
	await expect(page.locator('.boutons-ligne').getByRole('button', { name: 'Copier' })).toBeEnabled();
	const avant = await pose(page, 'sv2').boundingBox();
	await tirer(page, pose(page, 'sv2'), 60, 0, { tenir: true });
	await page.waitForTimeout(200);
	expect(await pose(page, 'sv2').boundingBox(), 'rien ne suit la main').toEqual(avant);
	await page.mouse.up();
	await page.keyboard.press('Delete');
	await page.waitForTimeout(200);
	expect(vivant.gestes).toHaveLength(0);
});

test('un groupe tiré pendant qu’une IA change le montage garde les deux', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const s = await pxParS(page);
	await page.keyboard.press('p');
	await choisir(page, 'sv2', 'sv3', 'sb2');
	await tirer(page, pose(page, 'sv2'), 0.5 * s, 0, { tenir: true });
	await vivant.ailleurs((montage) => ({ ...montage, pistes: montage.pistes.map((piste) => ({ ...piste, parties: piste.parties.filter(({ id }) => id !== 'sv3') })) }));
	await page.waitForTimeout(300);
	await page.mouse.up();
	await expect.poll(() => vivant.gestes.length).toBe(1);
	const { sv2, sb2, sv3 } = debuts(vivant);
	expect(sv3).toBeUndefined();
	expect([sv2 > 7.3, Math.round((sb2 - sv2) * 100) / 100]).toEqual([true, 7.8]);
});
