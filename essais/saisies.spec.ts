// Ce qu'on écrit sur l'écran d'une vidéo, un retour ou le titre : rien ne se perd, et le clavier revient d'où il venait.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { FAIT, banc, bouton, detail, jouer, ouvrir, retour } from './videoDonnees.ts';

const RETOURS = [retour('r1', 3, 'Couper ici.'), retour('r2', 8, 'Le son baisse.')];
const DISQUE_PLEIN = { code: 'interne', message: 'Le disque est plein.', reessayable: false } as const;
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

test('une réponse refusée reste à l’écran avec ce qu’on a écrit, dit pourquoi, et se renvoie', async ({ page }) => {
	const refus: Parameters<typeof banc>[2] = { modifier_retour: DISQUE_PLEIN };
	const { demandes } = await banc(page, { video: detail('vertical', { retours: RETOURS }), modifier_retour: FAIT }, refus);
	const repondre = await retenir(page, 'modifier_retour');
	await page.goto('/#/video/v1?onglet=retours');
	await page.getByRole('button', { name: 'Actions sur ce retour' }).first().click();
	await page.getByRole('menuitem', { name: 'Fait, avec une réponse…' }).click();
	const reponse = page.getByRole('textbox', { name: 'Réponse' });
	const valider = page.getByRole('dialog').getByRole('button', { name: 'Marquer comme fait' });
	await reponse.fill('Coupé deux images plus tôt.');
	await valider.click();
	// Tant que Régie n'a pas répondu, rien ne ferme la fenêtre : un refus doit y retrouver le texte.
	await page.keyboard.press('Escape');
	await expect(reponse).toHaveValue('Coupé deux images plus tôt.');
	repondre();
	await expect(page.getByRole('dialog')).toContainText('Le disque est plein.');
	await expect(reponse).toHaveValue('Coupé deux images plus tôt.');
	await page.mouse.move(0, 0);
	await capture(page, 'video-reponse-refusee');
	await sansFauteGrave(page);

	delete refus.modifier_retour;
	await valider.click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(avis(page)).toContainText('Retour marqué comme fait');
	expect(demandes.filter(({ type }) => type === 'modifier_retour').at(-1)).toMatchObject({ retour: 'r1', etat: 'fait', reponse: 'Coupé deux images plus tôt.' });
});

test('tant qu’un avis propose « Annuler », Ctrl+Z annule ce qu’il dit, et rien d’autre', async ({ page }) => {
	const joue = await banc(page, { video: detail('vertical', { retours: RETOURS }), modifier_retour: FAIT, annuler: { quoi: 'Vidéo classée « Publiée »' }, historique: [{ id: 'a0', le: '2026-03-04T10:20:00Z', quoi: 'Vidéo classée « Publiée »', video: 'v1', par: 'utilisateur', annulable: true, annulee: false }] });
	const annulees = () => joue.demandes.filter(({ type }) => type === 'annuler');
	await page.goto('/#/video/v1?onglet=retours');
	await jouer(page);
	await page.keyboard.press('r');
	await page.keyboard.type('Mon texte');
	await bouton(page, 'Jeter').click();
	await expect(avis(page)).toContainText('Texte effacé');
	await page.keyboard.press('ControlOrMeta+z');
	await expect(saisie(page)).toHaveValue('Mon texte');
	expect(annulees()).toEqual([]);

	await page.keyboard.press('Escape');
	await bouton(page, 'Marquer comme fait').first().click();
	await expect(avis(page)).toContainText('Retour marqué comme fait');
	await page.keyboard.press('ControlOrMeta+z');
	await expect.poll(annulees).toEqual([{ type: 'annuler', action: 'a1' }]);
	// L'avis suivant n'a rien à annuler : la touche reprend la dernière action de cette vidéo.
	await expect(avis(page)).toContainText('Vidéo classée');
	await page.keyboard.press('ControlOrMeta+z');
	await expect.poll(annulees).toEqual([{ type: 'annuler', action: 'a1' }, { type: 'annuler', action: 'a0' }]);
});

for (const nom of ['Annuler', 'Fermer']) {
	test(`« ${nom} » d’un avis au clavier rend le clavier à qui l’avait, sinon à l’écran`, async ({ page }) => {
		await banc(page, { video: detail('vertical', { retours: RETOURS }), modifier_retour: FAIT, annuler: { quoi: 'Retour marqué comme fait' } });
		await page.goto('/#/video/v1?onglet=retours');
		const menu = page.getByRole('button', { name: 'Actions sur ce retour' }).first();
		for (const [avant, apres] of [[() => menu.focus(), menu], [() => menu.blur(), page.getByRole('main')]] as const) {
			await bouton(page, 'Marquer comme fait').first().click();
			const geste = avis(page).getByRole('button', { name: nom });
			await expect(geste).toBeVisible();
			await avant();
			await geste.press('Enter');
			await expect(geste).toHaveCount(0);
			await expect(apres).toBeFocused();
		}
	});
}

test('un avis qui s’efface tout seul avec le clavier dedans le rend aussi', async ({ page }) => {
	await page.clock.install();
	await banc(page, { video: detail('vertical', { retours: RETOURS }), modifier_retour: FAIT });
	await page.goto('/#/video/v1?onglet=retours');
	const menu = page.getByRole('button', { name: 'Actions sur ce retour' }).first();
	await bouton(page, 'Marquer comme fait').first().click();
	await menu.focus();
	await avis(page).getByRole('button', { name: 'Fermer' }).focus();
	// La souris passe sur l'avis puis s'en va : le délai repart.
	await avis(page).hover();
	await page.mouse.move(0, 0);
	await page.clock.runFor(11_000);
	await expect(avis(page)).toHaveCount(0);
	await expect(menu).toBeFocused();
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

test('pendant l’envoi d’un retour, le champ ne prend plus rien : rien ne s’y écrit pour disparaître', async ({ page }) => {
	await ouvrir(page);
	await jouer(page);
	const repondre = await retenir(page, 'ajouter_retour');
	await page.keyboard.press('r');
	await page.keyboard.type('Couper');
	await page.keyboard.press('Enter');
	await page.keyboard.type(' la fin');
	await expect(saisie(page)).toHaveValue('Couper');
	repondre();
	await expect(bouton(page, ECRIRE)).toBeFocused();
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
	await page.goto('/#/video/v1?onglet=retours');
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
