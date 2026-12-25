// « Programmées » et l'accueil : ce qui sort bientôt, ce dont l'heure est passée, ce qui est sorti.
import { expect, test, type Page } from '@playwright/test';
import { video } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture } from './regard.ts';
import { MOIS, banc, enLigne, prevue } from './sortiesDonnees.ts';
import { bouton } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const rubrique = (page: Page) => page.getByRole('navigation', { name: 'Rubriques' }).getByRole('link', { name: /^Programmées/ });
const groupe = (page: Page, name: string) => page.getByRole('main').getByRole('list', { name, exact: true });

test('la plus proche d’abord ; une vidéo toute en ligne n’y est pas ; Entrée ouvre ses sorties', async ({ page }) => {
	await banc(page, [
		video(1, { sorties: [prevue('tiktok', '2026-07-01T10:00:00Z')] }), video(2, { sorties: [enLigne('tiktok', '2026-06-01T10:00:00Z')] }), video(3, { sorties: [prevue('tiktok', '2026-06-18T10:00:00Z')] }),
		video(4, { sorties: [enLigne('tiktok', '2026-06-10T10:00:00Z'), prevue('youtube', '2026-06-20T10:00:00Z')] }), video(5),
	], { adresse: 'videos/programmees' });
	const lignes = page.getByRole('main').getByRole('option');
	await expect(lignes).toHaveText([/^Ranger son atelier/, /^Une balade au lac/, /^Le pain sans pétrir/]);
	// Seule la sortie à venir est dite : l'autre réseau est déjà en ligne.
	await expect(lignes.nth(1)).toContainText('YouTube');
	await expect(lignes.nth(1)).not.toContainText('TikTok');
	await expect(rubrique(page)).toHaveText('Programmées3');
	await lignes.first().focus();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/video\/v3\?onglet=sorties/);
});

test('choisies à plusieurs : « En ligne » ne se propose pas, il ne noterait aucune sortie', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'videos/programmees' });
	const lignes = page.getByRole('main').getByRole('option');
	await lignes.first().click();
	await lignes.nth(1).click({ modifiers: ['ControlOrMeta'] });
	const barre = page.getByRole('toolbar', { name: 'Actions' });
	await expect(barre.getByRole('button', { name: 'Abandonnée' })).toBeVisible();
	await expect(barre.getByRole('button', { name: 'En ligne' })).toHaveCount(0);
	await page.getByRole('link', { name: /^Toutes/ }).click();
	await lignes.first().click();
	await lignes.nth(1).click({ modifiers: ['ControlOrMeta'] });
	await expect(barre.getByRole('button', { name: 'En ligne' })).toBeVisible();
});

test('sans sortie prévue : pas de nombre dans la barre, et l’écran dit quoi faire', async ({ page }) => {
	await banc(page, [video(1)], { adresse: 'videos/programmees' });
	await expect(page.getByText('Aucune sortie prévue.')).toBeVisible();
	await expect(rubrique(page)).toHaveText('Programmées');
	await capture(page, 'programmees-vide');
});

test('accueil : l’heure passée se règle sur place, puis la question s’en va', async ({ page }) => {
	const { demandes } = await banc(page, MOIS, { adresse: 'accueil' });
	const question = groupe(page, 'Est-elle en ligne ?');
	await expect(question.getByRole('listitem')).toHaveCount(1);
	await expect(groupe(page, 'Dans les sept jours').getByRole('listitem')).toHaveText([/^Le pain sans pétrir/, /^Une balade au lac/, /^Réparer une lampe ancienne/]);
	await expect(groupe(page, 'Dernières sorties').getByRole('listitem').first()).toContainText('Ranger son atelier');
	await question.getByRole('button', { name: /^Oui, elle est en ligne/ }).click();
	await page.getByRole('dialog').getByRole('textbox', { name: /^Lien sur TikTok/ }).fill('https://exemple.test/v2');
	await bouton(page, 'Noter').click();
	await expect(question).toHaveCount(0);
	await expect(groupe(page, 'Dernières sorties').getByRole('listitem').first()).toContainText('Trois nœuds');
	expect(demandes.filter(({ type }) => type === 'constater')).toEqual([{ type: 'constater', video: 'v2', le: '2026-06-17T07:00:00Z', liens: { tiktok: 'https://exemple.test/v2' } }]);
});

test('accueil : ou bien elle se déplace, et rejoint les sept jours', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'accueil' });
	await groupe(page, 'Est-elle en ligne ?').getByRole('button', { name: /^Déplacer/ }).click();
	const jour = page.getByRole('dialog').getByRole('textbox', { name: /^Jour/ });
	await jour.fill('18 juin');
	await jour.press('Enter');
	await expect(groupe(page, 'Est-elle en ligne ?')).toHaveCount(0);
	await expect(groupe(page, 'Dans les sept jours').getByRole('listitem').nth(1)).toContainText('demain à 9 h 00');
});

test('accueil : refusée, la question reste', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'accueil', refus: { constater: REFUS.disquePlein } });
	await bouton(page, 'Oui, elle est en ligne : Trois nœuds à connaître').click();
	await bouton(page, 'Noter').click();
	await expect(page.getByText(REFUS.disquePlein.message).last()).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(groupe(page, 'Est-elle en ligne ?').getByRole('listitem')).toHaveCount(1);
});

test('accueil sans aucune sortie : aucun groupe vide', async ({ page }) => {
	await banc(page, [video(1)], { adresse: 'accueil' });
	await expect(page.getByRole('main')).toContainText('Le pain sans pétrir');
	for (const nom of ['Est-elle en ligne ?', 'Dans les sept jours', 'Dernières sorties']) await expect(page.getByText(nom)).toHaveCount(0);
});
