// Ce que l'écran montre pendant que des gestes attendent la réponse du moteur.
import { retenir } from './bancJoue.ts';
import { montageVu } from './editeurDonnees.ts';
import { auTrait, ouvrirPlein, pose, suite } from './montagePlein.ts';
import { ouvrirVivant } from './moteurMontage.ts';
import { expect, test, type Page } from './page.ts';

const vignettes = (page: Page) => page.getByRole('list', { name: 'Fichiers du montage' }).locator('.media');
const retirer = async (page: Page, nom: string) => {
	await vignettes(page).filter({ hasText: nom }).click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Retirer du montage' }).click();
};

test('une relecture entre deux gestes ne ramène pas ce que le moteur n’a pas encore reçu', async ({ page }) => {
	const vivant = await ouvrirVivant(page);
	await expect(vignettes(page)).toHaveCount(4);
	const lacher = await retenir(page, 'changer_montage');
	await retirer(page, 'recolte.jpg');
	await retirer(page, 'compost.mp4');
	await expect(vignettes(page)).toHaveCount(2);
	const avant = vivant.etat.lectures;
	await vivant.relire();
	await expect.poll(() => vivant.etat.lectures).toBeGreaterThan(avant);
	// Le temps que la réponse arrive à l'écran.
	await page.waitForTimeout(300);
	await expect(vignettes(page)).toHaveCount(2);
	lacher();
	await expect.poll(() => vivant.gestes.map(({ revision }) => revision)).toEqual([3, 4]);
	await expect.poll(() => vivant.etat.vu.montage.medias.length).toBe(2);
	await expect(vignettes(page)).toHaveCount(2);
});

test('au dernier geste parti, l’écran relit et montre ce que dit le moteur', async ({ page }) => {
	const vivant = await ouvrirVivant(page);
	await expect(vignettes(page)).toHaveCount(4);
	const lacher = await retenir(page, 'changer_montage');
	await retirer(page, 'recolte.jpg');
	const avant = vivant.etat.lectures;
	lacher();
	await expect.poll(() => vivant.etat.lectures).toBeGreaterThan(avant);
	await expect(vignettes(page)).toHaveCount(3);
});

test('un refus « changé ailleurs » jette ce qui attendait et montre ce que dit le moteur', async ({ page }) => {
	const vivant = await ouvrirVivant(page, montageVu());
	await expect(vignettes(page)).toHaveCount(4);
	const lacher = await retenir(page, 'changer_montage');
	await retirer(page, 'recolte.jpg');
	await retirer(page, 'compost.mp4');
	await expect(vignettes(page)).toHaveCount(2);
	await vivant.ailleurs((montage) => ({ ...montage, medias: montage.medias.filter(({ id }) => id !== 'm3') }), { annoncer: false });
	lacher();
	await expect(page.getByText("Ce montage vient de changer. Ton dernier geste n'a pas été gardé.").last()).toBeVisible();
	await expect(vignettes(page)).toHaveCount(3);
	expect(vivant.gestes).toHaveLength(1);
	expect(vivant.etat.vu.montage.medias.map(({ id }) => id)).toEqual(['m1', 'm2', 'm4']);
});

test('deux touches de suite, sans attendre le moteur, partent l’une après l’autre', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const lacher = await retenir(page, 'changer_montage');
	await auTrait(page, 6);
	await page.keyboard.press('Meta+b');
	await page.keyboard.press('Delete');
	await expect(page.locator('.morceau.plan')).toHaveCount(6);
	expect(vivant.gestes.length).toBeLessThan(2);
	lacher();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'c 6', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes.map(({ revision }) => revision)).toEqual([3, 4]);
});

test('une touche tenue pendant que le geste d’avant s’enregistre part après lui', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	const lacher = await retenir(page, 'changer_montage');
	await auTrait(page, 6);
	// Le clic sur la règle lui a laissé le clavier : elle rend ce qui n'est pas à elle.
	await page.keyboard.press('Meta+b');
	await page.keyboard.down('Alt');
	await page.keyboard.down('ArrowRight');
	lacher();
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'neuf 3', 'c 6', 'd 3', 'e 4', 'f 2']);
	await page.waitForTimeout(300);
	await page.keyboard.up('ArrowRight');
	await page.keyboard.up('Alt');
	await expect.poll(() => suite(vivant)).toEqual(['a 4', 'b 2', 'c 6', 'neuf 3', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes.map(({ revision }) => revision)).toEqual([3, 4]);
});

test('une IA change le montage pendant qu’on tient une touche : rien ne l’écrase, et l’écran le dit', async ({ page }) => {
	const vivant = await ouvrirPlein(page);
	await pose(page, 'b').click();
	await page.keyboard.down('Alt');
	await page.keyboard.down('ArrowRight');
	await vivant.ailleurs((montage) => ({ ...montage, plans: montage.plans.filter(({ id }) => id !== 'a') }));
	await page.waitForTimeout(300);
	await page.keyboard.up('ArrowRight');
	await page.keyboard.up('Alt');
	await expect(page.getByText("Ce montage vient de changer. Ton dernier geste n'a pas été gardé.").last()).toBeVisible();
	await expect(page.locator('.morceau.plan')).toHaveCount(5);
	expect(suite(vivant)).toEqual(['b 5', 'c 6', 'd 3', 'e 4', 'f 2']);
	expect(vivant.gestes).toHaveLength(0);
});
