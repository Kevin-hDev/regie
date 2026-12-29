// « Dans tes dossiers » dans la Bibliothèque : un son se choisit et s'écoute à droite comme un élément, sans s'ajouter. Dans une vidéo : sonsVideo.spec.ts.
import type { Locator } from '@playwright/test';
import { expect, test, type Page } from './page.ts';
import { retenir } from './bancJoue.ts';
import { demandes, element, fiche, ouvrirRayon, rayonDe } from './bibliothequeDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { dossiers, gouttes, joues, section, son, SONS, trouves } from './sonsDonnees.ts';
import { bouton } from './videoDonnees.ts';

const elements = (page: Page) => page.getByRole('listbox').getByRole('option');
const recherche = (page: Page) => page.getByRole('search').getByRole('textbox');
/** Combien de sons la liste annonce, dessinés ou non. */
const combien = (page: Page, nombre: number) => expect(trouves(page).first()).toHaveAttribute('aria-setsize', String(nombre));
const ligne = (page: Page, rang: number) => section(page).locator(`li[aria-posinset="${rang}"]`);
const suite = (page: Page) => section(page).getByRole('button', { name: 'Voir la suite' });
const volet = (page: Page) => page.getByRole('complementary');
/** Le bouton de ce nom dans la section, ou dans le volet : les deux en portent de pareils. */
const dans = (zone: Locator, name: string) => zone.getByRole('button', { name, exact: true });
const titreVolet = (page: Page) => volet(page).getByRole('heading', { level: 2 });
const ecouterSon = (page: Page, titre: string) => dans(section(page), `Écouter « ${titre} »`).click();

test('la section suit la liste : un son s’écoute sans s’ajouter, un seul à la fois, Espace arrête', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { reponses } = dossiers(SONS(), rayonDe('musique', 3));
	const joue = await ouvrirRayon(page, { elements: rayonDe('musique', 3), reponses });
	await expect(elements(page)).toHaveCount(3);
	await expect(section(page).getByRole('heading')).toHaveText('Dans tes dossiers3');
	await expect(trouves(page)).toHaveCount(3);
	await expect(trouves(page).first()).toContainText('Sons de jardin');
	await expect(trouves(page).first()).toContainText('1:15');
	await expect(trouves(page).last()).toContainText('Absent de cet ordinateur');
	const sous = (await section(page).boundingBox())!.y;
	expect(sous).toBeGreaterThan((await elements(page).last().boundingBox())!.y);
	await capture(page, `sons-bibliotheque-${process.env.REGIE_THEME ?? 'dark'}`);
	await sansFauteGrave(page);

	await ecouterSon(page, 'Pluie sur la serre');
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toEqual([]);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	await ecouterSon(page, 'Râteau lent');
	await expect.poll(() => joues(page)).toEqual(['Râteau lent']);
	expect(demandes(joue, 'prendre_sons')).toEqual([]);
	// Quitter l'écran arrête l'écoute.
	await page.getByRole('navigation').getByRole('link', { name: 'Images' }).click();
	await expect.poll(() => joues(page)).toEqual([]);
	await expect(section(page)).toHaveCount(0);
	expect(erreurs).toEqual([]);
});

test('« Ajouter » : le son quitte la section et rejoint la liste, la recherche reste ; le menu choisit une autre rubrique', async ({ page }) => {
	const { reponses } = dossiers(SONS(), rayonDe('musique', 2));
	const joue = await ouvrirRayon(page, { elements: rayonDe('musique', 2), reponses });
	await recherche(page).fill('a');
	await expect.poll(() => demandes(joue, 'sons_trouves').at(-1)).toMatchObject({ rayon: 'musique', recherche: 'a', depuis: 0 });
	await recherche(page).fill('râteau');
	await expect(trouves(page)).toHaveCount(1);
	await expect(page.getByText('Rien ne correspond.')).toHaveCount(0);
	await bouton(page, 'Ajouter : Râteau lent').click();
	await expect(section(page)).toHaveCount(0);
	await expect(elements(page)).toContainText(['Râteau lent']);
	await expect(recherche(page)).toHaveValue('râteau');
	await expect(page.locator('.avis')).toContainText('1 musique ajoutée.');
	expect(demandes(joue, 'prendre_sons')).toEqual([{ type: 'prendre_sons', rayon: 'musique', sons: [{ source: 's', chemin: 'Râteau lent.wav' }] }]);

	await recherche(page).fill('');
	await expect(trouves(page)).toHaveCount(2);
	await bouton(page, 'Choisir où ajouter « Pluie sur la serre »').focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('menuitem')).toHaveText(['Ajouter aux musiques', 'Ajouter aux bruitages', 'Ajouter aux voix']);
	await expect(page.getByRole('menuitem').first()).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	await expect(trouves(page)).toHaveCount(1);
	expect(demandes(joue, 'prendre_sons').at(-1)).toMatchObject({ rayon: 'bruitage' });
	await expect(trouves(page).first().locator('.ligne-musique')).toBeFocused();
});

test('les états : en erreur avec « Réessayer », puis la suite après 200, demandée et refusée sous la liste', async ({ page }) => {
	const refus: Parameters<typeof ouvrirRayon>[1] = { refus: { sons_trouves: REFUS.disqueMuet } };
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(gouttes(205)).reponses, ...refus });
	await expect(section(page)).toContainText("Le disque n'a pas répondu");
	await expect(page.getByText('Aucune musique pour')).toBeVisible();
	delete refus.refus!.sons_trouves;
	await section(page).getByRole('button', { name: 'Réessayer' }).click();
	await combien(page, 200);

	refus.refus!.sons_trouves = REFUS.disqueMuet;
	await suite(page).click();
	await expect(section(page).getByText("Le disque n'a pas répondu")).toBeInViewport({ timeout: 15000 });
	await expect(ligne(page, 200)).toBeInViewport();
	await expect(suite(page)).not.toHaveAttribute('aria-busy');
	delete refus.refus!.sons_trouves;
	await suite(page).click();
	await combien(page, 205);
	await expect(suite(page)).toHaveCount(0);
	expect(demandes(joue, 'sons_trouves').some(({ depuis }) => depuis === 200)).toBe(true);
});

test('« Voir la suite » au clavier : une fois la dernière page là, il passe au premier son arrivé', async ({ page }) => {
	await ouvrirRayon(page, { elements: [], reponses: dossiers(gouttes(205)).reponses });
	await combien(page, 200);
	await suite(page).focus();
	await page.keyboard.press('Enter');
	await combien(page, 205);
	await expect(ligne(page, 201).locator('.ligne-musique')).toBeFocused();
	await expect(ligne(page, 201)).toContainText('Goutte 200');
	await expect(ligne(page, 201)).toBeInViewport();
});

test('« Voir la suite » arrive même si la bibliothèque change avant la réponse', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(gouttes(450)).reponses });
	await combien(page, 200);
	const lacher = await retenir(page, 'sons_trouves');
	const demandee = page.waitForRequest((une) => une.url().endsWith('/agir') && une.postDataJSON().depuis === 200);
	await suite(page).click();
	await demandee;
	await joue.annoncer({ type: 'bibliotheque' });
	await expect.poll(() => demandes(joue, 'sons_trouves').filter(({ depuis }) => depuis === 0).length).toBe(2);
	lacher();
	await combien(page, 400);
	await expect(suite(page)).not.toHaveAttribute('aria-busy');
});

test('changer de recherche pendant « Voir la suite » : la nouvelle liste a sa propre suite', async ({ page }) => {
	await ouvrirRayon(page, { elements: [], reponses: dossiers([...gouttes(450), ...gouttes(450).map((une) => son(`Averse ${une.titre}`))]).reponses });
	await combien(page, 200);
	await retenir(page, 'sons_trouves');
	await suite(page).click();
	await expect(suite(page)).toHaveAttribute('aria-busy', 'true');
	await recherche(page).fill('Averse');
	await expect(trouves(page).first()).toContainText('Averse');
	await expect(suite(page)).not.toHaveAttribute('aria-busy');
	await suite(page).click();
	await combien(page, 400);
});

test('la suite demandée pendant une relecture ne saute aucun son', async ({ page }) => {
	await ouvrirRayon(page, { elements: [], reponses: dossiers(gouttes(450)).reponses });
	await combien(page, 200);
	const lacher = await retenir(page, 'sons_trouves');
	const relue = page.waitForRequest((une) => une.url().endsWith('/agir') && une.postDataJSON().type === 'sons_trouves');
	await bouton(page, 'Ajouter : Goutte 5').click();
	await relue;
	await suite(page).click();
	await expect(suite(page)).toHaveAttribute('aria-busy', 'true');
	lacher();
	await combien(page, 400);
	// Goutte 5 est partie : la 200e ligne est Goutte 200, qui était la première de la page suivante.
	await expect(ligne(page, 200)).toContainText('Goutte 200');
	await expect(ligne(page, 201)).toContainText('Goutte 201');
});

test('une longue liste ne dessine que ce qui se voit, et rien pendant l’écoute', async ({ page }) => {
	await page.addInitScript(() => {
		// Chaque dessin de la liste relit la hauteur d'une ligne dans la feuille de style.
		const vues = window as unknown as { dessins: number };
		const lire = window.getComputedStyle;
		vues.dessins = 0;
		window.getComputedStyle = (...quoi) => { vues.dessins += 1; return lire(...quoi); };
	});
	await ouvrirRayon(page, { elements: [], reponses: dossiers(gouttes(200)).reponses });
	await combien(page, 200);
	expect(await trouves(page).count()).toBeLessThan(60);
	await ligne(page, 3).locator('.ecouter').click();
	await expect.poll(() => joues(page)).toEqual(['Goutte 2']);
	const instant = () => page.evaluate(() => document.querySelector('audio')!.currentTime);
	const dessins = () => page.evaluate(() => (window as unknown as { dessins: number }).dessins);
	await expect.poll(instant).toBeGreaterThan(0.3);
	const [avant, depart] = [await dessins(), await instant()];
	await expect.poll(instant).toBeGreaterThan(depart + 1);
	expect(await dessins()).toBe(avant);

	await page.locator('.gauche').evaluate((zone) => { zone.scrollTop = zone.scrollHeight; });
	await expect(ligne(page, 200)).toBeInViewport();
	expect(await trouves(page).count()).toBeLessThan(60);
});

test('un son écarté par la recherche pendant l’écoute revient avec « Écouter », et se relance', async ({ page }) => {
	const { reponses } = dossiers(SONS(), rayonDe('musique', 3));
	await ouvrirRayon(page, { elements: rayonDe('musique', 3), reponses });
	await ecouterSon(page, 'Pluie sur la serre');
	await expect(bouton(page, 'Arrêter « Pluie sur la serre »')).toBeVisible();
	await recherche(page).fill('zzz');
	await expect(section(page)).toHaveCount(0);
	expect(await joues(page)).toEqual([]);
	await recherche(page).fill('');
	await expect(dans(section(page), 'Écouter « Pluie sur la serre »')).toBeVisible();
	await ecouterSon(page, 'Pluie sur la serre');
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
});

test('bibliothèque vide : Espace arrête et reprend le son trouvé ; avant toute écoute, il garde son sens', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(SONS()).reponses });
	await dans(section(page), 'Écouter « Pluie sur la serre »').focus();
	await page.keyboard.press('Space');
	await expect(dans(section(page), 'Arrêter « Pluie sur la serre »')).toBeVisible();
	await dans(section(page), 'Ajouter : Râteau lent').focus();
	await page.keyboard.press('Space');
	await expect(dans(section(page), 'Écouter « Pluie sur la serre »')).toBeVisible();
	expect(await joues(page)).toEqual([]);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	expect(demandes(joue, 'prendre_sons')).toEqual([]);
});

test('un double-clic ouvre la fiche, sans lire ni ajouter', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(SONS()).reponses });
	await trouves(page).first().getByText('Pluie sur la serre').dblclick();
	await expect(dans(volet(page), 'Écouter Pluie sur la serre')).toBeFocused();
	expect(await joues(page)).toEqual([]);
	await dans(section(page), 'Ajouter : Râteau lent').click();
	await expect.poll(() => demandes(joue, 'prendre_sons').map(({ sons }) => sons[0].chemin)).toEqual(['Râteau lent.wav']);
});

test('en lecture puis coupée : la phrase le dit, et la section part quand il n’y a rien', async ({ page }) => {
	let reponse: object = { sons: [], total: 0, tronque: false, en_lecture: true };
	const joue = await ouvrirRayon(page, { reponses: { sons_trouves: () => reponse } });
	await expect(section(page)).toContainText('Régie lit tes dossiers…');
	reponse = { sons: SONS().slice(0, 2), total: 2, tronque: true, en_lecture: false };
	await joue.annoncer({ type: 'bibliotheque' });
	await expect(section(page)).toContainText('Seuls les 5 000 premiers sons sont montrés.');
	await expect(section(page)).not.toContainText('Régie lit');
	reponse = { sons: [], total: 0, tronque: false, en_lecture: false };
	await joue.annoncer({ type: 'bibliotheque' });
	await expect(section(page)).toHaveCount(0);
	await expect(page.locator('.liste.virtuelle')).toBeVisible();
});

test('« Voix » : dans la barre, sa page, son choix de rubrique', async ({ page }) => {
	const voix = element(0, { rayon: 'voix', id: 'v0', titre: 'Bonjour du potager' });
	const joue = await ouvrirRayon(page, { rayon: 'voix', elements: [voix], fiches: [fiche(voix)], reponses: { sons_trouves: dossiers(SONS()).reponses.sons_trouves } });
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Voix');
	await expect(page.getByRole('navigation').getByRole('link', { name: /^(Bruitages|Voix|Images)$/ })).toHaveText(['Bruitages', 'Voix', 'Images']);
	await expect(page.getByRole('navigation').getByRole('link', { name: 'Voix' })).toHaveAttribute('aria-current', 'page');
	await expect(trouves(page)).toHaveCount(1);
	await page.getByRole('complementary').getByRole('button', { name: /^Rubrique/ }).click();
	await expect(page.getByRole('menuitemradio')).toHaveText(['Musiques', 'Bruitages', 'Voix']);
	await page.getByRole('menuitemradio', { name: 'Bruitages' }).click();
	await expect.poll(() => demandes(joue, 'modifier_element')).toMatchObject([{ champ: { type: 'rayon', rayon: 'bruitage' } }]);
	await sansFauteGrave(page);
});

test('en fenêtre étroite, rien ne dépasse et la barre d’écoute reste en bas', async ({ page }) => {
	await page.setViewportSize({ width: 600, height: 560 });
	const long = son('Une très longue prise de pluie enregistrée sous la serre pendant tout un après-midi');
	await ouvrirRayon(page, { elements: rayonDe('musique', 3), reponses: { ...dossiers([long, ...SONS()], rayonDe('musique', 3)).reponses } });
	await expect(trouves(page)).toHaveCount(4);
	const [large, plein] = await page.locator('.bibliotheque > .gauche').evaluate((zone) => [zone.clientWidth, zone.scrollWidth]);
	expect(plein).toBe(large);
	await expect(trouves(page).first().getByRole('button', { name: /^Ajouter : Une très longue prise/ })).toBeInViewport();
	await capture(page, `sons-etroit-${process.env.REGIE_THEME ?? 'dark'}`);
});

test('en fenêtre étroite, le clavier ne passe pas sous la barre d’écoute', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	await ouvrirRayon(page, { elements: rayonDe('musique', 3), reponses: dossiers(gouttes(30), rayonDe('musique', 3)).reponses });
	await trouves(page).first().locator('.ligne-musique').focus();
	const sous: number[] = [];
	for (let rang = 0; rang < 12; rang += 1) {
		await page.keyboard.press('ArrowDown');
		sous.push(await page.evaluate(() => Math.round(document.activeElement!.getBoundingClientRect().bottom - document.querySelector('.barre-ecoute')!.getBoundingClientRect().top)));
	}
	await expect(ligne(page, 13).locator('.ligne-musique')).toBeFocused();
	expect(Math.max(...sous)).toBeLessThanOrEqual(0);
	await capture(page, `sons-clavier-etroit-${process.env.REGIE_THEME ?? 'dark'}`);
});

for (const [rayon, titre] of [['musique', 'Pluie sur la serre'], ['bruitage', 'Sécateur'], ['voix', 'Message du matin']] as const) test(`${rayon} : un clic choisit le son et montre sa fiche à droite sans le lire, même bibliothèque vide`, async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await ouvrirRayon(page, { rayon, elements: [], reponses: dossiers(SONS()).reponses });
	await expect(volet(page)).toHaveCount(0);
	await trouves(page).first().getByText(titre).click();
	await expect(titreVolet(page)).toHaveText(titre);
	await expect(volet(page)).toContainText('Sons de jardin');
	await expect(volet(page)).toContainText('Ajoute-le pour noter son auteur et sa licence.');
	await expect(volet(page)).toContainText('1 min 15');
	await expect(trouves(page).first().locator('.ligne-musique')).toHaveAttribute('aria-current', 'true');
	await expect(dans(volet(page), `Écouter ${titre}`)).toBeVisible();
	expect(await joues(page)).toEqual([]);
	// ▶ lance dans le volet ; sur la ligne il devient pause et arrête ce même lecteur.
	await ecouterSon(page, titre);
	await expect.poll(() => joues(page)).toEqual([titre]);
	await expect(dans(volet(page), 'Pause')).toBeVisible();
	await dans(section(page), `Arrêter « ${titre} »`).click();
	await expect.poll(() => joues(page)).toEqual([]);
	await expect(dans(volet(page), `Écouter ${titre}`)).toBeVisible();
	await dans(volet(page), `Écouter ${titre}`).click();
	await expect(dans(section(page), `Arrêter « ${titre} »`)).toBeVisible();
	expect(demandes(joue, 'prendre_sons')).toEqual([]);
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('choisir un élément enlève la fiche du son trouvé, et l’inverse : le son d’avant s’arrête', async ({ page }) => {
	const bibliotheque = rayonDe('musique', 3);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	const vu = elements(page).first();
	const premier = await elements(page).first().locator('b').innerText();
	await expect(titreVolet(page)).toHaveText(premier);
	await ecouterSon(page, 'Pluie sur la serre');
	await expect(titreVolet(page)).toHaveText('Pluie sur la serre');
	await expect(elements(page).and(page.locator('[aria-selected="true"]'))).toHaveCount(0);
	// Celui qui était choisi avant le son trouvé se reprend d'un clic.
	await vu.click();
	await expect(titreVolet(page)).toHaveText(premier);
	await expect(elements(page).first()).toHaveAttribute('aria-selected', 'true');
	await expect(section(page).locator('[aria-current]')).toHaveCount(0);
	await expect.poll(() => joues(page)).toEqual([]);
	await dans(volet(page), `Écouter ${premier}`).click();
	await expect.poll(() => joues(page)).toHaveLength(1);
	await trouves(page).first().getByText('Pluie sur la serre').click();
	await expect(titreVolet(page)).toHaveText('Pluie sur la serre');
	await expect.poll(() => joues(page)).toEqual([]);
});

test('« Ajouter » depuis la fiche : la fiche du nouvel élément prend la place, la recherche et le clavier restent', async ({ page }) => {
	const bibliotheque = rayonDe('musique', 2);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	// « le » garde aussi les éléments d'avant : le neuf n'est pas choisi faute d'autre.
	await recherche(page).fill('le');
	await trouves(page).first().getByText('Râteau lent').click();
	await dans(volet(page), 'Ajouter : Râteau lent').click();
	await expect(section(page)).toHaveCount(0);
	const neuf = elements(page).filter({ hasText: 'Râteau lent' });
	await expect(neuf).toHaveAttribute('aria-selected', 'true');
	await expect(neuf).toBeFocused();
	await expect(titreVolet(page)).toHaveText('Râteau lent');
	await expect(volet(page)).toContainText('Retirer de la bibliothèque');
	await expect(recherche(page)).toHaveValue('le');
});

test('« Ajouter » sur la ligne du son montré mène aussi à sa fiche ; vers une autre rubrique, le clavier ne se perd pas', async ({ page }) => {
	const bibliotheque = rayonDe('musique', 2);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	await trouves(page).first().getByText('Pluie sur la serre').click();
	await dans(section(page), 'Ajouter : Pluie sur la serre').click();
	await expect(elements(page).filter({ hasText: 'Pluie sur la serre' })).toHaveAttribute('aria-selected', 'true');
	await expect(titreVolet(page)).toHaveText('Pluie sur la serre');

	await trouves(page).first().getByText('Râteau lent').click();
	await dans(volet(page), 'Choisir où ajouter « Râteau lent »').click();
	await page.getByRole('menuitem', { name: 'Ajouter aux bruitages' }).click();
	await expect(titreVolet(page)).not.toHaveText('Râteau lent');
	await expect.poll(() => page.evaluate(() => document.activeElement !== document.body)).toBe(true);
});

test('un son absent de l’ordinateur : sa fiche le dit à la place du lecteur', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(SONS()).reponses });
	await trouves(page).last().getByText('Resté au loin').click();
	await expect(titreVolet(page)).toHaveText('Resté au loin');
	await expect(volet(page)).toContainText('Absent de cet ordinateur');
	await expect(volet(page).locator('.ecoute')).toHaveCount(0);
	expect(await joues(page)).toEqual([]);
	expect(demandes(joue, 'prendre_sons')).toEqual([]);
});

test('au clavier : les flèches passent d’une ligne à l’autre, Entrée va dans la fiche, Échap revient à la ligne', async ({ page }) => {
	const bibliotheque = rayonDe('musique', 3);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	await trouves(page).first().locator('.ligne-musique').focus();
	await page.keyboard.press('ArrowDown');
	const rateau = trouves(page).nth(1).locator('.ligne-musique');
	await expect(rateau).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(titreVolet(page)).toHaveText('Râteau lent');
	await expect(dans(volet(page), 'Écouter Râteau lent')).toBeFocused();
	expect(await joues(page)).toEqual([]);
	await page.keyboard.press('Escape');
	await expect(rateau).toBeFocused();
	// Entrée sur un élément pendant qu'un son est montré : le clavier entre dans sa fiche, pas dans celle qui part.
	await elements(page).first().focus();
	await page.keyboard.press('Delete');
	await expect(elements(page)).toHaveCount(3);
	await page.keyboard.press('Enter');
	await expect(titreVolet(page)).not.toHaveText('Râteau lent');
	await expect.poll(() => volet(page).evaluate((zone) => zone.contains(document.activeElement))).toBe(true);
});

test('en fenêtre étroite : la fiche du son s’ouvre par-dessus la liste, et la barre d’écoute le suit', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	const bibliotheque = rayonDe('musique', 3);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	const barre = page.locator('.barre-ecoute');
	await ecouterSon(page, 'Râteau lent');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(barre).toContainText('Râteau lent');
	await expect.poll(() => joues(page)).toEqual(['Râteau lent']);
	await capture(page, 'sons-volet-etroit');
	await trouves(page).first().getByText('Pluie sur la serre').click();
	const feuille = page.getByRole('dialog');
	await expect(feuille.getByRole('heading', { level: 2, name: 'Pluie sur la serre' })).toBeVisible();
	await expect.poll(() => joues(page)).toEqual([]);
	await feuille.getByRole('button', { name: 'Écouter Pluie sur la serre' }).click();
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	await capture(page, 'sons-volet-etroit-fiche');
	await page.keyboard.press('Escape');
	await expect(barre).toContainText('Pluie sur la serre');
	await expect(trouves(page).first().locator('.ligne-musique')).toBeFocused();
});

test('le son trouvé choisi et en lecture, à l’image', async ({ page }) => {
	await page.setViewportSize({ width: 1280, height: 800 });
	const bibliotheque = rayonDe('musique', 3);
	await ouvrirRayon(page, { elements: bibliotheque, reponses: dossiers(SONS(), bibliotheque).reponses });
	await ecouterSon(page, 'Râteau lent');
	await expect(dans(volet(page), 'Pause')).toBeVisible();
	await capture(page, `sons-volet${process.env.REGIE_THEME === 'light' ? '-clair' : ''}`);
});
