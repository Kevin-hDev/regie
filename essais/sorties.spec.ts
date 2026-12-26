// L'onglet « Sorties » d'une vidéo : planifier, déplacer, retirer, dire qu'elle est en ligne, corriger, classer.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { video } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { MOIS, banc, prevue } from './sortiesDonnees.ts';
import { bouton, type Banc } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const ligne = (page: Page, reseau: string) => page.locator(`[data-reseau="${reseau}"]`);
const envoyees = ({ demandes }: Banc, type: string) => demandes.filter((une) => une.type === type);
const saisie = (page: Page, nom: string) => page.getByRole('dialog').getByRole('textbox', { name: new RegExp(`^${nom}`) });
const ouvrir = (page: Page, id: string, options: Parameters<typeof banc>[2] = {}, videos = MOIS) => banc(page, videos, { adresse: `video/${id}?onglet=sorties`, ...options });

test('planifier une vidéo sans sortie : ce qui manque se dit, puis chaque réseau du compte a sa date', async ({ page }) => {
	const joue = await ouvrir(page, 'v21');
	await expect(page.getByText('Régie ne publie rien elle-même')).toBeVisible();
	await expect(ligne(page, 'tiktok').locator('svg.logo[data-de="tiktok"]')).toBeVisible();
	await capture(page, 'sorties-aucune');
	await bouton(page, 'Planifier la sortie').click();
	await bouton(page, 'Mettre au calendrier').click();
	await expect(page.getByText('Choisis un jour, ou écris-le')).toBeVisible();
	await saisie(page, 'Jour').fill('31 février');
	await bouton(page, 'Mettre au calendrier').click();
	await expect(page.getByText("Cette date n'existe pas")).toBeVisible();
	await expect(page.getByText('Écris une heure de 0:00 à 23:59')).toBeVisible();
	await capture(page, 'sorties-planifier-faux');
	expect(envoyees(joue, 'planifier')).toEqual([]);
	await saisie(page, 'Jour').fill('25 décembre');
	await saisie(page, 'Heure').fill('17:30');
	await expect(saisie(page, 'Jour')).toHaveValue('ven. 25 décembre 2026');
	await bouton(page, 'Mettre au calendrier').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	for (const reseau of ['tiktok', 'instagram', 'youtube']) await expect(ligne(page, reseau)).toContainText('Prévue ven. 25 déc. à 17 h 30');
	await expect(ligne(page, 'linkedin')).not.toContainText('Prévue');
	// En hiver, Paris a une heure d'avance.
	expect(envoyees(joue, 'planifier')).toEqual([{ type: 'planifier', video: 'v21', reseaux: ['tiktok', 'instagram', 'youtube'], le: '2026-12-25T16:30:00Z' }]);
});

test('une heure que le passage à l’heure d’été saute est refusée', async ({ page }) => {
	const joue = await ouvrir(page, 'v1', { maintenant: '2026-03-25T11:00:00Z' }, [video(1)]);
	await bouton(page, 'Planifier la sortie').click();
	await saisie(page, 'Jour').fill('29 mars');
	await saisie(page, 'Heure').fill('2h30');
	await bouton(page, 'Mettre au calendrier').click();
	await expect(page.getByText("Cette heure n'existe pas ce jour-là")).toBeVisible();
	expect(envoyees(joue, 'planifier')).toEqual([]);
	await saisie(page, 'Heure').fill('3h30');
	await bouton(page, 'Mettre au calendrier').click();
	await expect(ligne(page, 'tiktok')).toContainText('dim. 29 mars à 3 h 30');
	expect(envoyees(joue, 'planifier')).toMatchObject([{ le: '2026-03-29T01:30:00Z' }]);
});

test('l’heure passée : Régie demande, le lien faux est refusé, puis la vidéo se classe', async ({ page }) => {
	const joue = await ouvrir(page, 'v2');
	await expect(ligne(page, 'tiktok')).toContainText('Est-elle en ligne ?');
	await expect(ligne(page, 'tiktok')).not.toContainText('En ligne depuis');
	await bouton(page, 'Oui, elle est en ligne : TikTok').click();
	await expect(saisie(page, 'Heure')).toHaveValue(/^9\s*h\s*00$/);
	await saisie(page, 'Lien sur TikTok').fill('exemple.test/v2');
	await bouton(page, 'Noter').click();
	await expect(page.getByText('Ce lien ne commence pas par https://')).toBeVisible();
	await capture(page, 'sorties-en-ligne-faux');
	await sansFauteGrave(page);
	expect(envoyees(joue, 'constater')).toEqual([]);
	await saisie(page, 'Lien sur TikTok').fill(' https://exemple.test/v2 ');
	await page.keyboard.press('Enter');
	await expect(ligne(page, 'tiktok')).toContainText("En ligne depuis aujourd'hui à 9 h 00");
	expect(envoyees(joue, 'constater')).toEqual([{ type: 'constater', video: 'v2', le: '2026-06-17T07:00:00Z', liens: { tiktok: 'https://exemple.test/v2' } }]);
	await expect(page.getByText('Tout ce qui était prévu est en ligne.')).toBeVisible();
	await capture(page, 'sorties-a-classer');
	await bouton(page, 'Classer en ligne').click();
	await expect(page.getByText('Tout ce qui était prévu est en ligne.')).toHaveCount(0);
	expect(envoyees(joue, 'classer')).toEqual([{ type: 'classer', videos: ['v2'], etape: { type: 'publiee' } }]);
});

test('en ligne sur deux réseaux d’un coup : une seule demande, un seul « Annuler »', async ({ page }) => {
	const joue = await ouvrir(page, 'v1');
	await bouton(page, 'Elle est en ligne : TikTok').click();
	const feuille = page.getByRole('dialog');
	await expect(feuille.getByRole('switch', { name: 'TikTok' })).toBeChecked();
	await expect(feuille.getByRole('switch', { name: 'YouTube' })).not.toBeChecked();
	await feuille.getByRole('switch', { name: 'Instagram' }).click();
	// Prévue plus tard : l'heure proposée est celle de maintenant, pas l'heure prévue.
	await expect(saisie(page, 'Heure')).toHaveValue(/^12\s*h\s*00$/);
	await capture(page, 'sorties-en-ligne');
	await sansFauteGrave(page);
	await bouton(page, 'Noter').click();
	await expect(ligne(page, 'instagram')).toContainText('En ligne depuis');
	await expect(ligne(page, 'instagram')).toContainText("Elle était prévue aujourd'hui à 17 h 30.");
	await expect(ligne(page, 'youtube')).toContainText('Prévue');
	await expect(page.getByText('Tout ce qui était prévu est en ligne.')).toHaveCount(0);
	expect(envoyees(joue, 'constater')).toEqual([{ type: 'constater', video: 'v1', le: '2026-06-17T10:00:00Z', liens: { tiktok: '', instagram: '' } }]);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => envoyees(joue, 'annuler').length).toBe(1);
});

test('une heure à venir ne peut pas être « en ligne »', async ({ page }) => {
	const joue = await ouvrir(page, 'v21');
	await bouton(page, 'Déjà en ligne : TikTok').click();
	await saisie(page, 'Sortie le').fill('18 juin');
	await bouton(page, 'Noter').click();
	await expect(page.getByText("Cette heure n'est pas encore passée.")).toBeVisible();
	expect(envoyees(joue, 'constater')).toEqual([]);
});

test('corriger : le lien se copie, la sortie se dédit', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const joue = await ouvrir(page, 'v3');
	await expect(ligne(page, 'tiktok')).toContainText('https://exemple.test/v3');
	await capture(page, 'sorties-faites');
	await ligne(page, 'tiktok').getByRole('button', { name: /^Copier le lien/ }).click();
	expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('https://exemple.test/v3');
	await bouton(page, 'Corriger : TikTok').click();
	await expect(page.getByRole('dialog', { name: 'Corriger la sortie sur TikTok' })).toBeVisible();
	await capture(page, 'sorties-corriger');
	await bouton(page, "Elle n'est pas en ligne").click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(ligne(page, 'tiktok')).not.toContainText('En ligne');
	expect(envoyees(joue, 'constater')).toEqual([{ type: 'constater', video: 'v3', le: null, liens: { tiktok: '' } }]);
});

test('déplacer un seul réseau, puis le retirer au clavier : le clavier reste sur sa ligne', async ({ page }) => {
	const joue = await ouvrir(page, 'v1');
	await bouton(page, 'Déplacer : Instagram').click();
	await expect(saisie(page, 'Jour')).toHaveValue('mer. 17 juin 2026');
	await saisie(page, 'Jour').fill('20/6');
	await bouton(page, 'Déplacer').click();
	await expect(ligne(page, 'instagram')).toContainText('Prévue sam. 20 juin à 17 h 30');
	await expect(ligne(page, 'tiktok')).toContainText("Prévue aujourd'hui à 17 h 30");
	await bouton(page, 'Retirer du calendrier : Instagram').press('Enter');
	await expect(bouton(page, 'Planifier : Instagram')).toBeVisible();
	await expect(ligne(page, 'instagram')).toBeFocused();
	expect(envoyees(joue, 'planifier')).toEqual([
		{ type: 'planifier', video: 'v1', reseaux: ['instagram'], le: '2026-06-20T15:30:00Z' }, { type: 'planifier', video: 'v1', reseaux: ['instagram'], le: null },
	]);
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('Régie refuse : la feuille reste ouverte, avec tout ce qui est écrit', async ({ page }) => {
	await ouvrir(page, 'v2', { refus: { constater: REFUS.disquePlein } });
	await bouton(page, 'Oui, elle est en ligne : TikTok').click();
	await saisie(page, 'Lien sur TikTok').fill('https://exemple.test/v2');
	await bouton(page, 'Noter').click();
	await expect(page.getByText(REFUS.disquePlein.message).last()).toBeVisible();
	await capture(page, 'sorties-refus');
	await expect(saisie(page, 'Lien sur TikTok')).toHaveValue('https://exemple.test/v2');
	await expect(ligne(page, 'tiktok')).toContainText('Est-elle en ligne ?');
});

test('Régie tarde : rien ne se dit avant sa réponse, et Échap ne ferme pas la feuille', async ({ page }) => {
	const joue = await ouvrir(page, 'v21');
	await bouton(page, 'Planifier la sortie').click();
	await saisie(page, 'Jour').fill('25 juin');
	await saisie(page, 'Heure').fill('9h');
	const lacher = await retenir(page, 'planifier');
	await page.keyboard.press('Enter');
	await expect(bouton(page, 'Mettre au calendrier')).toHaveAttribute('aria-busy', 'true');
	await page.keyboard.press('Enter');
	await page.keyboard.press('Escape');
	await expect(page.getByRole('dialog')).toBeVisible();
	await expect(ligne(page, 'tiktok')).not.toContainText('Prévue');
	lacher();
	await expect(ligne(page, 'tiktok')).toContainText('Prévue jeu. 25 juin à 9 h 00');
	expect(envoyees(joue, 'planifier')).toHaveLength(1);
});

test('le choix du jour se fait au clavier, dans son calendrier', async ({ page }) => {
	await ouvrir(page, 'v21');
	await bouton(page, 'Planifier la sortie').click();
	await saisie(page, 'Jour').fill('17 juin');
	await page.keyboard.press('Tab');
	await expect(bouton(page, 'Choisir dans un calendrier')).toBeFocused();
	await page.keyboard.press('Enter');
	const calendrier = page.locator('.choix-jour');
	await expect(calendrier).toBeVisible();
	await expect(calendrier.locator('[aria-pressed="true"]')).toBeFocused();
	await capture(page, 'choix-jour');
	await sansFauteGrave(page);
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('Enter');
	await expect(calendrier).toBeHidden();
	await expect(saisie(page, 'Jour')).toHaveValue('jeu. 25 juin 2026');
	await expect(bouton(page, 'Choisir dans un calendrier')).toBeFocused();
});

test('un titre très long et l’onglet étroit : rien ne sort du volet', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await ouvrir(page, 'v5');
	await expect(ligne(page, 'tiktok')).toContainText('mar. 23 juin à 0 h 00');
	await bouton(page, 'Déplacer : TikTok').click();
	const feuille = page.getByRole('dialog');
	await expect(saisie(page, 'Heure')).toHaveValue(/^0\s*h\s*00$/);
	await capture(page, 'sorties-titre-long');
	expect(await feuille.evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
	expect(await page.locator('.volet-sorties').evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
});

test('une vidéo classée garde ses sorties prévues, et l’onglet s’ouvre depuis le menu', async ({ page }) => {
	await ouvrir(page, 'v1', { adresse: 'video/v1' }, [video(1, { etape: { type: 'publiee' }, sorties: [prevue('tiktok', '2026-06-20T15:30:00Z')] })]);
	await bouton(page, 'Autres volets').click();
	await page.getByRole('menuitemradio', { name: 'Sorties' }).click();
	await expect(page).toHaveURL(/onglet=sorties/);
	await expect(ligne(page, 'tiktok')).toContainText('Prévue sam. 20 juin');
});
