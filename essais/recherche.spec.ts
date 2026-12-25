// La recherche partout, avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import type { Trouvaille } from '../ecrans/plateforme/contrat/Trouvaille.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { affiches, atelier, lot } from './donneesEcrans.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc as bancVideo, detail } from './videoDonnees.ts';

const TROUVEES: Trouvaille[] = [
	{ video: 'v1', titre: 'Le pain sans pétrir', fichier: null, extrait: 'Le pain sans pétrir' },
	{ video: 'v1', titre: 'Le pain sans pétrir', fichier: 'textes/script.md', extrait: '…on oublie la machine : ce pain se fait tout seul pendant la nuit, dans un saladier…' },
	{ video: 'v1', titre: 'Le pain sans pétrir', fichier: 'legende.txt', extrait: 'Un PAIN croustillant, sans effort.' },
	{ video: 'v6', titre: 'Le potager en hiver', fichier: 'script.md', extrait: '…<img src=x onerror="window.pirate = true"> du <b>pain</b> sec pour les oiseaux…' },
];
const trouver = ({ texte }: { texte: string }) => (texte.startsWith('pai') ? TROUVEES : []);

async function banc(page: Page, rechercher: unknown = trouver, refus = {}) {
	await affiches(page);
	return bancJoue(page, { demarrage: demarrage(atelier()), videos: lot(12), travaux: [], rechercher }, refus);
}
const champ = (page: Page) => page.getByRole('textbox', { name: 'Rechercher partout' });
const contenu = (page: Page) => page.getByRole('main');
const trouvailles = (page: Page) => contenu(page).getByRole('list', { name: 'Trouvailles' }).getByRole('listitem');
const cherchees = (demandes: { type: string }[]) => demandes.filter(({ type }) => type === 'rechercher').map((une) => (une as unknown as { texte: string }).texte);

test('au clavier de bout en bout : de l’accueil au script de la vidéo, et retour', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await affiches(page);
	const { demandes } = await bancVideo(page, { videos: lot(12), rechercher: trouver, video: detail(), lire_texte: { contenu: 'On oublie la machine.', empreinte: 'e', modifiable: true, versions: [] } });
	await page.goto('/');
	await expect(page.getByRole('heading', { name: 'Accueil' })).toBeVisible();
	await page.keyboard.press('/');
	await page.keyboard.type('pain');
	await page.keyboard.press('Enter');
	await expect(trouvailles(page)).toHaveCount(2);
	expect(cherchees(demandes)).toEqual(['pain']);
	await expect(page.getByRole('status').filter({ hasText: 'trouvailles' })).toHaveText('4 trouvailles dans 2 vidéos');
	await page.keyboard.press('Tab');
	await expect(contenu(page).getByRole('link', { name: 'Le pain sans pétrir' })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(contenu(page).getByRole('link', { name: /script\.md.*saladier/ })).toBeFocused();
	await capture(page, 'recherche');
	await sansFauteGrave(page);
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/video\/v1\?onglet=script&fichier=textes%2Fscript\.md$/);
	await expect(page.getByRole('textbox').filter({ hasText: 'On oublie la machine.' })).toBeVisible();
	await page.goBack();
	await expect(trouvailles(page)).toHaveCount(2);
	await expect(champ(page)).toHaveValue('pain');
	await contenu(page).getByRole('link', { name: 'Le pain sans pétrir' }).click();
	await expect(page).toHaveURL(/#\/video\/v1$/);
	expect(erreurs).toEqual([]);
});

test('un passage mène au fichier où il se trouve, pas au script', async ({ page }) => {
	await affiches(page);
	const { demandes } = await bancVideo(page, { videos: lot(12), rechercher: [{ video: 'v1', titre: 'Recette du pain', fichier: 'notes.md', extrait: 'du pain' }], video: detail(), lire_texte: { contenu: 'Le texte ouvert.', empreinte: 'e', modifiable: true, versions: [] } });
	await page.goto('/#/recherche?q=pain');
	await contenu(page).getByRole('link', { name: /notes\.md/ }).click();
	const choix = page.getByRole('button', { name: 'Texte ouvert' });
	await expect(choix).toContainText('notes.md');
	const lus = () => demandes.filter(({ type }) => type === 'lire_texte').map((une) => (une as unknown as { chemin: string }).chemin);
	expect(lus()).toEqual(['notes.md']);
	await choix.click();
	await page.getByRole('menuitemradio', { name: 'script.txt' }).click();
	await expect(page).toHaveURL(/onglet=script$/);
	await expect.poll(lus).toEqual(['notes.md', 'script.txt']);
});

test('ce qui est trouvé est souligné, et un extrait plein de HTML se lit tel quel', async ({ page }) => {
	await banc(page);
	await page.goto('/#/recherche?q=pain');
	const [premiere, seconde] = [trouvailles(page).nth(0), trouvailles(page).nth(1)];
	await expect(premiere.locator('mark')).toHaveText(['pain', 'pain', 'PAIN']);
	await expect(premiere.locator('mark').first()).toHaveCSS('text-decoration-line', 'underline');
	await expect(premiere.getByRole('link')).toHaveText([/^Le pain sans pétrir$/, /^script\.md/, /^legende\.txt/]);
	await expect(seconde).toContainText('<img src=x onerror="window.pirate = true"> du <b>pain</b> sec');
	await expect(seconde.locator('.passage img, .passage b')).toHaveCount(0);
	expect(await page.evaluate(() => 'pirate' in window)).toBe(false);
});

test('la recherche suit la frappe en une demande, et l’adresse sans empiler', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/recherche');
	await expect(contenu(page)).toContainText('Cherche un mot dans les titres');
	await capture(page, 'recherche-vide');
	await sansFauteGrave(page);
	expect(cherchees(demandes)).toEqual([]);
	const pas = await page.evaluate(() => history.length);
	await champ(page).pressSequentially('pain', { delay: 20 });
	await expect(trouvailles(page)).toHaveCount(2);
	expect(cherchees(demandes)).toEqual(['pain']);
	await expect(page).toHaveURL(/#\/recherche\?q=pain$/);
	expect(await page.evaluate(() => history.length)).toBe(pas);
	// Les lettres ajoutées au milieu restent au milieu : le champ ne perd pas sa place.
	await page.keyboard.press('Home');
	await page.keyboard.type('le ', { delay: 300 });
	await expect(champ(page)).toHaveValue('le pain');
	await page.keyboard.press('Escape');
	await expect(champ(page)).toHaveValue('');
	await expect(contenu(page)).toContainText('Cherche un mot dans les titres');
});

test('rien trouvé, puis la borne atteinte, puis en panne', async ({ page }) => {
	const refus: { rechercher?: object } = {};
	const cent = Array.from({ length: 100 }, (_, rang): Trouvaille => ({ video: `v${rang}`, titre: `Pain ${rang}`, fichier: null, extrait: `Pain ${rang}` }));
	await banc(page, ({ texte }: { texte: string }) => (texte === 'pain' ? cent : []), refus);
	await page.goto('/#/recherche?q=xylophone');
	await expect(contenu(page)).toContainText('Rien trouvé pour « xylophone ».');
	await expect(contenu(page).getByRole('link', { name: 'Voir toutes les vidéos' })).toHaveAttribute('href', '#/videos/toutes');
	await capture(page, 'recherche-rien');
	await sansFauteGrave(page);
	await champ(page).fill('pain');
	await expect(trouvailles(page)).toHaveCount(100);
	await expect(contenu(page)).toContainText("Régie s'arrête à 100 trouvailles");
	refus.rechercher = { code: 'interne', message: 'Régie n’a pas pu chercher.', reessayable: false };
	await champ(page).fill('lampe');
	await expect(contenu(page)).toContainText('Régie n’a pas pu chercher.');
	await capture(page, 'recherche-erreur');
	delete refus.rechercher;
	await contenu(page).getByRole('button', { name: 'Réessayer' }).click();
	await expect(contenu(page)).toContainText('Rien trouvé pour « lampe ».');
});

test('« Rien trouvé » attend la réponse ; les trouvailles d’avant restent pendant la suivante', async ({ page }) => {
	await banc(page);
	let rendre = () => {};
	let lente = '';
	await page.route('**/agir', async (route) => {
		if (route.request().postDataJSON().texte === lente) await new Promise<void>((suite) => { rendre = suite; });
		await route.fallback();
	});
	await page.goto('/#/recherche?q=xylophone');
	await expect(contenu(page)).toContainText('Rien trouvé pour « xylophone ».');
	lente = 'pain';
	await champ(page).fill('pain');
	await expect(page).toHaveURL(/q=pain$/);
	await expect(contenu(page)).toContainText('Lecture en cours');
	await expect(contenu(page)).not.toContainText('Rien trouvé');
	rendre();
	await expect(trouvailles(page)).toHaveCount(2);
	lente = 'pains';
	await champ(page).fill('pains');
	await expect(page).toHaveURL(/q=pains$/);
	await expect(trouvailles(page)).toHaveCount(2);
	rendre();
});

test('à 640 de large, et 200 caractères au plus', async ({ page }) => {
	const demandes = await banc(page);
	await page.setViewportSize({ width: 640, height: 480 });
	await page.goto('/#/recherche?q=pain');
	await expect(trouvailles(page)).toHaveCount(2);
	await capture(page, 'recherche-640');
	await sansFauteGrave(page);
	expect(await contenu(page).evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBe(0);
	await page.goto(`/#/recherche?q=${'a'.repeat(300)}`);
	await expect.poll(() => cherchees(demandes).at(-1)).toBe('a'.repeat(200));
	await expect(champ(page)).toHaveValue('a'.repeat(200));
	expect(await contenu(page).evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBe(0);
});
