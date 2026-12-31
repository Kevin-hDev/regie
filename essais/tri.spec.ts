// Trier un gros dossier : une vidéo seule, un groupe, un dossier entier, et jamais tout sans le vouloir.
import { expect, test, type Page } from './page.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { affiches, atelier, video } from './donneesEcrans.ts';
import { capture, sansFauteGrave } from './regard.ts';

const A_TRIER = { etape: { type: 'a_trier' as const } };
const RANGEES = [['films/cuisine/pain/rushs', 3], ['films/cuisine/pain/publication', 1], ['films/voyage/lac', 2], ['essais', 4]] as const;
const VIDEOS: VideoVue[] = RANGEES.flatMap(([dossier, nombre], rang) => Array.from({ length: nombre }, (_, suite) => video(rang * 10 + suite + 1, { ...A_TRIER, titre: `${dossier.split('/').at(-1)} ${suite + 1}`, dossier })));

async function ouvrir(page: Page, videos = VIDEOS) {
	await affiches(page);
	const demandes = await bancJoue(page, { demarrage: demarrage(atelier()), videos, travaux: [], classer: { action: 'c1' } });
	await page.goto('/#/videos/a-trier');
	await expect(lignes(page).first()).toBeVisible();
	return demandes;
}
const lignes = (page: Page) => page.getByRole('main').getByRole('option');
const cocher = (page: Page, rang: number, maj = false) => lignes(page).nth(rang).locator('[data-case]').click(maj ? { modifiers: ['Shift'] } : {});
const classees = (demandes: { type: string }[]) => demandes.filter(({ type }) => type === 'classer').map((demande) => (demande as unknown as { videos: string[] }).videos.length);
const bandeau = (page: Page) => page.getByRole('toolbar', { name: 'Actions' });

test('une seule vidéo, puis un groupe : le reste ne bouge pas', async ({ page }) => {
	const demandes = await ouvrir(page);
	await cocher(page, 0);
	await expect(page.getByText('1 vidéo choisie')).toBeVisible();
	await expect(page.getByRole('checkbox', { name: 'Tout choisir' })).toHaveAttribute('aria-checked', 'mixed');
	await bandeau(page).getByRole('button', { name: 'Abandonnée' }).click();
	await expect(lignes(page)).toHaveCount(9);
	await cocher(page, 1);
	await cocher(page, 4, true);
	await expect(page.getByText('4 vidéos choisies')).toBeVisible();
	await sansFauteGrave(page);
	await bandeau(page).getByRole('button', { name: 'Déjà en ligne' }).click();
	await expect(lignes(page)).toHaveCount(5);
	expect(classees(demandes)).toEqual([1, 4]);
});

test('depuis l’aperçu : la vidéo regardée se classe seule, même quand d’autres sont cochées, et la suivante prend sa place', async ({ page }) => {
	const demandes = await ouvrir(page);
	await cocher(page, 5);
	await cocher(page, 6);
	await lignes(page).nth(1).click();
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	const titre = await lignes(page).nth(2).locator('b').textContent();
	await apercu.getByRole('button', { name: 'Déjà en ligne' }).click();
	await expect(lignes(page)).toHaveCount(9);
	expect(classees(demandes)).toEqual([1]);
	await expect(apercu.getByRole('heading')).toHaveText(titre!);
	await expect(page.getByText('2 vidéos choisies')).toBeVisible();
});

test('un dossier à la fois : on descend dedans, on remonte, et « Tout choisir » ne prend que ce qu’on voit', async ({ page }) => {
	const demandes = await ouvrir(page);
	const dossier = page.getByRole('button', { name: /^Sous-dossier/ });
	await dossier.click();
	await expect(page.getByRole('menuitemradio')).toHaveText(['Tous', 'essais (4)', 'films (6)']);
	await capture(page, 'tri-dossiers');
	await page.getByRole('menuitemradio', { name: 'films (6)' }).click();
	await expect(lignes(page)).toHaveCount(6);
	await dossier.click();
	await expect(page.getByRole('menuitemradio')).toHaveText(['Tous', 'films', 'cuisine/pain (4)', 'voyage/lac (2)']);
	await page.getByRole('menuitemradio', { name: 'cuisine/pain (4)' }).click();
	await expect(lignes(page)).toHaveCount(4);
	await page.getByRole('checkbox', { name: 'Tout choisir' }).click();
	await bandeau(page).getByRole('button', { name: 'Déjà en ligne' }).click();
	await expect(lignes(page)).toHaveCount(0);
	expect(classees(demandes)).toEqual([4]);
	// Le dossier est vide : on peut toujours en sortir.
	await dossier.click();
	await page.getByRole('menuitemradio', { name: 'Tous' }).click();
	await expect(lignes(page)).toHaveCount(6);
});

test('clic droit : sur une vidéo seule, sur les cochées, ou pour choisir tout son dossier', async ({ page }) => {
	const demandes = await ouvrir(page);
	await cocher(page, 0);
	await lignes(page).nth(5).click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Ouvrir', exact: true })).toBeVisible();
	await capture(page, 'tri-clic-droit');
	await sansFauteGrave(page);
	await page.getByRole('menuitem', { name: /^Choisir les 3 vidéos/ }).click();
	await expect(page.getByText('4 vidéos choisies')).toBeVisible();
	await lignes(page).nth(5).click({ button: 'right' });
	await expect(page.getByRole('menu', { name: '4 vidéos choisies' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('menu')).toHaveCount(0);
	await lignes(page).nth(8).click({ button: 'right' });
	await page.getByRole('menuitemradio', { name: 'En ligne' }).click();
	await expect(lignes(page)).toHaveCount(9);
	expect(classees(demandes)).toEqual([1]);
	await expect(page.getByText('4 vidéos choisies')).toBeVisible();
});

test('en grille et à l’étroit, on coche aussi une vidéo sans l’ouvrir', async ({ page }) => {
	await ouvrir(page);
	await page.getByRole('radio', { name: 'Grille' }).click();
	await cocher(page, 2);
	await expect(page.getByText('1 vidéo choisie')).toBeVisible();
	await page.setViewportSize({ width: 400, height: 800 });
	await cocher(page, 3);
	await expect(page.getByText('2 vidéos choisies')).toBeVisible();
	await expect(page).toHaveURL(/a-trier/);
	const { scrollWidth, clientWidth } = await page.evaluate(() => ({ scrollWidth: document.documentElement.scrollWidth, clientWidth: document.documentElement.clientWidth }));
	expect(scrollWidth).toBeLessThanOrEqual(clientWidth);
	await capture(page, 'tri-etroit');
});
