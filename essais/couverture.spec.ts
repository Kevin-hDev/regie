// Le volet Couverture : trois départs, un refus qui garde le choix, et la couverture carrée d'un son.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { annonces } from './donneesEcrans.ts';
import { montage } from './montageDonnees.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer, lecture } from './videoDonnees.ts';

const fabriquer = (page: Page) => bouton(page, 'Fabriquer la couverture');
const avis = (page: Page) => page.locator('.avis');

test('l’image à l’écran : la vidéo s’arrête, l’aperçu garde cette image, un double-clic ne fabrique qu’une fois', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { envois, demandes } = await montage(page, { onglet: 'couverture', reponses: { annuler: { quoi: 'Couverture fabriquée' } } });
	await jouer(page);
	await expect(fabriquer(page)).toHaveCount(0);
	const regle = (await page.locator('.graduations').boundingBox())!;
	await page.mouse.click(regle.x + regle.width / 2, regle.y + regle.height / 2);
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(5);
	await page.getByRole('button', { name: /^L.image à 0:0/ }).click();
	const { instant, arretee } = await lecture(page);
	expect(arretee).toBe(true);
	const peinte = () => page.locator('.apercu-couverture canvas').evaluate((toile: HTMLCanvasElement) => toile.toDataURL().length);
	const prise = await peinte();
	expect(prise).toBeGreaterThan(1000);
	await page.mouse.click(regle.x + 3, regle.y + regle.height / 2);
	await expect.poll(async () => (await lecture(page)).instant).toBeLessThan(1);
	expect(await peinte()).toBe(prise);
	const lacher = await retenir(page, 'fabriquer_couverture');
	await fabriquer(page).dblclick();
	lacher();
	await expect(avis(page)).toContainText('Couverture fabriquée');
	expect(envois('fabriquer_couverture')).toEqual([{ type: 'fabriquer_couverture', video: 'v1', depart: { type: 'instant', instant_s: instant } }]);
	await expect(fabriquer(page)).toHaveCount(0);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'annuler')).toEqual([{ type: 'annuler', action: 'a1' }]);
	expect(erreurs).toEqual([]);
});

test('une image de l’ordinateur, choisie ou déposée : pas d’aperçu inventé, et rien pour l’ajout de vidéos', async ({ page }) => {
	const { envois, demandes } = await montage(page, { onglet: 'couverture' });
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: ['/Bureau/affiche du pain.png'] }));
	await bouton(page, 'Choisir un fichier').click();
	await expect(page.locator('.apercu-couverture')).toContainText('affiche du pain.png : son aperçu se montre une fois la couverture fabriquée');
	await bouton(page, 'Renoncer').click();
	await expect(fabriquer(page)).toHaveCount(0);
	const lieux = [['/Bureau/autre.webp']];
	await annonces(page, () => lieux.splice(0).map((donnees) => ({ nom: 'depot', donnees })));
	await expect(page.locator('.apercu-couverture')).toContainText('autre.webp');
	await fabriquer(page).click();
	await expect.poll(() => envois('fabriquer_couverture').map(({ depart }) => depart)).toEqual([{ type: 'fichier', lieu: '/Bureau/autre.webp' }]);
	expect(demandes.filter(({ type }) => type === 'examiner_depot')).toEqual([]);
});

test('une image de la bibliothèque ; refusée, elle reste choisie et dit pourquoi', async ({ page }) => {
	const refus: Parameters<typeof montage>[1] = { refus: { fabriquer_couverture: { code: 'fichier_illisible', message: 'Cette image est abîmée. Choisis-en une autre.', reessayable: false } } };
	const { envois } = await montage(page, { onglet: 'couverture', ...refus });
	await bouton(page, 'Image de la bibliothèque').click();
	await expect(page.getByRole('list', { name: 'Images de la bibliothèque' }).getByRole('button')).toHaveCount(2);
	await bouton(page, 'Mur bleu').click();
	await expect(bouton(page, 'Mur bleu')).toHaveAttribute('aria-pressed', 'true');
	await sansFauteGrave(page);
	await fabriquer(page).click();
	await expect(page.locator('.volet').getByRole('alert')).toContainText('Cette image est abîmée. Choisis-en une autre.');
	await expect(bouton(page, 'Mur bleu')).toHaveAttribute('aria-pressed', 'true');
	await expect(fabriquer(page)).toBeEnabled();
	expect(envois('fabriquer_couverture')[0].depart).toEqual({ type: 'element', element: 'fond' });
	await page.getByRole('textbox', { name: 'Rechercher une image' }).fill('table');
	await expect(page.getByRole('list', { name: 'Images de la bibliothèque' }).getByRole('button')).toHaveCount(1);
});

test('un son seul : une couverture carrée, et pas d’image à prendre dans la lecture', async ({ page }) => {
	await montage(page, { onglet: 'couverture', forme: 'son' });
	await expect(bouton(page, 'Choisir un fichier')).toBeVisible();
	await expect(page.getByRole('button', { name: /^L.image à/ })).toHaveCount(0);
	const { width, height } = (await page.locator('.apercu-couverture').boundingBox())!;
	expect(width).toBeCloseTo(height, 0);
});
