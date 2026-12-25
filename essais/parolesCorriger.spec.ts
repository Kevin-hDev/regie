// Corriger une phrase sur place : rien de tapé ne se perd. Avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import type { CodeErreur } from '../ecrans/plateforme/contrat/CodeErreur.ts';
import { retenir } from './bancJoue.ts';
import { REFUS } from './motsDuMoteur.ts';
import { PHRASES, REFUS_PAROLES, ecoute, ecoutee, lignes, longues, phrase } from './parolesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer, lecture } from './videoDonnees.ts';

const saisie = (page: Page) => page.getByRole('textbox', { name: 'Ce qui est dit ici' });
const avis = (page: Page) => page.locator('.avis');
const versParoles = async (page: Page) => {
	await bouton(page, 'Autres volets').click();
	await page.getByRole('menuitemradio', { name: 'Paroles' }).click();
};
const PREMIERE = 'Ce pain, on ne le pétrit jamais.';
type Refus = { corriger_phrase?: { code: CodeErreur; message: string; reessayable: boolean } };

test('au clavier : corriger, Entrée enregistre, la phrase se reconnaît, et Annuler est proposé', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { envois } = await ecoutee(page);
	await jouer(page);
	await bouton(page, 'Corriger la phrase de 0:00').focus();
	await page.keyboard.press('Enter');
	await expect(saisie(page)).toBeFocused();
	await expect(saisie(page)).toHaveValue(PREMIERE);
	await page.keyboard.type('  Vraiment\tjamais. ');
	expect((await lecture(page)).arretee).toBe(true);
	await capture(page, 'paroles-corriger');
	await sansFauteGrave(page);
	const lacher = await retenir(page, 'corriger_phrase');
	await page.keyboard.press('Enter');
	// Tant que rien n'est noté, la saisie reste.
	await expect(saisie(page)).toHaveAttribute('readonly', '');
	await page.keyboard.press('Escape');
	await expect(saisie(page)).toBeVisible();
	lacher();
	await expect(saisie(page)).toHaveCount(0);
	expect(envois('corriger_phrase')).toEqual([{ type: 'corriger_phrase', video: 'v1', phrase: 'p1', avant: PREMIERE, texte: `${PREMIERE} Vraiment jamais.` }]);
	await expect(lignes(page).first()).toContainText('jamais. Vraiment jamais. corrigée');
	await expect(lignes(page).nth(1)).not.toContainText('corrigée');
	await expect(bouton(page, 'Corriger la phrase de 0:00')).toBeFocused();
	await expect(avis(page)).toContainText('Phrase corrigée');
	await expect(avis(page).getByRole('button', { name: 'Annuler' })).toBeVisible();
	expect(erreurs).toEqual([]);
});

test('Échap abandonne et rend le clavier ; ce qui était tapé se reprend par l’avis', async ({ page }) => {
	const { envois } = await ecoutee(page);
	await bouton(page, 'Corriger la phrase de 0:03').click();
	await page.keyboard.press('Escape');
	await expect(bouton(page, 'Corriger la phrase de 0:03')).toBeFocused();
	await expect(avis(page)).toHaveCount(0);
	await page.keyboard.press('Enter');
	await saisie(page).fill('On mélange tout.');
	await page.keyboard.press('Escape');
	await expect(saisie(page)).toHaveCount(0);
	await expect(lignes(page).nth(1)).toContainText('On mélange la farine');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('On mélange tout.');
	await expect(saisie(page)).toBeFocused();
	expect(envois('corriger_phrase')).toEqual([]);
});

test('inchangée, la phrase se referme sans rien envoyer ; Entrée pendant un accent ne valide pas', async ({ page }) => {
	const { envois } = await ecoutee(page);
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).dispatchEvent('keydown', { key: 'Enter', isComposing: true, bubbles: true });
	await expect(saisie(page)).toBeVisible();
	await page.keyboard.press('Enter');
	await expect(saisie(page)).toHaveCount(0);
	expect(envois('corriger_phrase')).toEqual([]);
	await expect(bouton(page, 'Corriger la phrase de 0:00')).toBeFocused();
});

test('vidée, la phrase s’en va, avec Annuler, et le clavier passe à la voisine', async ({ page }) => {
	const { envois } = await ecoutee(page);
	for (const [instant, voisine] of [['0:08', '0:06'], ['0:03', '0:06']]) {
		await bouton(page, `Corriger la phrase de ${instant}`).click();
		await saisie(page).fill('   ');
		await page.keyboard.press('Enter');
		await expect(avis(page)).toContainText('Phrase retirée');
		await expect(bouton(page, `Corriger la phrase de ${instant}`)).toHaveCount(0);
		await expect(bouton(page, `Corriger la phrase de ${voisine}`)).toBeFocused();
	}
	await expect(lignes(page)).toHaveCount(2);
	expect(envois('corriger_phrase').map(({ texte }) => texte)).toEqual(['', '']);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => envois('annuler')).toEqual([{ type: 'annuler', action: 'a1' }]);
});

test('la dernière phrase retirée : le volet le dit, et le clavier y reste', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute([PHRASES[0]]) } });
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('');
	await page.keyboard.press('Enter');
	await expect(page.locator('.volet-paroles')).toContainText('Aucune parole dans cette vidéo.');
	await expect(bouton(page, 'Réécouter')).toBeFocused();
});

test('changée ailleurs : ce qui est tapé reste, le texte actuel se lit, et l’envoi suivant part de lui', async ({ page }) => {
	const refus: Refus = {};
	const { tenu, envois } = await ecoutee(page, { refus });
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('Mon texte à moi.');
	tenu.paroles = { ...tenu.paroles, ecoute: ecoute([phrase('p1', 0.5, 2.5, 'Écrit par un autre.', true), ...PHRASES.slice(1)]) };
	refus.corriger_phrase = REFUS_PAROLES.phraseChangee;
	await page.keyboard.press('Enter');
	const ligne = lignes(page).first();
	await expect(ligne).toContainText(REFUS_PAROLES.phraseChangee.message);
	await expect(ligne).toContainText('Maintenant, elle dit : « Écrit par un autre. »');
	await expect(saisie(page)).toHaveValue('Mon texte à moi.');
	await expect(saisie(page)).toBeFocused();
	await capture(page, 'paroles-change-ailleurs');
	await sansFauteGrave(page);
	delete refus.corriger_phrase;
	await page.keyboard.press('Enter');
	await expect(lignes(page).first()).toContainText('Mon texte à moi.');
	expect(envois('corriger_phrase').map(({ avant }) => avant)).toEqual([PREMIERE, 'Écrit par un autre.']);
});

test('un autre refus se dit sous la saisie, qui garde son texte', async ({ page }) => {
	await ecoutee(page, { refus: { corriger_phrase: REFUS.disquePlein } });
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('Mon texte à moi.');
	await bouton(page, 'Enregistrer').click();
	await expect(lignes(page).first()).toContainText(REFUS.disquePlein.message);
	await expect(saisie(page)).toHaveValue('Mon texte à moi.');
});

test('une correction commencée se retrouve après un autre volet, un autre écran, et l’appli fermée', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute(longues(80, 0.15)) } });
	await bouton(page, 'Corriger la phrase de 0:00').first().click();
	await saisie(page).fill('Commencé.');
	await page.getByRole('tab', { name: 'Musique' }).click();
	await versParoles(page);
	await expect(saisie(page)).toHaveValue('Commencé.');
	// Retrouvée, elle ne prend pas le clavier : personne ne l'a demandée.
	await expect(saisie(page)).not.toBeFocused();
	await page.reload();
	await expect(saisie(page)).toHaveValue('Commencé.');
	await page.locator('.volet').evaluate((zone) => { zone.scrollTop = 2000; });
	await bouton(page, 'Voir la correction commencée').click();
	await expect(saisie(page)).toBeFocused();
	await expect(saisie(page)).toBeInViewport();
	await expect(bouton(page, 'Voir la correction commencée')).toHaveCount(0);
});

test('en ouvrir une autre abandonne la première, qui se reprend par l’avis', async ({ page }) => {
	await ecoutee(page);
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('Première.');
	await bouton(page, 'Corriger la phrase de 0:06').click();
	await expect(saisie(page)).toHaveValue("Après, on verse l'eau tiède d'un coup.");
	await expect(avis(page)).toContainText('Correction abandonnée');
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('Première.');
	await expect(lignes(page).first().getByRole('textbox')).toBeFocused();
});

test('la vidéo réécoutée pendant une correction : le texte tapé reste là, à copier ou à jeter', async ({ page }) => {
	const { tenu, annoncer } = await ecoutee(page);
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('Mon texte à moi.');
	tenu.paroles = { empeche: null, ecoute: ecoute(PHRASES.map((une) => ({ ...une, id: `n${une.id}` }))) };
	await annoncer({ type: 'videos', videos: ['v1'] });
	const reste = page.getByRole('group', { name: 'ce que tu avais écrit' });
	await expect(reste).toContainText('Mon texte à moi.');
	// Même quand la nouvelle écoute n'entend plus personne.
	tenu.paroles = { empeche: null, ecoute: ecoute([]) };
	await annoncer({ type: 'videos', videos: ['v1'] });
	await expect(lignes(page)).toHaveCount(0);
	await expect(reste).toContainText('Mon texte à moi.');
	await expect(reste.getByRole('button', { name: /Copier/ })).toBeVisible();
	await capture(page, 'paroles-phrase-partie');
	await sansFauteGrave(page);
	await bouton(page, 'Jeter ce texte').click();
	await expect(reste).toHaveCount(0);
	await expect(avis(page).getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('« Annuler » après un tour sur un autre volet rend la correction abandonnée', async ({ page }) => {
	await ecoutee(page);
	await bouton(page, 'Corriger la phrase de 0:00').click();
	await saisie(page).fill('Commencé.');
	await page.keyboard.press('Escape');
	await page.getByRole('tab', { name: 'Musique' }).click();
	await versParoles(page);
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(saisie(page)).toHaveValue('Commencé.');
});

test('le volet rouvert pendant un envoi : la fin de l’envoi referme la saisie, sauf si elle a continué', async ({ page }) => {
	const { envois } = await ecoutee(page);
	for (const [instant, suite] of [['0:00', ''], ['0:03', ' Et encore.']]) {
		await bouton(page, `Corriger la phrase de ${instant}`).click();
		await saisie(page).fill('Nouveau texte.');
		const lacher = await retenir(page, 'corriger_phrase');
		await page.keyboard.press('Enter');
		await page.getByRole('tab', { name: 'Musique' }).click();
		await versParoles(page);
		await expect(saisie(page)).toHaveValue('Nouveau texte.');
		if (suite !== '') await saisie(page).fill(`Nouveau texte.${suite}`);
		const deja = envois('corriger_phrase').length;
		lacher();
		await expect.poll(() => envois('corriger_phrase').length).toBeGreaterThan(deja);
		await expect(avis(page)).toContainText('Phrase corrigée');
		if (suite === '') await expect(saisie(page)).toHaveCount(0);
		else await expect(saisie(page)).toHaveValue(`Nouveau texte.${suite}`);
	}
});
