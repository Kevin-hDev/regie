// Les idées et les accroches sur les vraies commandes : noter, retirer, en faire une vidéo avec son dossier, rattacher, chercher,
// et ce qui reste en quittant l'exemple.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, type Page } from '@playwright/test';
import { annuler, avis } from './gestesBibliotheque.ts';
import { dossier } from './gestesControle.ts';
import { suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const PHRASE = 'Réparer une chaise cassée';
const ACCROCHE = 'Tu jettes encore tes chaises ?';

const lignes = (page: Page, nom = 'Idées') => page.getByRole('list', { name: nom, exact: true }).getByRole('listitem');
const saisie = (page: Page, nom: string) => page.getByRole('dialog').getByRole('textbox', { name: new RegExp(`^${nom}`) });
const script = (page: Page) => page.getByRole('textbox', { name: 'Contenu de script.txt' });
const enregistre = (page: Page) => expect(page.locator('.barre-texte [role="status"]')).toHaveText('Enregistré');
const idees = (reel: VraiBanc) => reel.agir<'idees'>({ type: 'idees' });
const videos = (reel: VraiBanc) => reel.agir<'videos'>({ type: 'videos' });
const SCRIPT = '1 Script/script.txt';
const atelier = async (reel: VraiBanc) => (await reel.agir<'demarrage'>({ type: 'demarrage' })).atelier!.lieu;
const liste = (page: Page, reel: VraiBanc, genre = 'idee') => page.goto(`${reel.adresse}/#/idees?genre=${genre}`);

async function preparer(page: Page, reel: VraiBanc): Promise<void> {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await liste(page, reel);
}

/** Sur l'écran des idées, du genre montré. */
async function noter(page: Page, ajouter: string, phrase: string, etiquettes = ''): Promise<void> {
	await bouton(page, ajouter).click();
	await saisie(page, 'En une phrase').fill(phrase);
	await saisie(page, 'Étiquettes').fill(etiquettes);
	await bouton(page, 'Noter').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function choisir(page: Page, phrase: string, entree: string): Promise<void> {
	await page.getByRole('button', { name: `Actions : ${phrase}`, exact: true }).click();
	await page.getByRole('menuitem', { name: entree, exact: true }).click();
}

/** La feuille « En faire une vidéo », validée : on arrive sur le script. */
async function faireVideo(page: Page, phrase: string, { titre, accroche }: { titre?: string; accroche?: string } = {}): Promise<void> {
	await choisir(page, phrase, 'En faire une vidéo');
	if (titre !== undefined) await saisie(page, 'Titre de la vidéo').fill(titre);
	if (accroche !== undefined) {
		await page.getByRole('dialog').getByRole('button', { name: /^Accroche :/ }).click();
		await page.getByRole('menuitemradio', { name: accroche }).click();
	}
	await bouton(page, 'Créer la vidéo').click();
	await expect(page).toHaveURL(/#\/video\/[^/?]+\?onglet=script$/);
	await expect(script(page)).toBeVisible();
}

test('une idée avec ses étiquettes et une accroche se retrouvent après avoir rouvert Régie', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE, 'Atelier, Bois');
	await page.getByRole('radio', { name: /^Accroches/ }).click();
	await noter(page, 'Ajouter une accroche', ACCROCHE);
	await page.goto('about:blank');
	await reel.lancer('Films');
	await liste(page, reel);
	await expect(lignes(page)).toHaveCount(1);
	await expect(lignes(page)).toContainText(PHRASE);
	await expect(lignes(page)).toContainText('Atelier · Bois');
	await page.getByRole('radio', { name: /^Accroches/ }).click();
	await expect(lignes(page, 'Accroches')).toContainText([ACCROCHE]);
	expect((await idees(reel)).map(({ idee }) => [idee.note.genre, idee.note.phrase, idee.note.etiquettes])).toEqual([['accroche', ACCROCHE, []], ['idee', PHRASE, ['Atelier', 'Bois']]]);
	expect(erreurs).toEqual([]);
});

test('modifier, retirer, puis « Annuler » rend l’idée avec ses étiquettes', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE, 'Atelier, Bois');
	await choisir(page, PHRASE, 'Modifier');
	await saisie(page, 'En une phrase').fill('Réparer un tabouret');
	await saisie(page, 'Étiquettes').fill('Bois, Vite fait');
	await bouton(page, 'Enregistrer').click();
	await expect(lignes(page)).toContainText('Bois · Vite fait');
	const [avant] = await idees(reel);
	expect(avant!.idee.note).toMatchObject({ phrase: 'Réparer un tabouret', etiquettes: ['Bois', 'Vite fait'] });
	await choisir(page, 'Réparer un tabouret', 'Retirer');
	await expect(lignes(page)).toHaveCount(0);
	expect(await idees(reel)).toEqual([]);
	await annuler(page);
	await expect(lignes(page)).toContainText('Réparer un tabouret');
	await expect(lignes(page)).toContainText('Bois · Vite fait');
	expect((await idees(reel))[0]!.idee).toMatchObject({ id: avant!.idee.id, note: avant!.idee.note });
	expect(erreurs).toEqual([]);
});

test('en faire une vidéo avec une accroche : son dossier, son script ; « Annuler » retire la vidéo, jamais le texte', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE);
	await page.getByRole('radio', { name: /^Accroches/ }).click();
	await noter(page, 'Ajouter une accroche', ACCROCHE);
	await page.getByRole('radio', { name: /^Idées/ }).click();
	await faireVideo(page, PHRASE, { accroche: ACCROCHE });
	const fichier = path.join(await atelier(reel), 'Mes vidéos', PHRASE, SCRIPT);
	await expect(script(page)).toHaveValue(ACCROCHE);
	expect(readFileSync(fichier, 'utf8')).toBe(ACCROCHE);
	const [accroche, idee] = (await idees(reel)).map(({ idee }) => idee.id);
	expect(await reel.fiche(PHRASE)).toMatchObject({ idee, accroche, dossier: PHRASE });

	const texte = `${ACCROCHE}\nMon texte à moi.`;
	await script(page).fill(texte);
	await enregistre(page);
	expect(erreurs).toEqual([]);
	await annuler(page);
	await expect(page.getByRole('main')).toContainText("Cette vidéo n'est plus dans Régie.");
	expect((await videos(reel)).map(({ titre }) => titre)).toEqual(['Pain']);
	expect(readFileSync(fichier, 'utf8')).toBe(texte);
	await liste(page, reel);
	await expect(lignes(page).getByRole('link')).toHaveCount(0);
	// L'écran de la vidéo retirée l'a redemandée : le navigateur note ces refus, et rien d'autre.
	expect(erreurs.filter((erreur) => !erreur.includes('status of 400'))).toEqual([]);
});

test('deux vidéos du même titre ont chacune leur dossier, et aucune n’écrase l’autre', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE);
	const adresses: string[] = [];
	for (const texte of ['La première.', 'La seconde.']) {
		await liste(page, reel);
		await faireVideo(page, PHRASE);
		await expect(script(page)).toHaveValue('');
		await script(page).fill(texte);
		await enregistre(page);
		adresses.push(page.url());
	}
	const projets = path.join(await atelier(reel), 'Mes vidéos');
	expect(readdirSync(projets).sort()).toEqual([PHRASE, `${PHRASE} 2`]);
	expect(readFileSync(path.join(projets, PHRASE, SCRIPT), 'utf8')).toBe('La première.');
	expect(readFileSync(path.join(projets, `${PHRASE} 2`, SCRIPT), 'utf8')).toBe('La seconde.');
	await page.goto(adresses[0]!);
	await expect(script(page)).toHaveValue('La première.');
	expect((await idees(reel))[0]!.videos).toHaveLength(2);
	expect(erreurs).toEqual([]);
});

test('un titre avec « / », « : » et un emoji : le dossier se crée, le titre reste tel qu’écrit', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE);
	const titre = 'Avant/après : le pain 🍞';
	await faireVideo(page, PHRASE, { titre });
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(titre);
	const fiche = await reel.fiche(titre);
	expect(fiche.dossier).toBe('Avant_après _ le pain 🍞');
	expect(existsSync(path.join(await atelier(reel), 'Mes vidéos', fiche.dossier, SCRIPT))).toBe(true);
	await page.goto(`${reel.adresse}/#/videos/toutes`);
	await expect(page.locator('.ligne-video').filter({ hasText: 'Avant/après' })).toContainText('le pain 🍞');
	expect(erreurs).toEqual([]);
});

test('rattacher une vidéo existante, puis la détacher', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE);
	const [{ idee }] = await idees(reel) as [Awaited<ReturnType<typeof idees>>[number]];
	await choisir(page, PHRASE, 'Rattacher à une vidéo');
	await page.getByRole('dialog').getByRole('option', { name: /^Pain/ }).click();
	await expect(avis(page)).toContainText('Vidéo rattachée à cette idée.');
	await expect(lignes(page).getByRole('link', { name: 'Pain' })).toBeVisible();
	expect((await reel.fiche('Pain')).idee).toBe(idee.id);
	await page.getByRole('button', { name: `Actions : ${PHRASE}`, exact: true }).click();
	await page.getByRole('group', { name: "Détacher d'une vidéo" }).getByRole('menuitem', { name: 'Pain' }).click();
	await expect(avis(page)).toContainText('Vidéo détachée.');
	await expect(lignes(page).getByRole('link')).toHaveCount(0);
	expect((await reel.fiche('Pain')).idee).toBeNull();
	expect((await videos(reel)).map(({ titre }) => titre)).toEqual(['Pain']);
	expect(erreurs).toEqual([]);
});

test('chercher un mot d’une idée, sans accent ni majuscule : elle est trouvée, et mène aux idées', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await preparer(page, reel);
	await noter(page, 'Ajouter une idée', PHRASE);
	await page.goto(`${reel.adresse}/#/`);
	await page.locator('[data-recherche]').fill('CASSEE');
	await page.keyboard.press('Enter');
	const trouvee = page.getByRole('main').getByRole('link', { name: new RegExp(PHRASE) });
	await expect(trouvee.locator('mark')).toHaveText('cassée');
	await trouvee.click();
	await expect(page).toHaveURL(/#\/idees\?genre=idee$/);
	await expect(lignes(page)).toContainText(PHRASE);
	expect(erreurs).toEqual([]);
});

test('en quittant l’exemple, le script rempli d’une vidéo née d’une idée est gardé, le vide non', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	await reel.lancer('Films');
	await page.goto(reel.adresse);
	await bouton(page, 'Essayer avec un exemple').click();
	await expect(page.getByText("Tu es dans l'exemple.")).toBeVisible();
	const titres = ['Ma vidéo remplie', 'Ma vidéo vide'];
	for (const titre of titres) {
		await liste(page, reel);
		await faireVideo(page, 'Sauver les tomates restées vertes', { titre });
		await expect(script(page)).toHaveValue('');
		if (titre === titres[0]) {
			await script(page).fill('Une pomme dans le sac.');
			await enregistre(page);
		}
	}
	const projets = path.join(await atelier(reel), 'Mes vidéos');
	for (const titre of titres) expect(existsSync(path.join(projets, titre, SCRIPT))).toBe(true);
	await page.goto(`${reel.adresse}/#/`);
	expect(erreurs).toEqual([]);
	await page.getByRole('main').getByRole('button', { name: "Quitter l'exemple" }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Bienvenue dans Régie');
	await expect(avis(page)).toContainText('exemple-garde');
	expect(existsSync(reel.chemin('donnees/exemple'))).toBe(false);
	const gardes = Object.keys(reel.empreintes('donnees/exemple-garde'));
	const [garde, ...autres] = gardes.filter((nom) => nom.endsWith('script.txt'));
	expect(autres).toEqual([]);
	expect(garde).toContain(`Mes vidéos/${titres[0]}/${SCRIPT}`);
	expect(readFileSync(reel.chemin(garde!), 'utf8')).toBe('Une pomme dans le sac.');
	expect(gardes.join('\n')).not.toContain(titres[1]);
	// En partant, l'écran redemande une fois l'atelier qui n'est plus : ces refus seulement.
	expect(erreurs.filter((erreur) => !erreur.includes('status of 400'))).toEqual([]);
});
