// Les trois rubriques de la bibliothèque : leurs quatre états, la liste, le clavier et l'écoute.
import { expect, test, type Page } from '@playwright/test';
import { demandes, element, fiche, ouvrirRayon, rayonDe } from './bibliothequeDonnees.ts';
import { retenir } from './bancJoue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const lignes = (page: Page) => page.getByRole('listbox').getByRole('option');
const choisie = (page: Page) => page.locator('[role=option][aria-selected=true]');
const recherche = (page: Page) => page.getByRole('search').getByRole('textbox');
const volet = (page: Page) => page.getByRole('complementary');
/** Les sons en train de jouer. */
const joues = (page: Page) => page.evaluate(() => [...document.querySelectorAll('audio')].filter(({ paused }) => !paused).map(({ src }) => src.split('?')[1]));

const RAYONS = [
	['musique', 'Musiques', '12 morceaux', 'Aucune musique pour'],
	['bruitage', 'Bruitages', '12 bruitages', 'Aucun bruitage pour'],
	['image', 'Images', '12 images', 'Aucune image pour'],
] as const;

for (const [rayon, titre, nombre, vide] of RAYONS) {
	test(`${titre} : remplie, puis relue sans se vider`, async ({ page }) => {
		const joue = await ouvrirRayon(page, { rayon });
		await expect(page.getByRole('heading', { level: 1 })).toHaveText(titre);
		await expect(page.getByText(nombre)).toBeVisible();
		await expect(lignes(page)).toHaveCount(12);
		await expect(page.getByRole('navigation').getByRole('link', { name: titre })).toHaveAttribute('aria-current', 'page');
		await expect(volet(page).getByRole('heading', { name: 'Où il sert' })).toBeVisible();
		await capture(page, `bibliotheque-${rayon}`);
		await sansFauteGrave(page);
		const lacher = await retenir(page, 'bibliotheque');
		await joue.annoncer({ type: 'bibliotheque' });
		await page.waitForTimeout(300);
		await expect(lignes(page)).toHaveCount(12);
		lacher();
	});

	test(`${titre} : vide, en cours, en erreur`, async ({ page }) => {
		await ouvrirRayon(page, { rayon, elements: [] });
		await expect(page.getByText(vide)).toBeVisible();
		await expect(page.getByRole('main').getByRole('button', { name: 'Ajouter' })).toBeVisible();
		await capture(page, `bibliotheque-${rayon}-vide`);
		await sansFauteGrave(page);

		const lacher = await retenir(page, 'bibliotheque');
		await page.reload();
		await expect(page.getByRole('main').getByText('Lecture en cours…')).toBeVisible();
		await capture(page, `bibliotheque-${rayon}-en-cours`);
		lacher();
		await expect(page.getByText(vide)).toBeVisible();

		await page.route('**/agir', (route) => (route.request().postDataJSON().type === 'bibliotheque' ? route.fulfill({ status: 400, json: { code: 'disque', message: 'Le dossier de Régie ne se lit pas.', reessayable: false } }) : route.fallback()));
		await page.reload();
		await expect(page.getByRole('main').getByText('Le dossier de Régie ne se lit pas.')).toBeVisible();
		await expect(bouton(page, 'Réessayer')).toBeVisible();
		await capture(page, `bibliotheque-${rayon}-erreur`);
		await sansFauteGrave(page);
	});
}

/** Du geste à l'image où `attendu` devient vrai. */
async function duree(page: Page, geste: 'click' | 'input', faire: () => Promise<unknown>, attendu: string): Promise<number> {
	const mesure = page.evaluate(([nom, expression]) => new Promise<number>((fini) => {
		const vrai = new Function(`return ${expression}`) as () => boolean;
		addEventListener(nom, ({ timeStamp }) => {
			const voir = () => requestAnimationFrame(() => { if (vrai()) requestAnimationFrame((fin) => fini(fin - timeStamp)); else voir(); });
			voir();
		}, { capture: true, once: true });
	}), [geste, attendu]);
	await faire();
	return mesure;
}

test('5 000 morceaux : peu de lignes dans la page, choisir et chercher sous 200 ms', async ({ page }) => {
	const elements = rayonDe('musique', 5000);
	await ouvrirRayon(page, { elements });
	await expect(page.getByText('5 000 morceaux')).toBeVisible();
	const enPage = () => page.locator('[role=option]').count();
	expect(await enPage()).toBeGreaterThan(10);
	expect(await enPage()).toBeLessThan(60);
	const choix = await duree(page, 'click', () => lignes(page).nth(6).click(), `document.querySelectorAll('[role=option]')[6].getAttribute('aria-selected') === 'true' && document.querySelector('.fiche h2').textContent === document.querySelectorAll('[role=option] b')[6].textContent`);
	const filtre = await duree(page, 'input', () => recherche(page).fill('verriere 4989'), `document.querySelectorAll('[role=option]').length === 1`);
	await expect(lignes(page)).toContainText('Sous la verrière 4989');
	console.log(`choisir ${Math.round(choix)} ms, chercher ${Math.round(filtre)} ms`);
	expect(choix).toBeLessThan(200);
	expect(filtre).toBeLessThan(200);
	await recherche(page).fill('');
	await lignes(page).first().focus();
	await page.keyboard.press('End');
	await expect(choisie(page)).toHaveAttribute('aria-posinset', '5000');
	await expect(choisie(page)).toBeFocused();
	expect(await enPage()).toBeLessThan(60);
});

test('chercher, filtrer, trier : tout vit dans l’adresse', async ({ page }) => {
	await ouvrirRayon(page);
	const noms = () => page.locator('[role=option] b').allTextContents();
	await expect(lignes(page)).toHaveCount(12);
	await recherche(page).fill('MAREE');
	await expect(lignes(page)).toHaveCount(1);
	await recherche(page).fill('pas de telle chose');
	await expect(page.getByText('Rien ne correspond.')).toBeVisible();
	await page.getByRole('main').getByRole('button').click();
	await expect(lignes(page)).toHaveCount(12);

	await page.getByRole('button', { name: 'Trier par : titre' }).click();
	await page.getByRole('menuitemradio', { name: 'Durée' }).click();
	const parDuree = await noms();
	await page.getByRole('button', { name: 'Filtres' }).click();
	await page.getByRole('menuitemcheckbox', { name: 'À régler' }).click();
	await page.getByRole('menuitemcheckbox', { name: 'calme' }).click();
	await expect(lignes(page)).toHaveCount(2);
	await page.keyboard.press('Escape');
	await lignes(page).nth(1).click();
	const [vues, nom] = [await noms(), await choisie(page).locator('b').textContent()];
	expect(parDuree.filter((un) => vues.includes(un))).toEqual(vues);
	await expect(page).toHaveURL(/regler=oui.*element=|element=.*regler=oui/);
	await page.reload();
	await expect(choisie(page).locator('b')).toHaveText(nom!);
	expect(await noms()).toEqual(vues);
});

test('l’alerte la plus grave se lit sur la ligne, les autres dans l’infobulle', async ({ page }) => {
	await ouvrirRayon(page);
	const ligne = page.getByRole('option', { name: /Verre dépoli/ });
	await expect(ligne).toContainText('Réclamation ouverte');
	await expect(ligne).toContainText('+2');
	await expect(ligne).not.toContainText('Crédit incomplet');
	await ligne.locator('.risque').hover();
	await expect(page.locator('.infobulle:popover-open')).toHaveText('Réclamation ouverte, Preuve à ajouter, Crédit incomplet');
	await capture(page, 'bibliotheque-infobulle');
});

test('clavier : flèches, Espace, Entrée, Échap', async ({ page }) => {
	const joue = await ouvrirRayon(page);
	await lignes(page).first().click();
	expect(await joues(page)).toEqual([]);
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('ArrowDown');
	await expect(lignes(page).nth(2)).toHaveAttribute('aria-selected', 'true');
	await expect(lignes(page).nth(2)).toBeFocused();
	const titre = (await choisie(page).locator('b').textContent())!;
	await expect(volet(page).getByRole('heading', { name: titre })).toBeVisible();

	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toHaveLength(1);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toHaveLength(0);

	await page.keyboard.press('Enter');
	await expect(bouton(page, 'Modifier : Titre')).toBeFocused();
	await page.keyboard.press('Escape');
	await expect(choisie(page)).toBeFocused();
	expect(demandes(joue, 'modifier_element')).toEqual([]);
});

test('Espace s’écrit dans un champ, et ne lance rien', async ({ page }) => {
	await ouvrirRayon(page);
	await recherche(page).click();
	await page.keyboard.type('le quai');
	await expect(recherche(page)).toHaveValue('le quai');
	await expect(lignes(page)).toHaveCount(1);
	expect(await joues(page)).toEqual([]);
});

test('deux morceaux lancés l’un après l’autre : un seul joue', async ({ page }) => {
	await ouvrirRayon(page);
	await page.evaluate(() => {
		const lances = new Set<HTMLMediaElement>();
		Object.assign(window, { ensemble: 0, lances });
		addEventListener('play', ({ target }) => {
			lances.add(target as HTMLMediaElement);
			const fenetre = window as unknown as { ensemble: number };
			// Un son retiré de la page peut continuer : il compte aussi.
			fenetre.ensemble = Math.max(fenetre.ensemble, [...lances].filter(({ paused }) => !paused).length);
		}, true);
	});
	for (const rang of [1, 4]) {
		await lignes(page).nth(rang).click();
		await page.keyboard.press('Space');
		await expect.poll(() => page.evaluate(() => document.querySelector('audio')!.currentTime)).toBeGreaterThan(0);
	}
	expect(await page.evaluate(() => { const { ensemble, lances } = window as unknown as { ensemble: number; lances: Set<unknown> }; return [ensemble, lances.size]; })).toEqual([1, 2]);
	// Passer au morceau suivant arrête le précédent, sans lancer le nouveau.
	await page.keyboard.press('ArrowDown');
	await expect.poll(() => page.evaluate(() => [...(window as unknown as { lances: Set<HTMLMediaElement> }).lances].filter(({ paused }) => !paused).length)).toBe(0);
	expect(await joues(page)).toEqual([]);
});

test('Suppr retire, choisit la suivante, et l’avis annule', async ({ page }) => {
	let restants = rayonDe('musique', 5);
	const joue = await ouvrirRayon(page, { elements: restants, reponses: {
		bibliotheque: () => restants,
		retirer_elements: ({ elements }: { elements: string[] }) => { restants = restants.filter(({ id }) => !elements.includes(id)); return { action: 'a1' }; },
		annuler: () => { restants = rayonDe('musique', 5); return { quoi: 'Retrait annulé' }; },
	} });
	await lignes(page).nth(1).click();
	const [nom, suivant] = [await lignes(page).nth(1).locator('b').textContent(), await lignes(page).nth(2).locator('b').textContent()];
	await page.keyboard.press('Delete');
	await joue.annoncer({ type: 'bibliotheque' });
	await expect(lignes(page)).toHaveCount(4);
	await expect(choisie(page).locator('b')).toHaveText(suivant!);
	await expect(choisie(page)).toBeFocused();
	expect(demandes(joue, 'retirer_elements')).toHaveLength(1);
	await expect(page.locator('.avis')).toContainText(nom!);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect(page.locator('.avis')).toContainText('Retrait annulé');
	await joue.annoncer({ type: 'bibliotheque' });
	await expect(lignes(page)).toHaveCount(5);
	expect(demandes(joue, 'annuler')).toHaveLength(1);
});

test('partir pendant un retrait : la réponse en retard ne touche pas à l’écran suivant', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await ouvrirRayon(page);
	const lacher = await retenir(page, 'retirer_elements');
	await lignes(page).nth(1).click();
	await page.keyboard.press('Delete');
	await page.getByRole('navigation').getByRole('link', { name: 'Toutes' }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Toutes');
	lacher();
	await expect(page.locator('.avis')).toContainText('est retiré de la bibliothèque');
	await page.waitForTimeout(600);
	expect(new URL(page.url()).hash).toBe('#/videos/toutes');
	expect(erreurs).toEqual([]);
	expect(demandes(joue, 'retirer_elements')).toHaveLength(1);
});

test('sur une petite carte, l’alerte se lit en entier et tient dans la carte', async ({ page }) => {
	await ouvrirRayon(page, { rayon: 'image' });
	await expect(lignes(page).locator('.risque').first()).toBeVisible();
	expect(await lignes(page).evaluateAll((cartes) => cartes.filter((carte) => {
		const bord = carte.getBoundingClientRect();
		const suivante = cartes.map((autre) => autre.getBoundingClientRect().top).filter((haut) => haut > bord.top);
		return [...carte.querySelectorAll('.risque, .risque span')].some((texte) => texte.scrollWidth > texte.clientWidth || texte.getBoundingClientRect().right > bord.right + 1 || texte.getBoundingClientRect().bottom > Math.min(...suivante));
	}).map(({ textContent }) => textContent))).toEqual([]);
});

test('retirer ce qui sert encore : Régie refuse, et montre les vidéos', async ({ page }) => {
	const vu = element(2);
	await ouvrirRayon(page, { elements: [vu], fiches: [fiche(vu)], refus: { retirer_elements: { code: 'demande_invalide', message: "2 vidéos s'en servent encore. Remplace-le dans ces vidéos, puis recommence.", reessayable: false } } });
	await lignes(page).first().click();
	await page.keyboard.press('Backspace');
	const fenetre = page.getByRole('dialog', { name: 'Encore dans une vidéo' });
	await expect(fenetre).toContainText("2 vidéos s'en servent encore. Remplace-le dans ces vidéos, puis recommence.");
	await expect(fenetre.getByRole('link')).toHaveText(['Le pain sans pétrir', 'Trois nœuds à connaître']);
	await expect(fenetre.getByRole('link').first()).toHaveAttribute('href', '#/video/v1');
	await capture(page, 'bibliotheque-retrait-refuse');
	await sansFauteGrave(page);
	await page.keyboard.press('Escape');
	await expect(fenetre).toHaveCount(0);
	await expect(lignes(page)).toHaveCount(1);
});

test('une annonce relit sans vider l’écran, sans arrêter le son ni perdre la saisie', async ({ page }) => {
	const joue = await ouvrirRayon(page);
	await lignes(page).first().click();
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toHaveLength(1);
	await expect(volet(page).getByRole('heading', { name: 'Où il sert' })).toBeVisible();
	await bouton(page, 'Modifier : Titre').click();
	const champ = page.getByRole('textbox', { name: 'Titre' });
	await champ.fill('Un titre en route');
	const avant = [demandes(joue, 'bibliotheque').length, demandes(joue, 'element').length];
	// La liste ne doit manquer dans aucune image, pas seulement à la fin.
	await page.evaluate(() => {
		Object.assign(window, { vides: 0 });
		const voir = () => { if (document.querySelectorAll('[role=option]').length === 0 || !document.querySelector('.ou-il-sert, .fiche dl')) (window as unknown as { vides: number }).vides += 1; requestAnimationFrame(voir); };
		voir();
	});
	await joue.annoncer({ type: 'bibliotheque' });
	await expect.poll(() => [demandes(joue, 'bibliotheque').length > avant[0], demandes(joue, 'element').length > avant[1]]).toEqual([true, true]);
	await page.waitForTimeout(200);
	await expect(champ).toHaveValue('Un titre en route');
	await expect(champ).toBeFocused();
	expect(await page.evaluate(() => (window as unknown as { vides: number }).vides)).toBe(0);
	expect(await joues(page)).toHaveLength(1);
	expect(demandes(joue, 'modifier_element')).toEqual([]);
});

test('fenêtre étroite : un clic ouvre la fiche, Espace écoute sous la liste', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	await ouvrirRayon(page);
	await expect(lignes(page)).toHaveCount(12);
	await expect(volet(page)).toHaveCount(0);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toHaveLength(1);
	await lignes(page).nth(3).click();
	const fenetre = page.getByRole('dialog', { name: 'Musique choisie' });
	await expect(fenetre.getByRole('heading', { name: 'Où il sert' })).toBeVisible();
	expect(await joues(page)).toEqual([]);
	await page.keyboard.press('Space');
	await expect.poll(() => joues(page)).toHaveLength(1);
	await capture(page, 'bibliotheque-640-fiche');
	await sansFauteGrave(page);
	await page.keyboard.press('Escape');
	await expect(fenetre).toHaveCount(0);
	await expect(choisie(page)).toBeFocused();
});
