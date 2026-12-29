// « Dans tes dossiers » dans la Bibliothèque : un clic écoute et n'ajoute jamais. Dans une vidéo : sonsVideo.spec.ts.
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

test('la section suit la liste : un clic écoute sans ajouter, un seul son à la fois, Espace arrête', async ({ page }) => {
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

	await trouves(page).first().getByText('Pluie sur la serre').click();
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toEqual([]);
	await page.keyboard.press('Space');
	// Plus rien ne joue : Espace revient au son de la fiche, comme avant.
	await expect.poll(() => joues(page)).toEqual(['2']);
	await bouton(page, 'Écouter « Râteau lent »').click();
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
	await ligne(page, 3).locator('.ligne-musique').click();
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
	await trouves(page).first().getByText('Pluie sur la serre').click();
	await expect(bouton(page, 'Arrêter « Pluie sur la serre »')).toBeVisible();
	await recherche(page).fill('zzz');
	await expect(section(page)).toHaveCount(0);
	expect(await joues(page)).toEqual([]);
	await recherche(page).fill('');
	await expect(bouton(page, 'Écouter « Pluie sur la serre »')).toBeVisible();
	await trouves(page).first().getByText('Pluie sur la serre').click();
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
});

test('sans aucune fiche, Espace arrête et reprend le son trouvé ; avant toute écoute, il garde son sens', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(SONS()).reponses });
	await bouton(page, 'Écouter « Pluie sur la serre »').focus();
	await page.keyboard.press('Space');
	await expect(bouton(page, 'Arrêter « Pluie sur la serre »')).toBeVisible();
	await bouton(page, 'Ajouter : Râteau lent').focus();
	await page.keyboard.press('Space');
	await expect(bouton(page, 'Écouter « Pluie sur la serre »')).toBeVisible();
	expect(await joues(page)).toEqual([]);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	expect(demandes(joue, 'prendre_sons')).toEqual([]);
});

test('un double-clic écoute, sans ajouter', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [], reponses: dossiers(SONS()).reponses });
	await trouves(page).first().getByText('Pluie sur la serre').dblclick();
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	await bouton(page, 'Ajouter : Râteau lent').click();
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
