// L'historique d'une vidéo : le sien seulement, y revenir, annuler et rétablir au clavier sans gêner un champ.
import { expect, test, type Page } from '@playwright/test';
import type { ActionPassee } from '../ecrans/plateforme/contrat/ActionPassee.ts';
import { montage } from './montageDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, detail, jouer } from './videoDonnees.ts';

const passee = (id: string, quoi: string, suite: Partial<ActionPassee> = {}): ActionPassee => ({ id, le: '2026-03-04T10:20:00Z', quoi, video: 'v1', par: 'utilisateur', annulable: false, annulee: false, ...suite });
const DEUX = {
	v1: [passee('a3', 'Volume −14 dB → −18 dB', { annulable: true }), passee('a2', 'Morceau déplacé'), passee('a1', 'Morceau ajouté')],
	v2: [passee('b1', 'Légende TikTok changée', { video: 'v2', annulable: true, par: 'ia' })],
};
const feuille = (page: Page) => page.getByRole('dialog', { name: 'Historique de la vidéo' });
const avis = (page: Page) => page.locator('.avis');

async function ouvrir(page: Page, historiques: Record<string, ActionPassee[]> = structuredClone(DEUX), refus = {}) {
	const deux = detail('vertical', { id: 'v2', titre: 'Confiture de figues' });
	const lue = (action: { action: string | null }) => Object.values(historiques).flat().find(({ id }) => id === action.action);
	const joue = await montage(page, {
		refus,
		reponses: {
			video: ({ video }: { video: string }) => (video === 'v2' ? deux : joue.etat),
			historique: ({ video }: { video: string }) => historiques[video],
			revenir_a: { action: null },
			annuler: (action: { action: string }) => { const une = lue(action)!; une.annulee = true; return une; },
			retablir: (action: { action: string }) => { const une = lue(action)!; une.annulee = false; return une; },
		},
	});
	await jouer(page);
	return { ...joue, historiques, faits: () => joue.demandes.filter(({ type }) => ['annuler', 'retablir', 'revenir_a'].includes(type)) };
}

test('chaque vidéo montre le sien ; revenir à un moment, puis tout au début', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { faits } = await ouvrir(page);
	await bouton(page, 'Historique de la vidéo').click();
	await expect(feuille(page).getByRole('listitem')).toHaveCount(4);
	await expect(feuille(page).locator('[aria-current="step"]')).toContainText('Volume −14 dB → −18 dB');
	await capture(page, 'historique');
	await sansFauteGrave(page);
	await feuille(page).getByRole('button', { name: /^Revenir à ce moment : Morceau ajouté/ }).click();
	await expect(avis(page)).toContainText('La vidéo est revenue à : Morceau ajouté');
	await expect(feuille(page)).toBeHidden();
	await expect(bouton(page, 'Historique de la vidéo')).toBeFocused();
	await bouton(page, 'Historique de la vidéo').click();
	await bouton(page, 'Avant tout ça').click();
	await expect.poll(faits).toEqual([{ type: 'revenir_a', video: 'v1', action: 'a1' }, { type: 'revenir_a', video: 'v1', action: null }]);

	await page.goto('/#/video/v2?onglet=musique');
	await expect(page.getByRole('heading', { name: 'Confiture de figues' })).toBeVisible();
	await bouton(page, 'Historique de la vidéo').click();
	await expect(feuille(page)).toContainText('Légende TikTok changée');
	await expect(feuille(page)).not.toContainText('Volume −14 dB → −18 dB');
	expect(erreurs).toEqual([]);
});

test('annuler, rétablir : la touche et les boutons visent cette vidéo ; dans un champ, le champ', async ({ page }) => {
	const { faits, historiques } = await ouvrir(page);
	historiques.v2[0].le = '2026-03-04T11:00:00Z';
	await page.locator('body').press('ControlOrMeta+z');
	await expect(avis(page)).toContainText('Volume −14 dB → −18 dB');
	await expect.poll(faits).toEqual([{ type: 'annuler', action: 'a3' }]);
	await page.locator('body').press('ControlOrMeta+Shift+z');
	await expect(avis(page)).toContainText('Rétabli : Volume −14 dB → −18 dB');
	await bouton(page, 'Annuler').first().click();
	await expect.poll(() => faits().length).toBe(3);
	await bouton(page, 'Rétablir').click();
	await expect.poll(faits).toEqual([{ type: 'annuler', action: 'a3' }, { type: 'retablir', action: 'a3' }, { type: 'annuler', action: 'a3' }, { type: 'retablir', action: 'a3' }]);

	const champ = page.getByRole('textbox', { name: 'Rechercher un morceau' });
	await champ.pressSequentially('pluie');
	await champ.press('ControlOrMeta+z');
	await expect(champ).not.toHaveValue('pluie');
	expect(faits()).toHaveLength(4);
});

test('rien à annuler, une action qui ne s’annule plus, un refus du moteur : l’écran le dit', async ({ page }) => {
	const refus = { revenir_a: REFUS.changeAilleurs };
	const historiques = { v1: [passee('a2', 'Titre changé'), passee('a1', 'Morceau ajouté')], v2: [] };
	const { faits } = await ouvrir(page, historiques, refus);
	await page.locator('body').press('ControlOrMeta+z');
	await expect(avis(page)).toContainText('Rien à annuler dans cette vidéo.');
	await bouton(page, 'Historique de la vidéo').click();
	await expect(feuille(page)).toContainText("Ne s'annule plus : la même chose a encore changé depuis.");
	await feuille(page).getByRole('button', { name: /Morceau ajouté/ }).click({ force: true });
	await expect(feuille(page).getByRole('alert')).toContainText("Ne s'annule plus");
	expect(faits()).toEqual([]);
	historiques.v1[0].annulable = true;
	await page.reload();
	await jouer(page);
	await bouton(page, 'Historique de la vidéo').click();
	await feuille(page).getByRole('button', { name: /Morceau ajouté/ }).click();
	await expect(feuille(page).getByRole('alert')).toContainText(REFUS.changeAilleurs.message);
});
