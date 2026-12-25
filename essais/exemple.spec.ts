// Savoir qu'on est dans l'exemple dès l'accueil, et en sortir, avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import { bancJoue, demarrage } from './bancJoue.ts';
import { affiches, annonces, atelier, lot } from './donneesEcrans.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const PHRASE = "Tu es dans l'exemple. Ce que tu y changes disparaît quand tu le quittes.";
const GARDE = '/Données de Régie/exemple-garde';
const quitter = (page: Page) => page.getByRole('main').getByRole('button', { name: "Quitter l'exemple" });

async function dansLExemple(page: Page, garde: string | null, refus = {}) {
	let dedans = true;
	const vu = () => ({ ...demarrage(dedans ? atelier({ exemple: true }) : null), exemple_garde: dedans ? null : garde });
	await affiches(page);
	const demandes = await bancJoue(page, { demarrage: vu, videos: lot(8), historique: [], travaux: [], quitter_exemple: () => { dedans = false; return vu(); } }, refus);
	await annonces(page, () => (dedans ? [] : [{ nom: 'message', donnees: { type: 'atelier' } }]));
	return demandes;
}

test("l'accueil dit qu'on est dans l'exemple ; on en sort au clavier, vers le premier lancement", async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await dansLExemple(page, null);
	await page.goto('/');
	await expect(page.getByText(PHRASE)).toBeVisible();
	await capture(page, 'exemple-accueil');
	await sansFauteGrave(page);
	await page.setViewportSize({ width: 640, height: 700 });
	await capture(page, 'exemple-accueil-640');
	expect(await page.getByRole('main').evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBe(0);
	await quitter(page).focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('button', { name: 'Choisir mon dossier de vidéos' })).toBeVisible();
	expect(demandes.filter(({ type }) => type === 'quitter_exemple')).toHaveLength(1);
	await expect(page.locator('.avis')).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('ce que la personne avait ajouté est gardé : on lui dit où, et ça reste affiché', async ({ page }) => {
	await page.clock.install();
	await dansLExemple(page, GARDE);
	await page.goto('/');
	await quitter(page).click();
	const avis = page.locator('.avis');
	await expect(avis).toContainText(GARDE);
	await page.clock.runFor(60_000);
	await expect(avis).toContainText(GARDE);
	await capture(page, 'exemple-fichiers-gardes');
	await sansFauteGrave(page);
	await avis.getByRole('button', { name: 'Fermer' }).click();
	await expect(avis).toHaveCount(0);
});

test('un refus se dit, et on reste dans l’exemple', async ({ page }) => {
	await dansLExemple(page, null, { quitter_exemple: { code: 'disque_plein', message: "Il n'y a plus de place sur le disque.", reessayable: true } });
	await page.goto('/');
	await quitter(page).click();
	await expect(page.locator('.avis')).toContainText('plus de place');
	await expect(page.getByText(PHRASE)).toBeVisible();
});

test("hors de l'exemple, l'accueil n'en parle pas ; les réglages disent toujours où sont les fichiers gardés", async ({ page }) => {
	await affiches(page);
	await bancJoue(page, { demarrage: { ...demarrage(atelier()), exemple_garde: GARDE }, videos: lot(8), historique: [], travaux: [] });
	await page.goto('/');
	await expect(page.getByText('Modifiées récemment')).toBeVisible();
	await expect(page.getByText(PHRASE)).toHaveCount(0);
	await page.goto('/#/reglages');
	const regie = page.getByRole('region', { name: 'Le dossier de Régie' });
	await expect(regie).toContainText(GARDE);
	await expect(regie.getByRole('button', { name: "Quitter l'exemple" })).toHaveCount(0);
});
