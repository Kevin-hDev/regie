// La recherche partout, avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import type { Trouvaille } from '../ecrans/plateforme/contrat/Trouvaille.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { element, ouvrirRayon } from './bibliothequeDonnees.ts';
import { affiches, atelier, lot } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { ecoutee, volet } from './parolesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc as bancVideo, detail, jouer, lecture } from './videoDonnees.ts';

const TROUVEES: Trouvaille[] = [
	{ type: 'video', video: 'v1', titre: 'Le pain sans pétrir', fichier: null, extrait: 'Le pain sans pétrir' },
	{ type: 'video', video: 'v1', titre: 'Le pain sans pétrir', fichier: 'textes/script.md', extrait: '…on oublie la machine : ce pain se fait tout seul pendant la nuit, dans un saladier…' },
	{ type: 'video', video: 'v1', titre: 'Le pain sans pétrir', fichier: 'legende.txt', extrait: 'Un PAIN croustillant, sans effort.' },
	{ type: 'video', video: 'v6', titre: 'Le potager en hiver', fichier: 'script.md', extrait: '…<img src=x onerror="window.pirate = true"> du <b>pain</b> sec pour les oiseaux…' },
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
	const { demandes } = await bancVideo(page, { videos: lot(12), rechercher: [{ type: 'video', video: 'v1', titre: 'Recette du pain', fichier: 'notes.md', extrait: 'du pain' }], video: detail(), lire_texte: { contenu: 'Le texte ouvert.', empreinte: 'e', modifiable: true, versions: [] } });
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

const DITES: Trouvaille[] = [
	{ type: 'parole', video: 'v1', titre: 'Le pain sans pétrir', instant_s: 83.4, extrait: 'Ce pain, on ne le pétrit jamais.' },
	{ type: 'parole', video: 'v3', titre: 'La levure', instant_s: 5, extrait: 'Il en faut très peu pour un pain.' },
];

test('une phrase dite se range sous sa vidéo avec son instant, et l’ouvre là, sur les paroles', async ({ page }) => {
	await ecoutee(page, { adresse: 'recherche?q=pain', reponses: { videos: lot(12), rechercher: [...TROUVEES, ...DITES] } });
	await expect(trouvailles(page)).toHaveCount(3);
	await expect(page.getByRole('status').filter({ hasText: 'trouvailles' })).toHaveText('6 trouvailles dans 3 vidéos');
	const phrase = trouvailles(page).first().getByRole('link', { name: 'Dit à 1:23 Ce pain, on ne le pétrit jamais.' });
	await expect(phrase.locator('mark')).toHaveText('pain');
	// Une vidéo dont seules les paroles parlent de pain garde son titre au-dessus.
	await expect(trouvailles(page).nth(2)).toContainText('La levure');
	await capture(page, 'recherche-paroles');
	await sansFauteGrave(page);
	await phrase.focus();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/video\/v1\?onglet=paroles$/);
	await expect(volet(page)).toBeVisible();
	await page.goBack();
	await trouvailles(page).nth(2).getByRole('link', { name: /^Dit à 0:05/ }).click();
	await jouer(page);
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(5, 1);
	await expect(page.locator('.mot[aria-current]')).toHaveCount(1);
});

const ELEMENTS = [element(0, { titre: 'Four à pain', etiquettes: [] }), element(1, { rayon: 'image', id: 'i1', titre: 'Table de bois', etiquettes: ['pain'] }), element(2, { rayon: 'bruitage', id: 'b2', titre: 'Croûte', auteur: 'Noé Pain' })];
const DANS_LA_BIBLIOTHEQUE: Trouvaille[] = [
	{ type: 'element', element: 'b2', titre: 'Croûte', rayon: 'bruitage', extrait: 'Noé Pain' },
	{ type: 'element', element: 'm0', titre: 'Four à pain', rayon: 'musique', extrait: 'Four à pain' },
	{ type: 'element', element: 'i1', titre: 'Table de bois', rayon: 'image', extrait: 'pain' },
];

const DANS_LES_IDEES: Trouvaille[] = [
	{ type: 'idee', idee: 'i1', genre: 'idee', phrase: 'Un pain à la cocotte', extrait: 'Un pain à la cocotte' },
	{ type: 'idee', idee: 'a1', genre: 'accroche', phrase: 'Tu achètes encore ça ?', extrait: '…le pain de la veille…' },
];

test('la bibliothèque et les idées viennent après les vidéos, et un élément mène à sa fiche', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await affiches(page);
	await ouvrirRayon(page, { elements: ELEMENTS, adresse: 'recherche?q=pain', reponses: { videos: lot(12), idees: [], chiffres: [], rechercher: [...TROUVEES, ...DANS_LA_BIBLIOTHEQUE, ...DANS_LES_IDEES] } });
	await expect(trouvailles(page)).toHaveCount(7);
	await expect(page.getByRole('status').filter({ hasText: 'trouvailles' })).toHaveText('9 trouvailles dans 2 vidéos, la bibliothèque et tes idées');
	await expect(trouvailles(page).nth(5)).toHaveText('Un pain à la cocotte Idée');
	await expect(trouvailles(page).nth(6)).toHaveText('Tu achètes encore ça ? Accroche · …le pain de la veille…');
	await expect(trouvailles(page).nth(2)).toHaveText('Croûte Bruitages · Noé Pain');
	await expect(trouvailles(page).nth(3)).toHaveText('Four à pain Musiques');
	await expect(trouvailles(page).nth(4)).toHaveText('Table de bois Images · pain');
	await expect(trouvailles(page).nth(4).locator('mark')).toHaveText('pain');
	await expect(trouvailles(page).nth(4).locator('img')).toBeVisible();
	await capture(page, 'recherche-bibliotheque');
	await sansFauteGrave(page);
	await contenu(page).getByRole('link', { name: /Four à pain/ }).focus();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/musiques\?element=m0$/);
	await expect(page.getByRole('complementary', { name: 'Musique choisie' })).toContainText('Four à pain');
	await page.goBack();
	await contenu(page).getByRole('link', { name: /Table de bois/ }).click();
	await expect(page.getByRole('complementary', { name: 'Image choisie' })).toContainText('Table de bois');
	await page.goBack();
	await contenu(page).getByRole('link', { name: /Tu achètes encore/ }).click();
	await expect(page).toHaveURL(/#\/idees\?genre=accroche$/);
	await expect(page.getByRole('main')).toContainText('Aucune accroche notée.');
	expect(erreurs).toEqual([]);
});

test('fenêtre étroite, un élément trouvé ouvre sa fiche par-dessus la liste', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await ouvrirRayon(page, { elements: ELEMENTS, adresse: 'recherche?q=pain', reponses: { rechercher: DANS_LA_BIBLIOTHEQUE } });
	await expect(page.getByRole('status').filter({ hasText: 'trouvailles' })).toHaveText('3 trouvailles dans la bibliothèque');
	await contenu(page).getByRole('link', { name: /Croûte/ }).click();
	await expect(page.getByRole('dialog', { name: 'Bruitage choisi' })).toContainText('Croûte');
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
	const cent = Array.from({ length: 100 }, (_, rang): Trouvaille => ({ type: 'video', video: `v${rang}`, titre: `Pain ${rang}`, fichier: null, extrait: `Pain ${rang}` }));
	await banc(page, ({ texte }: { texte: string }) => (texte === 'pain' ? cent : []), refus);
	await page.goto('/#/recherche?q=xylophone');
	await expect(contenu(page)).toContainText('Rien trouvé pour « xylophone ».');
	await expect(contenu(page).getByRole('link', { name: 'Voir toutes les vidéos' })).toHaveAttribute('href', '#/videos/toutes');
	await capture(page, 'recherche-rien');
	await sansFauteGrave(page);
	await champ(page).fill('pain');
	await expect(trouvailles(page)).toHaveCount(100);
	await expect(contenu(page)).toContainText("Régie s'arrête à 100 trouvailles");
	refus.rechercher = REFUS.rate;
	await champ(page).fill('lampe');
	await expect(contenu(page)).toContainText(REFUS.rate.message);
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
