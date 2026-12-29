// Un dossier sans aucune vidéo : Régie demande quoi en faire, au premier lancement et aux Réglages.
import { expect, test, type Page } from './page.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { annonces, atelier, lot, proposition } from './donneesEcrans.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const QUESTION = 'Ce dossier ne contient que des sons. Que veux-tu en faire ?';
const SERVIR = /M'en servir dans mes vidéos/;
const PUBLIER = /Les finir et les publier/;
const theme = process.env.REGIE_THEME ?? 'dark';
const SONS_SEULS = proposition(2, { nom: 'Sons de jardin', lieu: '/Sons/Jardin', sons_seuls: 48 });
const BILAN = { ajoutees: 2, retrouvees: 0, introuvables: 0, sources_absentes: 0 };

async function banc(page: Page, proposee = SONS_SEULS, sources = atelier().sources, cree = true) {
	let la = cree;
	const demandes = await bancJoue(page, {
		demarrage: () => ({ ...demarrage(la ? atelier({ sources }) : null), propose: '/Documents/Régie' }),
		examiner_source: proposee, ajouter_source: BILAN, choisir_atelier: () => { la = true; return atelier(); }, videos: lot(3), travaux: [],
	});
	await page.route('**/choisir', (route) => route.fulfill({ json: proposee.lieu }));
	await annonces(page, () => (la && !cree ? [{ nom: 'message', donnees: { type: 'atelier' } }] : []));
	return demandes;
}
const ajouts = (demandes: Awaited<ReturnType<typeof banc>>) => demandes.filter(({ type }) => type === 'ajouter_source');

test('au premier lancement : « M’en servir » est choisi d’avance, et le dossier part comme dossier de sons', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await banc(page, SONS_SEULS, [], false);
	await page.goto('/');
	await auClavier(page, 'Choisir mon dossier de vidéos');
	await expect(page.getByText(QUESTION)).toBeVisible();
	await expect(page.getByRole('radio', { name: SERVIR })).toHaveAttribute('aria-checked', 'true');
	await expect(page.getByRole('radio', { name: SERVIR })).toContainText('Tu les retrouves dans la Bibliothèque, sous « Dans tes dossiers ».');
	await expect(page.getByRole('radio', { name: PUBLIER })).toContainText('Chaque son devient une vidéo à suivre, comme un podcast.');
	await expect(page.getByRole('checkbox')).toHaveCount(0);
	await capture(page, `sons-question-lancement-${theme}`);
	await sansFauteGrave(page);
	await auClavier(page, 'Continuer');
	await auClavier(page, 'Commencer');
	await expect.poll(() => ajouts(demandes)).toEqual([{ type: 'ajouter_source', lieu: '/Sons/Jardin', nom: 'Sons de jardin', decoupe: 'dossier', ignores: [], usage: 'sons' }]);
	await expect(page).not.toHaveURL(/a-trier/);
	expect(erreurs).toEqual([]);
});

test('aux Réglages, au clavier : « Les finir et les publier » montre les vidéos et les ajoute', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/reglages/dossiers');
	await page.getByRole('button', { name: 'Ajouter un dossier' }).click();
	await expect(page.getByText(QUESTION)).toBeVisible();
	await capture(page, `sons-question-reglages-${theme}`);
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: SERVIR }).focus();
	await page.keyboard.press('ArrowDown');
	await expect(page.getByRole('radio', { name: PUBLIER })).toBeFocused();
	await expect(page.getByRole('heading', { name: '2 vidéos trouvées' })).toBeVisible();
	await auClavier(page, 'Ajouter ce dossier');
	await expect.poll(() => ajouts(demandes)).toMatchObject([{ usage: 'videos' }]);
});

test('aux Réglages, « M’en servir » le dit une fois ajouté', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/reglages/dossiers');
	await page.getByRole('button', { name: 'Ajouter un dossier' }).click();
	await page.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect(page.locator('.avis')).toContainText('48 sons ajoutés');
	expect(ajouts(demandes)).toMatchObject([{ usage: 'sons', ignores: [] }]);
});

test('un dossier avec des vidéos : aucune question', async ({ page }) => {
	const demandes = await banc(page, proposition(3));
	await page.goto('/#/reglages/dossiers');
	await page.getByRole('button', { name: 'Ajouter un dossier' }).click();
	await expect(page.getByRole('heading', { name: '3 vidéos trouvées' })).toBeVisible();
	await expect(page.getByText(QUESTION)).toHaveCount(0);
	await page.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect.poll(() => ajouts(demandes)).toMatchObject([{ usage: 'videos' }]);
});

test('la liste des dossiers : un dossier de sons dit ses sons, et ne se choisit pas dans la barre', async ({ page }) => {
	const [videos] = atelier().sources;
	await banc(page, SONS_SEULS, [videos, { ...videos, id: 'b', nom: 'Sons de jardin', lieu: '/Sons/Jardin', usage: 'sons', videos: 0, sons: 48 }]);
	await page.goto('/#/reglages/dossiers');
	const liste = page.getByRole('region', { name: 'Mes dossiers' }).getByRole('listitem');
	await expect(liste).toContainText(['16 vidéos', '48 sons']);
	await expect(liste.last()).not.toContainText('vidéo');
	await expect(page.getByRole('navigation').getByRole('button', { name: /^Dossier/ })).toHaveCount(0);
	await capture(page, `sons-dossiers-reglages-${theme}`);
	await sansFauteGrave(page);
});

test('un dossier de sons absent, ou pas encore lu, ne dit pas « aucun son »', async ({ page }) => {
	const [videos] = atelier().sources;
	const deSons = (id: string, nom: string, suite: object) => ({ ...videos, id, nom, lieu: `/Sons/${nom}`, usage: 'sons' as const, videos: 0, sons: 0, ...suite });
	await banc(page, SONS_SEULS, [videos, deSons('b', 'Vide', {}), deSons('c', 'Pas lu', { sons: null }), deSons('d', 'Débranché', { sons: 48, presente: false })]);
	await page.goto('/#/reglages/dossiers');
	const liste = page.getByRole('region', { name: 'Mes dossiers' }).getByRole('listitem');
	await expect(liste.nth(1)).toContainText('aucun son');
	await expect(liste.nth(2)).toContainText('Pas lu');
	await expect(liste.nth(2)).not.toContainText(/aucun|\d+ sons?/);
	await expect(liste.nth(3)).toContainText('Débranché');
	await expect(liste.nth(3)).not.toContainText(/aucun|\d+ sons?/);
	await capture(page, `sons-dossiers-absents-${theme}`);
});

for (const [nom, usage, garde] of [['un dossier de sons', SERVIR, true], ['un dossier de vidéos', PUBLIER, false]] as const) test(`ajouter ${nom} ${garde ? 'garde le dossier choisi dans la barre' : 'montre de nouveau tous les dossiers'}`, async ({ page }) => {
	const [videos] = atelier().sources;
	const demandes = await banc(page, SONS_SEULS, [videos, { ...videos, id: 'b', nom: 'Podcasts', lieu: '/Podcasts' }]);
	await page.goto('/#/reglages/dossiers');
	const barre = page.getByRole('navigation').getByRole('button', { name: /^Dossier/ });
	await barre.click();
	await page.getByRole('menuitemradio', { name: 'Podcasts' }).click();
	await expect(barre).toContainText('Podcasts');
	await page.getByRole('button', { name: 'Ajouter un dossier' }).click();
	await page.getByRole('radio', { name: usage }).click();
	await page.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect.poll(() => ajouts(demandes).length).toBe(1);
	await expect(page.getByRole('button', { name: 'Ajouter ce dossier' })).toHaveCount(0);
	if (garde) await expect(barre).toContainText('Podcasts');
	else await expect(barre).not.toContainText('Podcasts');
});
