// L'écran Retours : les retours ouverts de toutes les vidéos, lus au fur et à mesure.
import { expect, test } from '@playwright/test';
import { REFUS } from './motsDuMoteur.ts';
import { banc, detail, retour } from './videoDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const video = (rang: number) => detail('vertical', { id: `v${rang}`, titre: `Vidéo ${rang}`, retours: [retour(`a${rang}`, 7, 'Raccourcir la fin.'), retour(`b${rang}`, 2, 'Le titre passe trop vite.', { par: 'ia' }), retour(`c${rang}`, 4, 'Déjà réglé.', { etat: 'fait' })] });
const VIDEOS = Array.from({ length: 30 }, (_, rang) => video(rang + 1));
const vues = VIDEOS.map(({ vue }) => vue);
const lireVideo = ({ video: id }: { video: string }) => VIDEOS.find(({ vue }) => vue.id === id);

test('les retours ouverts, lus peu à peu ; « fait » sur place ; un clic ouvre au bon instant', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await banc(page, { videos: vues, video: lireVideo, modifier_retour: { action: 'a' } });
	await page.goto('/#/retours');
	const premiere = page.getByRole('list', { name: 'Vidéos avec des retours ouverts' }).locator('> li').first();
	await expect(premiere.locator('li')).toHaveText([/Le titre passe trop vite\./, /Raccourcir la fin\./]);
	await expect(page.getByText('Déjà réglé.')).toHaveCount(0);
	expect(joue.demandes.filter(({ type }) => type === 'video').length).toBeLessThan(15);
	await capture(page, 'retours');
	await sansFauteGrave(page);
	await page.setViewportSize({ width: 640, height: 480 });
	await capture(page, 'retours-640');
	await sansFauteGrave(page);
	await premiere.getByRole('button', { name: 'Marquer comme fait' }).first().click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'modifier_retour')).toEqual([{ type: 'modifier_retour', video: 'v1', retour: 'b1', texte: null, etat: 'fait', reponse: null }]);
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
	await premiere.getByRole('link', { name: /à 0:07/ }).click();
	await page.waitForFunction(() => Math.abs((document.querySelector('video')?.currentTime ?? 0) - 7) < 0.05);
	await expect(page.locator('li[data-montre]')).toContainText('Raccourcir la fin.');
	await expect(page).toHaveURL(/video\/v1\?onglet=retours$/);
	expect(erreurs).toEqual([]);
});

test('« fait » au clavier : la ligne part, le clavier passe à la suivante, puis à la page', async ({ page }) => {
	const videos = [1, 2].map((rang) => detail('vertical', {
		id: `v${rang}`, titre: `Vidéo ${rang}`,
		retours: [retour(`a${rang}`, 2, `Premier de ${rang}.`), retour(`b${rang}`, 7, `Second de ${rang}.`)].slice(0, 3 - rang),
	}));
	const joue = await banc(page, {
		videos: () => videos.map(({ vue }) => vue), video: ({ video: id }: { video: string }) => videos.find(({ vue }) => vue.id === id),
		modifier_retour: ({ video: id, retour: lequel }: { video: string; retour: string }) => {
			const { vue, fiche } = videos.find((une) => une.vue.id === id)!;
			fiche.retours.find((un) => un.id === lequel)!.etat = 'fait';
			vue.retours_ouverts -= 1;
			return { action: 'a' };
		},
	});
	await page.goto('/#/retours');
	const faits = page.getByRole('button', { name: 'Marquer comme fait' });
	const ligne = (texte: string) => page.locator('.ses-retours li').filter({ hasText: texte });
	await expect(faits).toHaveCount(3);
	await faits.first().focus();
	for (const [parti, video, suivant] of [['Premier de 1.', 'v1', 'Second de 1.'], ['Second de 1.', 'v1', 'Premier de 2.']]) {
		await page.keyboard.press('Enter');
		await expect(page.locator('.avis')).toBeVisible();
		await joue.annoncer({ type: 'videos', videos: [video] });
		await expect(ligne(parti)).toHaveCount(0);
		await expect(ligne(suivant).getByRole('button', { name: 'Marquer comme fait' })).toBeFocused();
	}
	await page.keyboard.press('Enter');
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'modifier_retour').length).toBe(3);
	await joue.annoncer({ type: 'videos', videos: ['v2'] });
	await expect(faits).toHaveCount(0);
	await expect(page.getByRole('main')).toBeFocused();
});

test('aucun retour ouvert, puis en panne', async ({ page }) => {
	await banc(page, { videos: [] });
	await page.goto('/#/retours');
	await expect(page.getByText(/Aucun retour ouvert/)).toBeVisible();
	await capture(page, 'retours-vide');
	await sansFauteGrave(page);
	await banc(page, {}, { videos: REFUS.rate });
	await page.reload();
	await expect(page.getByRole('main').getByRole('button', { name: 'Réessayer' })).toBeVisible();
	await capture(page, 'retours-erreur');
});
