// Ce qu'on écrit sur l'écran d'une vidéo, un retour ou le titre : rien ne se perd, et le clavier revient d'où il venait.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { FAIT, banc, bouton, detail, jouer, ouvrir, retour } from './videoDonnees.ts';

const RETOURS = [retour('r1', 3, 'Couper ici.'), retour('r2', 8, 'Le son baisse.')];
const saisie = (page: Page) => page.getByRole('textbox', { name: /Ce qu.il faut changer/ });
const avis = (page: Page) => page.locator('.avis');
const ECRIRE = 'Écrire un retour ici';

async function corriger(page: Page, rang: number) {
	await page.getByRole('button', { name: 'Actions sur ce retour' }).nth(rang).click();
	await page.getByRole('menuitem', { name: 'Modifier le texte' }).click();
}

test('corriger un autre retour efface le texte commencé : l’avis le dit, et « Annuler » le rend ouvert', async ({ page }) => {
	await ouvrir(page, 'vertical', { retours: RETOURS });
	await jouer(page);
	await page.keyboard.press('r');
	await page.keyboard.type('Mon texte commencé');
	await page.keyboard.press('Escape');
	await corriger(page, 0);
	await expect(saisie(page)).toHaveValue('Couper ici.');
	await expect(avis(page)).toContainText('Texte effacé');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('Mon texte commencé');
	await expect(saisie(page)).toBeFocused();
	await expect(avis(page)).toHaveCount(0);

	// Ce qui s'écrit avant d'annuler ne se perd pas non plus.
	await corriger(page, 0);
	await expect(saisie(page)).toBeFocused();
	await page.keyboard.type(' Vraiment.');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('Mon texte commencé');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('Couper ici. Vraiment.');
});

test('passer d’une correction à l’autre sans rien changer n’efface rien, donc n’annonce rien', async ({ page }) => {
	await ouvrir(page, 'vertical', { retours: RETOURS });
	await jouer(page);
	await corriger(page, 0);
	await expect(saisie(page)).toHaveValue('Couper ici.');
	await corriger(page, 1);
	await expect(saisie(page)).toHaveValue('Le son baisse.');
	await expect(avis(page)).toHaveCount(0);
});

const FERMETURES: [string, (page: Page) => Promise<void>, string][] = [
	['Entrée', (page) => page.keyboard.press('Enter'), ECRIRE],
	['Échap', (page) => page.keyboard.press('Escape'), 'Reprendre ton retour à 0:00,0'],
	['« Enregistrer »', (page) => bouton(page, 'Enregistrer').click(), ECRIRE],
	['« Fermer »', (page) => page.locator('.saisie-retour').getByRole('button', { name: 'Fermer' }).click(), 'Reprendre ton retour à 0:00,0'],
	['« Jeter »', (page) => bouton(page, 'Jeter').click(), ECRIRE],
];
for (const [geste, fermer, attendu] of FERMETURES) {
	test(`un retour fermé par ${geste} rend le clavier au bouton qui l’ouvre`, async ({ page }) => {
		await ouvrir(page);
		await jouer(page);
		await page.keyboard.press('r');
		await page.keyboard.type('Couper');
		await fermer(page);
		await expect(bouton(page, attendu)).toBeFocused();
	});
}

test('un retour enregistré pendant qu’on clique ailleurs ne reprend pas le clavier', async ({ page }) => {
	await ouvrir(page);
	await jouer(page);
	const repondre = await retenir(page, 'ajouter_retour');
	await page.keyboard.press('r');
	await page.keyboard.type('Couper');
	await page.keyboard.press('Enter');
	await page.locator('.piste.image .piste-nom').click();
	repondre();
	await expect(bouton(page, ECRIRE)).toBeVisible();
	await expect(bouton(page, ECRIRE)).not.toBeFocused();
});

for (const touche of ['Enter', 'Escape']) {
	test(`le titre quitté par ${touche} rend le clavier à « Changer le titre »`, async ({ page }) => {
		await ouvrir(page);
		await bouton(page, 'Changer le titre').press('Enter');
		await page.getByRole('textbox', { name: 'Titre de la vidéo' }).fill('Pain maison');
		await page.keyboard.press(touche);
		await expect(bouton(page, 'Changer le titre')).toBeFocused();
	});
}

test('le titre quitté d’un clic ailleurs s’enregistre une seule fois, et ne reprend pas le clavier', async ({ page }) => {
	const { demandes } = await ouvrir(page);
	const repondre = await retenir(page, 'renommer');
	await bouton(page, 'Changer le titre').click();
	await page.getByRole('textbox', { name: 'Titre de la vidéo' }).fill('Pain maison');
	await page.keyboard.press('Enter');
	await page.locator('.piste.image .piste-nom').click();
	repondre();
	await expect(avis(page)).toContainText('Titre changé');
	expect(demandes.filter(({ type }) => type === 'renommer')).toHaveLength(1);
	await expect(bouton(page, 'Changer le titre')).toBeVisible();
	await expect(bouton(page, 'Changer le titre')).not.toBeFocused();
});

test('sans vidéo à lire, le volet dit quand écrire, garde les retours, et R ne fait rien', async ({ page }) => {
	const video = detail('vertical', { retours: RETOURS });
	video.vue.fichier = 'introuvable';
	await banc(page, { video, modifier_retour: FAIT });
	await page.goto('/#/video/v1');
	const volet = page.getByRole('tabpanel', { name: 'Retours' });
	await expect(volet).toContainText('dès que la vidéo pourra se lire');
	await expect(volet).toContainText('Couper ici.');
	await expect(bouton(page, ECRIRE)).toHaveCount(0);
	await page.keyboard.press('r');
	await expect(saisie(page)).toHaveCount(0);
	await capture(page, 'video-sans-fichier-retours');
	await sansFauteGrave(page);

	await banc(page, { video: { ...video, fiche: { ...video.fiche, retours: [] } } });
	await page.reload();
	await expect(volet).toContainText('dès que la vidéo pourra se lire');
	await expect(volet).not.toContainText('Appuie sur R');
});
