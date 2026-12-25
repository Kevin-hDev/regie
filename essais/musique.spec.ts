// Le volet Musique : écouter sans ajouter, ajouter, remplacer, régler, et n'entendre qu'un son à la fois.
import { expect, test, type Page } from '@playwright/test';
import { BIBLIOTHEQUE, montage, morceau, partie, piste } from './montageDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';

const liste = (page: Page) => page.getByRole('list', { name: 'Bibliothèque' });
const ligne = (page: Page, titre: string) => liste(page).getByRole('listitem').filter({ hasText: titre });
const avis = (page: Page) => page.locator('.avis');
const sons = (page: Page) => page.evaluate(() => ({ video: !document.querySelector('video')!.paused, morceau: document.querySelector<HTMLAudioElement>('.volet-musique audio')?.paused === false }));
const UNE = () => [piste('p1', partie('a', 'matin', 0, { duree_s: 7 }))];

test('un clic fait entendre et n’ajoute jamais ; la vidéo et un morceau ne jouent jamais ensemble', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await montage(page);
	await jouer(page);
	await expect(liste(page).getByRole('listitem')).toHaveCount(5);
	await expect(liste(page)).not.toContainText('Table en bois');

	await ligne(page, 'Matin clair').getByText('Matin clair').click();
	await expect.poll(() => sons(page)).toEqual({ video: false, morceau: true });
	await page.keyboard.press('Space');
	await expect.poll(() => sons(page)).toEqual({ video: true, morceau: false });
	await bouton(page, 'Écouter « Pluie fine »').click();
	await expect.poll(() => sons(page)).toEqual({ video: false, morceau: true });
	await bouton(page, 'Écouter « Petite cloche »').click();
	await expect(bouton(page, 'Arrêter « Petite cloche »')).toBeVisible();
	await expect(bouton(page, 'Écouter « Pluie fine »')).toBeVisible();
	await bouton(page, 'Arrêter « Petite cloche »').click();
	await expect.poll(() => sons(page)).toEqual({ video: false, morceau: false });
	// Un fichier absent se dit, et ne se prend pas.
	await expect(ligne(page, 'Vent du soir')).toContainText('Fichier manquant');
	await expect(ligne(page, 'Vent du soir').getByRole('button', { name: /^Ajouter/ })).toHaveCount(0);
	expect(demandes.filter(({ type }) => type.endsWith('_musique'))).toEqual([]);
	expect(erreurs).toEqual([]);
	await sansFauteGrave(page);
});

test('« + » ajoute au début puis au trait ; un double-clic n’ajoute qu’une fois', async ({ page }) => {
	const { envois } = await montage(page);
	await jouer(page);
	await bouton(page, 'Ajouter « Matin clair » à la vidéo').click();
	await expect.poll(() => envois('changer_musique').length).toBe(1);
	expect(envois('changer_musique')[0]).toMatchObject({ geste: 'ajouter', pistes: [{ coupee: false, parties: [{ morceau: 'matin', debut_s: 0, depart_s: 0, vitesse: 1, volume: -19 }] }] });
	// Le morceau ajouté est choisi : ses réglages se montrent. Retour à la liste pour le suivant.
	await expect(page.getByRole('heading', { name: 'Matin clair' })).toBeVisible();
	await bouton(page, 'Retour à la liste des musiques').click();
	await ligne(page, 'Longue marche').getByText('Longue marche').dblclick();
	await expect.poll(() => envois('changer_musique').length).toBe(2);
	await page.waitForTimeout(900);
	expect(envois('changer_musique')).toHaveLength(2);
	expect(envois('changer_musique')[1].pistes).toHaveLength(2);
	await expect(page.locator('.morceau')).toHaveCount(2);
});

test('au clavier, ajouter, revenir à la liste et tout effacer laissent le clavier dans le volet', async ({ page }) => {
	await montage(page, { pistes: [piste('p1', partie('b', 'pluie', 0, { duree_s: 3 }))] });
	await jouer(page);
	const premier = page.locator('.vue-musique button').first();
	const entree = async (nom: string) => { await bouton(page, nom).focus(); await page.keyboard.press('Enter'); };
	await entree('Ajouter « Matin clair » à la vidéo');
	await expect(page.getByRole('heading', { name: 'Matin clair' })).toBeVisible();
	await expect(bouton(page, 'Retour à la liste des musiques')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(liste(page)).toBeVisible();
	await expect.soft(premier, 'après « Retour »').toBeFocused();
	await entree('Tout effacer');
	await expect(page.locator('.morceau')).toHaveCount(0);
	await expect.soft(premier, 'après « Tout effacer »').toBeFocused();
});

test('au clavier, revenir à un volume constant laisse le clavier sur « Ajouter un point »', async ({ page }) => {
	const { envois } = await montage(page, { pistes: [piste('p1', partie('a', 'matin', 0, { duree_s: 5, volume: [{ t: 0, db: -19 }, { t: 2, db: -6 }] }))] });
	await jouer(page);
	await morceau(page, 'a').press('Enter');
	await bouton(page, 'Revenir à un volume constant').press('Enter');
	await expect.poll(() => envois('changer_musique').length).toBe(1);
	await expect(bouton(page, 'Revenir à un volume constant')).toHaveCount(0);
	await expect(page.locator('.ajouter-point')).toBeFocused();
});

test('remplacer garde la place et les réglages ; retirer est à un « Annuler » près', async ({ page }) => {
	const { envois, demandes } = await montage(page, { pistes: [piste('p1', partie('a', 'matin', 2, { duree_s: 5, volume: -12 }))], reponses: { annuler: { quoi: 'Morceau retiré' } } });
	await jouer(page);
	await morceau(page, 'a').click();
	await bouton(page, 'Remplacer').click();
	await expect(page.getByText('Choisis le morceau qui remplace « Matin clair ».')).toBeVisible();
	await page.getByRole('button', { name: /Mettre « Pluie fine » à la place/ }).click();
	await expect.poll(() => envois('changer_musique').length).toBe(1);
	expect(envois('changer_musique')[0]).toMatchObject({ geste: 'remplacer', pistes: [{ parties: [{ id: 'a', morceau: 'pluie', debut_s: 2, volume: -12 }] }] });
	await bouton(page, 'Supprimer').click();
	await expect(avis(page)).toContainText('Morceau retiré');
	await expect.poll(() => envois('changer_musique').length).toBe(2);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'annuler')).toEqual([{ type: 'annuler', action: 'a2' }]);
});

test('d’où vient la musique : dans la vidéo, on coche ce qu’on entend ; aucune, le dit', async ({ page }) => {
	const { envois } = await montage(page);
	await jouer(page);
	await bouton(page, 'Déjà dans la vidéo').click();
	await expect.poll(() => envois('choisir_musique')).toEqual([{ type: 'choisir_musique', video: 'v1', choix: 'deja_dedans', deja: [] }]);
	await bouton(page, '« Matin clair » est dans la vidéo').click();
	await expect.poll(() => envois('choisir_musique').at(-1)!.deja).toEqual(['matin']);
	await expect(bouton(page, '« Matin clair » est dans la vidéo')).toHaveAttribute('aria-pressed', 'true');
	await page.locator('.volet').getByRole('button', { name: "S'ajoute dans l'application" }).click();
	await expect.poll(() => envois('choisir_musique').at(-1)).toEqual({ type: 'choisir_musique', video: 'v1', choix: 'dans_le_reseau', deja: [] });
	await expect(page.locator('.volet')).toContainText("La musique s'ajoute dans l'application du réseau");
	await expect(page.locator('.piste.musique')).toContainText("Musique dans l'application");
	await page.locator('.volet').getByRole('button', { name: 'Pas de musique' }).click();
	await expect.poll(() => envois('choisir_musique').at(-1)).toEqual({ type: 'choisir_musique', video: 'v1', choix: 'sans', deja: [] });
	await expect(page.locator('.piste.musique')).toContainText('Pas de musique');
});

test('la bibliothèque : vide, sans résultat, en panne puis relue, un titre de 200 caractères', async ({ page }) => {
	const refus = { bibliotheque: REFUS.disqueMuet };
	const garde: { bibliotheque?: (typeof refus)['bibliotheque'] } = refus;
	const long = 'Une très longue nuit '.repeat(10).slice(0, 200);
	let elements: typeof BIBLIOTHEQUE = [];
	const { annoncer } = await montage(page, { refus: garde, reponses: { bibliotheque: () => elements } });
	await expect(page.locator('.volet')).toContainText(REFUS.disqueMuet.message);
	delete garde.bibliotheque;
	await page.locator('.volet').getByRole('button', { name: 'Réessayer' }).click();
	await expect(page.locator('.volet')).toContainText('La bibliothèque ne contient encore aucun son.');
	elements = [{ ...BIBLIOTHEQUE[0], titre: long }, ...BIBLIOTHEQUE.slice(1)];
	await page.reload();
	await expect(liste(page).getByRole('listitem')).toHaveCount(5);
	expect(await page.locator('.volet').evaluate((volet) => volet.scrollWidth - volet.clientWidth)).toBeLessThanOrEqual(0);
	await page.getByRole('textbox', { name: 'Rechercher un morceau' }).fill('introuvable');
	await expect(page.locator('.volet')).toContainText('Aucun morceau ne correspond.');
	await annoncer({ type: 'videos', videos: ['v1'] });
});

test('sans version de départ : l’écran le dit et ne propose pas de poser', async ({ page }) => {
	await montage(page, { pistes: UNE(), regler: (etat) => { etat.musique.depart = null; } });
	await jouer(page);
	await expect(page.locator('.volet')).toContainText("Il n'y a pas de vidéo sans musique dans ce dossier");
	await expect(page.getByRole('button', { name: /Poser la musique/ })).toHaveCount(0);
});

test('la musique joue avec la vidéo, s’arrête avec elle, et un morceau illisible se dit', async ({ page }) => {
	await page.addInitScript(() => {
		const compte = { departs: 0, arrets: 0 };
		(window as unknown as { compte: typeof compte }).compte = compte;
		const { start, stop } = AudioBufferSourceNode.prototype;
		AudioBufferSourceNode.prototype.start = function (...tout) { compte.departs += 1; return start.apply(this, tout as []); };
		AudioBufferSourceNode.prototype.stop = function (...tout) { compte.arrets += 1; return stop.apply(this, tout as []); };
	});
	const compte = () => page.evaluate(() => (window as unknown as { compte: { departs: number; arrets: number } }).compte);
	await montage(page, { pistes: UNE() });
	await jouer(page);
	expect((await compte()).departs).toBe(0);
	await page.locator('.graduations').click();
	await page.keyboard.press('Space');
	await expect.poll(async () => (await compte()).departs).toBeGreaterThan(0);
	await page.keyboard.press('Space');
	await expect.poll(async () => (await compte()).arrets).toBeGreaterThan(0);

	await page.route('**/m/son.webm', (route) => route.fulfill({ status: 404 }));
	await page.reload();
	await expect(page.locator('.pied-musique')).toContainText('Un morceau ne se lit pas ici.');
	await page.unroute('**/m/son.webm');
	await page.locator('.pied-musique').getByRole('button', { name: 'Réessayer' }).click();
	await expect(page.locator('.pied-musique')).not.toContainText('Un morceau ne se lit pas ici.');
});
