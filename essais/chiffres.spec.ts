// L'écran Chiffres et les relevés de l'onglet « Sorties ».
import { expect, test, type Page } from '@playwright/test';
import { video } from './donneesEcrans.ts';
import { RELEVES, releve } from './ideesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { MOIS, banc, enLigne } from './sortiesDonnees.ts';
import { bouton, type Banc } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const ANCIENNE = video(22, { titre: 'Une vieille sortie', sorties: [enLigne('tiktok', '2025-11-01T10:00:00Z')] });
const VIDEOS = [...MOIS, ANCIENNE];
const releves = { ...RELEVES, v22: { tiktok: [releve('r6', '2025-11-02T10:00:00Z', 700)] } };
const ouvrir = (page: Page, adresse = 'chiffres', videos = VIDEOS) => banc(page, videos, { adresse, releves });

const points = (page: Page) => page.locator('.graphique circle.point');
const rangees = (page: Page) => page.getByRole('region', { name: 'Chiffres' }).locator('tbody tr');
const titres = async (page: Page) => (await rangees(page).locator('th').allInnerTexts()).map((texte) => texte.trim());
const choisir = async (page: Page, menu: RegExp, entree: string) => {
	await page.getByRole('button', { name: menu }).click();
	await page.getByRole('menuitemradio', { name: entree, exact: true }).click();
};
const envoyees = ({ demandes }: Banc, type: string) => demandes.filter((une) => une.type === type);
const fenetre = (page: Page) => page.getByRole('dialog');
const saisie = (page: Page, nom: string) => fenetre(page).getByRole('textbox', { name: new RegExp(`^${nom}`) });
const tiktok = (page: Page) => page.locator('[data-reseau="tiktok"]');

test('un point par valeur notée ; la mesure, le réseau et la période changent', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrir(page);
	await expect(page.getByText('Vues (nombre), TikTok')).toBeVisible();
	await expect(points(page)).toHaveCount(2);
	await expect(rangees(page)).toHaveCount(2);
	await expect(rangees(page).first()).toContainText('12 400');
	await expect(rangees(page).nth(1)).toContainText('pas noté');
	await expect(rangees(page).nth(1).getByRole('cell', { name: '0', exact: true })).toHaveCount(0);
	await choisir(page, /^Mesure/, 'Commentaires');
	await expect(points(page)).toHaveCount(1);
	await expect(page).toHaveURL(/mesure=commentaires/);
	await choisir(page, /^Mesure/, 'Vues');
	await choisir(page, /^Réseau/, 'Instagram');
	await expect(points(page)).toHaveCount(1);
	await expect(rangees(page)).toHaveCount(1);
	await choisir(page, /^Réseau/, 'TikTok');
	await page.getByRole('radio', { name: '1 an' }).click();
	await expect(points(page)).toHaveCount(3);
	await page.getByRole('radio', { name: 'Tout' }).click();
	await expect(rangees(page)).toHaveCount(3);
	await page.getByRole('radio', { name: '30 jours' }).click();
	await expect(rangees(page)).toHaveCount(2);
	await expect(page).toHaveURL(/periode=30/);
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('une adresse inconnue retombe sur les réglages par défaut', async ({ page }) => {
	await ouvrir(page, 'chiffres?periode=7&mesure=argent&reseau=x');
	await expect(page.getByRole('radio', { name: '90 jours' })).toBeChecked();
	await expect(page.getByText('Vues (nombre), TikTok')).toBeVisible();
});

test('le tableau se trie dans les deux sens, ce qui n’est pas noté toujours en dernier', async ({ page }) => {
	await ouvrir(page);
	await expect.poll(() => titres(page)).toEqual(['Ranger son atelier', 'Le potager en hiver']);
	const vues = page.getByRole('button', { name: 'Vues', exact: true });
	await vues.click();
	await expect.poll(() => titres(page)).toEqual(['Ranger son atelier', 'Le potager en hiver']);
	await vues.click();
	await expect.poll(() => titres(page)).toEqual(['Le potager en hiver', 'Ranger son atelier']);
	const temps = page.getByRole('button', { name: 'Temps', exact: true });
	await temps.click();
	await expect.poll(() => titres(page)).toEqual(['Ranger son atelier', 'Le potager en hiver']);
	await temps.click();
	await expect(page.getByRole('columnheader', { name: 'Temps' })).toHaveAttribute('aria-sort', 'ascending');
	await expect.poll(() => titres(page)).toEqual(['Ranger son atelier', 'Le potager en hiver']);
});

test('au clavier dans le graphique : d’un point à l’autre, puis la vidéo', async ({ page }) => {
	await ouvrir(page);
	const toile = page.getByRole('group', { name: /^Vues par sortie sur TikTok/ });
	const dit = page.locator('.graphique [aria-live]');
	await toile.focus();
	await page.keyboard.press('ArrowRight');
	await expect(dit).toContainText('4 300 vues, Le potager en hiver');
	await page.keyboard.press('ArrowRight');
	await expect(dit).toContainText('12 400 vues, Ranger son atelier');
	await page.keyboard.press('Home');
	await expect(dit).toContainText('4 300 vues');
	await page.keyboard.press('End');
	await expect(dit).toContainText('12 400 vues');
	await page.keyboard.press('Escape');
	await expect(dit).toBeEmpty();
	await page.keyboard.press('ArrowLeft');
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/video\/v3\?onglet=sorties$/);
});

test('aucune vidéo en ligne : une phrase à la place de l’écran', async ({ page }) => {
	await ouvrir(page, 'chiffres', [video(21)]);
	await expect(page.getByRole('main')).toContainText("Aucune vidéo en ligne pour l'instant.");
	await expect(page.getByRole('radio')).toHaveCount(0);
});

test('rien sur la période : les réglages restent', async ({ page }) => {
	await ouvrir(page, 'chiffres?periode=30', [ANCIENNE]);
	await expect(page.getByRole('main')).toContainText('Aucune sortie sur cette période.');
	await page.getByRole('radio', { name: '1 an' }).click();
	await expect(points(page)).toHaveCount(1);
});

test('une mesure jamais notée garde la hauteur du graphique', async ({ page }) => {
	await ouvrir(page, 'chiffres?reseau=youtube');
	const rien = page.locator('.graphique .rien');
	await expect(rien).toContainText("Cette mesure n'est pas encore notée pour ces sorties.");
	expect((await rien.boundingBox())!.height).toBeGreaterThanOrEqual(180);
	await expect(points(page)).toHaveCount(0);
	await capture(page, 'chiffres-sans-valeur');
});

test('noter un relevé : ce qui est faux se dit sous son champ, puis la demande part', async ({ page }) => {
	const joue = await ouvrir(page, 'video/v3?onglet=sorties');
	await expect(tiktok(page)).toContainText("12 400 vues · 310 J'aime · 12 commentaires · 12,7 s en moyenne · 35,5 % partis avant 3 s");
	await expect(tiktok(page)).toContainText('Relevé le 17 juin à 11 h 00 · noté par ton IA');
	await bouton(page, 'Noter les chiffres : TikTok').click();
	await expect(fenetre(page)).toContainText('Laisse vide ce que le réseau ne te montre pas.');
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toContainText('Écris au moins un chiffre.');
	await saisie(page, 'Vues').fill('15 000');
	await saisie(page, 'Partis avant 3 s').fill('140');
	await saisie(page, 'Partages').fill('beaucoup');
	await saisie(page, 'Heure').fill('23:00');
	await bouton(page, 'Noter').click();
	await expect(saisie(page, 'Partis avant 3 s')).toHaveAccessibleDescription('Écris un pourcentage entre 0 et 100, ou laisse vide.');
	await expect(saisie(page, 'Partages')).toHaveAccessibleDescription("Écris un nombre, ou laisse vide si tu ne l'as pas.");
	await expect(fenetre(page)).toContainText("Cette heure n'est pas encore passée.");
	expect(envoyees(joue, 'noter_chiffres')).toEqual([]);
	await saisie(page, 'Partages').fill('');
	await saisie(page, 'Partis avant 3 s').fill('34 %');
	await saisie(page, 'Temps moyen regardé').fill('13,5');
	await saisie(page, 'Heure').fill('12:00');
	await page.keyboard.press('Enter');
	await expect(fenetre(page)).toHaveCount(0);
	expect(envoyees(joue, 'noter_chiffres')).toEqual([{ type: 'noter_chiffres', video: 'v3', reseau: 'tiktok', releve: null, le: '2026-06-17T10:00:00Z', chiffres: { vues: 15000, jaime: null, commentaires: null, partages: null, enregistrements: null, temps_moyen_s: 13.5, partis_avant_3_s: 34 } }]);
	await expect(page.locator('.avis')).toContainText('Chiffres notés.');
	await expect(tiktok(page)).toContainText('15 000 vues · 13,5 s en moyenne · 34 % partis avant 3 s');
});

test('tous les relevés : corriger, retirer, puis annuler', async ({ page }) => {
	const joue = await ouvrir(page, 'video/v3?onglet=sorties');
	const tous = tiktok(page).getByRole('button', { name: 'Tous les relevés' });
	await expect(tous).toHaveAttribute('aria-expanded', 'false');
	await tous.click();
	const liste = page.getByRole('list', { name: 'Tous les relevés : TikTok' }).getByRole('listitem');
	await expect(liste).toHaveCount(3);
	await expect(liste.first()).toContainText('Vues + 10 400');
	await expect(liste.nth(1)).toContainText('Vues + 1 200');
	await expect(liste.nth(2)).not.toContainText('+');
	await bouton(page, 'Corriger le relevé : 16 juin à 12 h 00').click();
	await expect(saisie(page, 'Vues')).toHaveValue('2000');
	await expect(saisie(page, 'Partis avant 3 s')).toHaveValue('37,6');
	await saisie(page, 'Vues').fill('2100');
	await bouton(page, 'Enregistrer').click();
	await expect(page.locator('.avis')).toContainText('Relevé corrigé.');
	expect(envoyees(joue, 'noter_chiffres')).toMatchObject([{ releve: 'r2', le: '2026-06-16T10:00:00Z', chiffres: { vues: 2100 } }]);
	await bouton(page, 'Corriger le relevé : 16 juin à 12 h 00').click();
	await bouton(page, 'Retirer ce relevé').click();
	await expect(page.locator('.avis')).toContainText('Relevé retiré.');
	await expect(liste).toHaveCount(2);
	expect(envoyees(joue, 'retirer_chiffres')).toEqual([{ type: 'retirer_chiffres', video: 'v3', reseau: 'tiktok', releve: 'r2' }]);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => envoyees(joue, 'annuler')).toHaveLength(1);
});

test('une mesure absente du dernier relevé garde sa dernière valeur, marquée et expliquée', async ({ page }) => {
	const sansJaime = { ...releves, v3: { tiktok: [...RELEVES.v3.tiktok, releve('r7', '2026-06-17T09:30:00Z', null, { partages: 5 })] } };
	await banc(page, VIDEOS, { adresse: 'chiffres', releves: sansJaime });
	const rangee = rangees(page).filter({ hasText: 'Ranger son atelier' });
	await expect(rangee).toContainText(/12\s400\*/);
	await expect(rangee.getByRole('cell', { name: '5', exact: true })).toBeVisible();
	await expect(page.getByRole('main')).toContainText("* Cette mesure vient d'un relevé plus ancien.");
	await expect(points(page)).toHaveCount(2);
	await sansFauteGrave(page);
	await capture(page, 'chiffres-plus-anciens');
});

test('deux relevés à la même minute : le dernier noté passe devant', async ({ page }) => {
	const minute = '2026-06-16T10:00:00Z';
	await banc(page, VIDEOS, { adresse: 'video/v3?onglet=sorties', releves: { v3: { tiktok: [releve('r1', minute, 100), releve('r2', minute, 200)] } } });
	await expect(tiktok(page)).toContainText('200 vues');
	await expect(tiktok(page)).not.toContainText('100 vues');
});
