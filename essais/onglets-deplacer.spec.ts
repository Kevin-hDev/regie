// Changer l'ordre des onglets de la fenêtre, à la souris et au clavier.
import { expect, test, type Page } from './page.ts';
import { demarrage } from './bancJoue.ts';
import { affiches, atelier } from './donneesEcrans.ts';
import { capture, suivreErreurs } from './regard.ts';
import { banc as bancVideo } from './videoDonnees.ts';

const QUATRE = { Accueil: '#/accueil', Prêtes: '#/videos/pretes', Calendrier: '#/calendrier', Idées: '#/idees' };
const onglets = (page: Page) => page.getByRole('navigation', { name: 'Onglets', exact: true }).getByRole('listitem');
const bouton = (page: Page, nom: string) => onglets(page).filter({ hasText: nom }).getByRole('button').first();
const choisi = (page: Page) => page.locator('.onglets-fenetre [aria-current="page"]');

async function ouvrir(page: Page, adresses: string[] = Object.values(QUATRE)) {
	await affiches(page);
	await bancVideo(page, { demarrage: () => demarrage(atelier({})), videos: [], questions: [], rechercher: [] });
	await page.addInitScript((onglets) => {
		if (sessionStorage.getItem('pose')) return;
		sessionStorage.setItem('pose', '1');
		localStorage.setItem('regie-preferences', JSON.stringify({ version: 1, valeurs: { onglets: JSON.stringify({ version: 1, onglets, choisi: 0 }) } }));
	}, adresses.map((adresse) => ({ adresse, dossier: null })));
	await page.goto('/');
	await expect(onglets(page)).toHaveCount(adresses.length);
}

/** Prend l'onglet au milieu et l'emmène de `rangs` places, sans lâcher. */
async function tirer(page: Page, nom: string, rangs: number) {
	const boite = (await onglets(page).filter({ hasText: nom }).boundingBox())!;
	const [x, y] = [boite.x + boite.width / 2, boite.y + boite.height / 2];
	await page.mouse.move(x, y);
	await page.mouse.down();
	await page.mouse.move(x + rangs * boite.width, y, { steps: 6 });
}

test('à la souris, l’onglet suit le pointeur, les autres s’écartent, et l’ordre se retrouve au lancement suivant', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrir(page);
	await tirer(page, 'Calendrier', -1.7);
	await expect(choisi(page), 'l’onglet tiré est celui qu’on regarde').toHaveText('Calendrier');
	await expect.poll(async () => {
		const gauches = await Promise.all(Object.keys(QUATRE).map(async (nom) => (await onglets(page).filter({ hasText: nom }).boundingBox())!.x));
		return Object.keys(QUATRE).sort((a, b) => gauches[Object.keys(QUATRE).indexOf(a)]! - gauches[Object.keys(QUATRE).indexOf(b)]!);
	}).toEqual(['Calendrier', 'Accueil', 'Prêtes', 'Idées']);
	await capture(page, 'onglets-tires');
	await page.mouse.up();
	await expect(onglets(page)).toHaveText(['Calendrier', 'Accueil', 'Prêtes', 'Idées']);
	await expect(page).toHaveURL(/#\/calendrier$/);
	await tirer(page, 'Accueil', 9);
	await page.mouse.up();
	await expect(onglets(page), 'tiré trop loin, il s’arrête au bout').toHaveText(['Calendrier', 'Prêtes', 'Idées', 'Accueil']);
	await expect(choisi(page)).toHaveText('Accueil');
	expect(await onglets(page).evaluateAll((lis) => lis.filter((li) => li.style.transform !== '').length)).toBe(0);
	await page.reload();
	await expect(onglets(page)).toHaveText(['Calendrier', 'Prêtes', 'Idées', 'Accueil']);
	await expect(choisi(page)).toHaveText('Accueil');
	expect(erreurs).toEqual([]);
});

test('lâché vers la droite, les onglets dépassés restent où ils se sont écartés', async ({ page }) => {
	await ouvrir(page);
	const debut = (await onglets(page).first().boundingBox())!.x;
	await tirer(page, 'Accueil', 2);
	const voisin = onglets(page).filter({ hasText: 'Prêtes' });
	await expect.poll(async () => Math.round((await voisin.boundingBox())!.x)).toBe(Math.round(debut));
	const places = voisin.evaluate((li) => new Promise<number[]>((rendre) => {
		const vues: number[] = [];
		const voir = () => {
			vues.push(li.getBoundingClientRect().left);
			if (vues.length < 12) requestAnimationFrame(voir);
			else rendre(vues);
		};
		addEventListener('pointerup', () => requestAnimationFrame(voir), { once: true });
	}));
	await page.evaluate(() => new Promise(requestAnimationFrame));
	await page.mouse.up();
	for (const place of await places) expect(Math.abs(place - debut)).toBeLessThan(1);
	await expect(onglets(page)).toHaveText(['Prêtes', 'Calendrier', 'Accueil', 'Idées']);
});

test('fermé pendant qu’on le tire, aucun autre ne prend sa place sous le pointeur', async ({ page }) => {
	await ouvrir(page);
	await tirer(page, 'Accueil', 1.3);
	await page.keyboard.press('ControlOrMeta+w');
	await expect(onglets(page)).toHaveText(['Prêtes', 'Calendrier', 'Idées']);
	expect(await onglets(page).evaluateAll((lis) => lis.filter((li) => li.style.transform !== '').length)).toBe(0);
	await page.mouse.up();
	await expect(onglets(page)).toHaveText(['Prêtes', 'Calendrier', 'Idées']);
});

test('un clic choisit sans déplacer, Échap remet tout en place, la croix ne se tire pas', async ({ page }) => {
	await ouvrir(page);
	const ordre = Object.keys(QUATRE);
	await bouton(page, 'Prêtes').click();
	await expect(choisi(page)).toHaveText('Prêtes');
	await tirer(page, 'Accueil', 2);
	await page.keyboard.press('Escape');
	await page.mouse.up();
	await expect(onglets(page)).toHaveText(ordre);
	await tirer(page, 'Idées', 0.3);
	await page.mouse.up();
	await expect(onglets(page), 'moins d’une demi-place : il revient').toHaveText(ordre);
	const croix = (await page.getByRole('button', { name: "Fermer l'onglet : Idées", exact: true }).boundingBox())!;
	await page.mouse.move(croix.x + 8, croix.y + 8);
	await page.mouse.down();
	await page.mouse.move(croix.x - 500, croix.y + 8, { steps: 4 });
	await page.mouse.up();
	await expect(onglets(page)).toHaveText(ordre);
});

test('au clavier, Alt et une flèche déplacent l’onglet, qui garde le clavier', async ({ page }) => {
	await ouvrir(page);
	await bouton(page, 'Prêtes').focus();
	await page.keyboard.press('Alt+ArrowRight');
	await page.keyboard.press('Alt+ArrowRight');
	await expect(onglets(page)).toHaveText(['Accueil', 'Calendrier', 'Idées', 'Prêtes']);
	await expect(bouton(page, 'Prêtes')).toBeFocused();
	await page.keyboard.press('Alt+ArrowRight');
	await expect(onglets(page), 'au bout, rien').toHaveText(['Accueil', 'Calendrier', 'Idées', 'Prêtes']);
	for (let i = 0; i < 4; i++) await page.keyboard.press('Alt+ArrowLeft');
	await expect(onglets(page)).toHaveText(['Prêtes', 'Accueil', 'Calendrier', 'Idées']);
	await expect(bouton(page, 'Prêtes')).toBeFocused();
	await expect(choisi(page), 'déplacer ne change pas de page').toHaveText('Accueil');
});

test('une rangée trop pleine défile quand on tire vers un bout', async ({ page }) => {
	await page.setViewportSize({ width: 900, height: 700 });
	await ouvrir(page, ['#/calendrier', ...Array.from({ length: 19 }, () => '#/idees')]);
	const rangee = page.locator('.onglets-fenetre ul');
	const boite = (await rangee.boundingBox())!;
	await onglets(page).first().hover();
	await page.mouse.down();
	await page.mouse.move(boite.x + boite.width - 60, boite.y + 15, { steps: 4 });
	await page.mouse.move(boite.x + boite.width - 5, boite.y + 15);
	await expect.poll(() => rangee.evaluate((ul) => Math.round(ul.scrollWidth - ul.clientWidth - ul.scrollLeft))).toBeLessThanOrEqual(1);
	await page.mouse.up();
	await expect(onglets(page).last()).toHaveText('Calendrier');
	await expect(choisi(page)).toHaveText('Calendrier');
});

test('une touche répétée garde l’onglet entier dans une rangée pleine, et son nom sous lui', async ({ page }) => {
	await page.setViewportSize({ width: 900, height: 700 });
	await ouvrir(page, ['#/calendrier', ...Array.from({ length: 19 }, () => '#/idees')]);
	const tenu = onglets(page).filter({ hasText: 'Calendrier' });
	await bouton(page, 'Calendrier').focus();
	const rangee = (await page.locator('.onglets-fenetre ul').boundingBox())!;
	const dedans = async () => {
		const { x, width } = (await tenu.boundingBox())!;
		return x >= rangee.x && x + width <= rangee.x + rangee.width;
	};
	for (let i = 0; i < 12; i++) {
		await page.keyboard.press('Alt+ArrowRight');
		expect(await dedans(), `après ${i + 1} appuis`).toBe(true);
	}
	await page.keyboard.press('Alt+ArrowLeft');
	await expect.poll(dedans).toBe(true);
	const bulle = page.getByRole('tooltip');
	await expect(bulle).toHaveText('Calendrier');
	await expect.poll(async () => {
		const [nom, onglet] = [(await bulle.boundingBox())!, (await tenu.boundingBox())!];
		return Math.abs(nom.x + nom.width / 2 - onglet.x - onglet.width / 2) < onglet.width / 2;
	}).toBe(true);
});
