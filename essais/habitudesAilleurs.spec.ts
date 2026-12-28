// Ce que les habitudes changent hors des Réglages : l'heure proposée, la langue écoutée, la semaine et l'heure écrites.
import { expect, test } from './page.ts';
import { PREFERENCES, VUES } from './bancJoue.ts';
import { ecoutee, volet } from './parolesDonnees.ts';
import { COMPTE, MOIS, banc } from './sortiesDonnees.ts';
import { bouton } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const avec = (preferences: Partial<typeof PREFERENCES>) => ({ preferences: () => ({ ...VUES, preferences: { ...PREFERENCES, ...preferences } }) });
const champ = (page: import('./page.ts').Page, nom: string) => page.getByRole('dialog').getByRole('textbox', { name: new RegExp(`^${nom}`) });

test('planifier propose l’heure habituelle du compte, jamais sur une heure tapée ni sur une sortie prévue', async ({ page }) => {
	const comptes = [{ ...COMPTE, heure: '18:30' }];
	const joue = await banc(page, MOIS, { comptes, adresse: 'video/v21?onglet=sorties' });
	await bouton(page, 'Planifier la sortie').click();
	await expect(champ(page, 'Heure')).toHaveValue(/^18\sh\s30$/);
	await champ(page, 'Heure').fill('');
	await champ(page, 'Jour').fill('25 décembre');
	await expect(champ(page, 'Heure')).toHaveValue('');
	await champ(page, 'Heure').fill('9h15');
	await champ(page, 'Jour').fill('26 décembre');
	await bouton(page, 'Mettre au calendrier').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	expect(joue.demandes.filter(({ type }) => type === 'planifier')).toMatchObject([{ le: '2026-12-26T08:15:00Z' }]);
	await page.goto('/#/video/v1?onglet=sorties');
	await page.getByRole('button', { name: /^Déplacer/ }).first().click();
	await expect(champ(page, 'Heure')).toHaveValue(/^17\sh\s30$/);
});

test('un compte sans heure : le champ reste vide', async ({ page }) => {
	await banc(page, MOIS, { adresse: 'video/v21?onglet=sorties' });
	await bouton(page, 'Planifier la sortie').click();
	await expect(page.getByRole('dialog').getByRole('switch', { name: 'TikTok' })).toBeVisible();
	await expect(champ(page, 'Heure')).toHaveValue('');
});

test('la semaine commence le dimanche au calendrier, et l’heure se lit sur 12 heures', async ({ page }) => {
	await banc(page, MOIS, { autres: () => avec({ premier_jour: 'dimanche', format_heure: 'h12' }) });
	await expect(page.locator('section[data-cible]').first()).toHaveAttribute('data-cible', '2026-05-31');
	await expect(page.locator('section[data-cible="2026-06-17"]')).toContainText('5:30 PM');
	await page.locator('section[data-cible="2026-06-17"] [data-jour]').focus();
	await page.keyboard.press('Home');
	await expect(page.locator('section[data-cible="2026-06-14"] [data-jour]')).toBeFocused();
	await page.keyboard.press('End');
	await expect(page.locator('section[data-cible="2026-06-20"] [data-jour]')).toBeFocused();
});

test('écouter part de la langue parlée d’habitude, et le choix du moment l’emporte', async ({ page }) => {
	const joue = await ecoutee(page, { paroles: { ecoute: null }, reponses: avec({ langue_parlee: 'it' }) });
	const langue = volet(page).getByRole('button', { name: /^Langue parlée/ });
	await expect(langue).toContainText('Italien');
	await langue.click();
	await page.getByRole('menuitemradio', { name: 'Reconnue toute seule' }).click();
	await expect(langue).toContainText('Reconnue toute seule');
	await bouton(page, 'Écouter la vidéo').click();
	await expect.poll(() => joue.envois('ecouter')).toEqual([{ type: 'ecouter', video: 'v1', langue: null }]);
});

test('écouter sans rien toucher envoie la langue d’habitude', async ({ page }) => {
	const joue = await ecoutee(page, { paroles: { ecoute: null }, reponses: avec({ langue_parlee: 'it' }) });
	await expect(volet(page).getByRole('button', { name: /^Langue parlée/ })).toContainText('Italien');
	await bouton(page, 'Écouter la vidéo').click();
	await expect.poll(() => joue.envois('ecouter')).toEqual([{ type: 'ecouter', video: 'v1', langue: 'it' }]);
});
