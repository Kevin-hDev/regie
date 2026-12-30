// Les onglets de la fenêtre : plusieurs pages ouvertes, chacune avec son dossier, son passé et sa place.
import { expect, test, type Page } from './page.ts';
import type { SourceVue } from '../ecrans/plateforme/contrat/SourceVue.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { demarrage } from './bancJoue.ts';
import { EN_COURS, affiches, atelier, lot, video } from './donneesEcrans.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { FAIT, banc as bancVideo, bouton, detail, jouer, lecture } from './videoDonnees.ts';

const COMMANDE = process.platform === 'darwin' ? 'Meta' : 'Control';
const source = (id: string, nom: string) => ({ id, nom, decoupe: 'dossier', lieu: `/Films/${nom}`, presente: true, videos: 3, usage: 'videos', sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } }) as SourceVue;
const SOURCES = [source('s', 'Cuisine'), source('t', 'Jardin')];
const PRETE = EN_COURS('prete');
const VIDEOS = [video(1, { etape: PRETE }), video(2, { etape: PRETE }), video(3, { source: 't', etape: PRETE })];

const rangee = (page: Page) => page.getByRole('navigation', { name: 'Onglets', exact: true });
const onglets = (page: Page) => rangee(page).getByRole('listitem');
const choisi = (page: Page) => rangee(page).locator('[aria-current="page"]');
const croix = (page: Page, nom: string) => rangee(page).getByRole('button', { name: `Fermer l'onglet : ${nom}`, exact: true });
const plus = (page: Page) => rangee(page).getByRole('button', { name: 'Nouvel onglet' });
const rubrique = (page: Page, nom: string) => page.getByRole('navigation', { name: 'Rubriques' }).getByRole('link', { name: nom });
const titre = (page: Page) => page.getByRole('main').or(page.locator('.corps')).getByRole('heading', { level: 1 }).first();
const dossier = (page: Page) => page.getByRole('navigation', { name: 'Rubriques' }).getByRole('button', { name: /^Dossier : / });

async function banc(page: Page, { videos = VIDEOS as VideoVue[], sources = SOURCES } = {}) {
	await affiches(page);
	const vues = { videos, sources };
	const joue = await bancVideo(page, {
		demarrage: () => demarrage(atelier({ sources: vues.sources })), videos: () => vues.videos, questions: [], rechercher: [], renommer: FAIT,
		video: ({ video: id }: { video: string }) => { const vue = vues.videos.find((une) => une.id === id)!; const lu = detail('vertical', { id, titre: vue.titre }); return { ...lu, vue: { ...lu.vue, ...vue } }; },
	});
	return { ...joue, vues };
}

const CLE = 'regie-preferences';
/** Ce que l'appli avait retenu avant de s'ouvrir. */
const poser = (page: Page, valeurs: Record<string, string>) => page.addInitScript(({ cle, valeurs }) => {
	if (sessionStorage.getItem('pose')) return;
	sessionStorage.setItem('pose', '1');
	const garde = JSON.parse(localStorage.getItem(cle) ?? '{"version":1,"valeurs":{}}') as { valeurs: object };
	localStorage.setItem(cle, JSON.stringify({ ...garde, valeurs: { ...garde.valeurs, ...valeurs } }));
}, { cle: CLE, valeurs });

test('ouvrir, choisir et fermer à la souris : la place va à droite, sinon à gauche', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await page.goto('/');
	await expect(onglets(page)).toHaveText(['Accueil']);
	await plus(page).click();
	await rubrique(page, 'Prêtes').click();
	await plus(page).click();
	await rubrique(page, 'Calendrier').click();
	await expect(onglets(page)).toHaveText(['Accueil', 'Prêtes', 'Calendrier']);
	await expect(choisi(page)).toHaveText('Calendrier');
	await onglets(page).nth(1).getByRole('button').first().click();
	await expect(titre(page)).toHaveText('Prêtes');
	await expect(page).toHaveURL(/#\/videos\/pretes$/);
	expect(await onglets(page).locator('.coupe').evaluateAll((noms) => noms.filter((nom) => nom.scrollWidth > nom.clientWidth).length), 'la place ne manque pas : aucun nom coupé').toBe(0);
	await capture(page, 'onglets-fenetre');
	await sansFauteGrave(page);
	await croix(page, 'Prêtes').click();
	await expect(onglets(page)).toHaveText(['Accueil', 'Calendrier']);
	await expect(choisi(page)).toHaveText('Calendrier');
	await expect(choisi(page)).toBeFocused();
	await croix(page, 'Calendrier').click();
	await expect(choisi(page)).toHaveText('Accueil');
	await expect(titre(page)).toHaveText('Accueil');
	expect(erreurs).toEqual([]);
});

test('au clavier : ouvrir, passer de l’un à l’autre, fermer, même depuis un champ, jamais derrière une boîte', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/toutes');
	const champ = page.getByRole('main').or(page.locator('.corps')).getByRole('search').first().getByRole('textbox');
	await champ.fill('pain');
	await champ.press(`${COMMANDE}+t`);
	await expect(onglets(page)).toHaveCount(2);
	await expect(choisi(page)).toHaveText('Accueil');
	await page.keyboard.press('Control+Tab');
	await expect(choisi(page)).toHaveText('Toutes');
	await expect(champ).toHaveValue('pain');
	await page.keyboard.press('Control+Shift+Tab');
	await expect(choisi(page)).toHaveText('Accueil');
	await page.keyboard.press(`${COMMANDE}+w`);
	await expect(onglets(page)).toHaveText(['Toutes']);

	await page.keyboard.press(`${COMMANDE}+t`);
	await choisi(page).focus();
	await page.keyboard.press('Delete');
	await expect(onglets(page)).toHaveText(['Toutes']);
	await expect(choisi(page)).toBeFocused();

	await titre(page).click();
	await page.keyboard.press('?');
	const feuille = page.getByRole('dialog');
	await expect(feuille).toContainText('Nouvel onglet');
	await page.keyboard.press(`${COMMANDE}+t`);
	await expect(onglets(page)).toHaveCount(1);
});

test('Retour et suivant restent dans l’onglet, par les flèches comme par le navigateur', async ({ page }) => {
	await banc(page);
	await page.goto('/');
	await rubrique(page, 'Prêtes').click();
	await rubrique(page, 'Calendrier').click();
	await plus(page).click();
	await expect(titre(page)).toHaveText('Accueil');
	// Un onglet neuf n'a pas de page d'avant : rien ne bouge, surtout pas l'autre onglet.
	await page.getByRole('button', { name: 'Précédent', exact: true }).click();
	await expect(onglets(page)).toHaveText(['Calendrier', 'Accueil']);
	for (let fois = 0; fois < 3; fois += 1) {
		await page.evaluate(() => { history.back(); });
		await page.waitForTimeout(80);
		await expect(onglets(page)).toHaveText(['Calendrier', 'Accueil']);
		await expect(page).toHaveURL(/#\/accueil$/);
	}
	await rubrique(page, 'Idées').click();
	await rubrique(page, 'Chiffres').click();
	await page.goBack();
	await expect(titre(page)).toHaveText('Idées');
	await page.goForward();
	await expect(titre(page)).toHaveText('Chiffres');
	await page.goBack();
	await page.goBack();
	await expect(onglets(page)).toHaveText(['Calendrier', 'Accueil']);

	await onglets(page).first().getByRole('button').first().click();
	await page.goBack();
	await expect(onglets(page)).toHaveText(['Prêtes', 'Accueil']);
	await page.getByRole('button', { name: 'Précédent', exact: true }).click();
	await expect(titre(page)).toHaveText('Accueil');
	await page.getByRole('button', { name: 'Suivant', exact: true }).click();
	await page.getByRole('button', { name: 'Suivant', exact: true }).click();
	await expect(page).toHaveURL(/#\/calendrier$/);
	await expect(onglets(page)).toHaveText(['Calendrier', 'Accueil']);
});

test('chaque onglet a son dossier, et un onglet neuf reprend celui d’où l’on vient', async ({ page }) => {
	const { vues, annoncer } = await banc(page);
	await page.goto('/#/videos/pretes');
	await dossier(page).click();
	await page.getByRole('menuitemradio', { name: 'Jardin' }).click();
	await expect(onglets(page)).toHaveText(['Prêtes Jardin']);
	await plus(page).click();
	await expect(dossier(page)).toHaveText('Jardin');
	await dossier(page).click();
	await page.getByRole('menuitemradio', { name: 'Cuisine' }).click();
	await expect(onglets(page)).toHaveText(['Prêtes Jardin', 'Accueil Cuisine']);
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes2');
	await rubrique(page, 'Prêtes').click();
	await page.getByRole('option').first().dblclick();
	await expect(choisi(page)).toHaveText('Le pain sans pétrir Cuisine');
	await page.mouse.move(600, 500);
	for (const largeur of [1280, 900]) {
		await page.setViewportSize({ width: largeur, height: 800 });
		await capture(page, `onglets-fenetre-dossiers-${largeur}`);
		await sansFauteGrave(page);
	}
	await page.goBack();
	await page.goBack();
	await expect(onglets(page)).toHaveText(['Prêtes Jardin', 'Accueil Cuisine']);
	await onglets(page).first().getByRole('button').first().click();
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes1');
	await onglets(page).last().getByRole('button').first().click();

	// Le dossier de l'onglet qui dort s'en va : il montre alors tous les dossiers.
	vues.sources = [...SOURCES.slice(0, 1), source('u', 'Atelier')];
	await annoncer({ type: 'atelier' });
	await expect(onglets(page)).toHaveText(['Prêtes', 'Accueil Cuisine']);
	await onglets(page).first().getByRole('button').first().click();
	await expect(dossier(page)).toHaveText('Tous les dossiers');
	await expect(rubrique(page, 'Prêtes')).toHaveText('Prêtes3');
});

test('un lancement rend les onglets, leurs dossiers et celui qu’on regardait', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/pretes');
	await dossier(page).click();
	await page.getByRole('menuitemradio', { name: 'Jardin' }).click();
	await plus(page).click();
	await rubrique(page, 'Calendrier').click();
	await onglets(page).first().getByRole('button').first().click();
	// Une fenêtre rouverte n'a plus ni adresse ni passé.
	await page.goto('about:blank');
	await page.goto('/');
	await expect(onglets(page)).toHaveText(['Prêtes Jardin', 'Calendrier Jardin']);
	await expect(choisi(page)).toHaveText('Prêtes Jardin');
	await expect(page).toHaveURL(/#\/videos\/pretes$/);
	await page.getByRole('button', { name: 'Précédent', exact: true }).click();
	await expect(titre(page)).toHaveText('Prêtes');
	// Changer de langue recharge la page : l'adresse affichée l'emporte.
	await rubrique(page, 'Idées').click();
	await page.reload();
	await expect(onglets(page)).toHaveText(['Idées Jardin', 'Calendrier Jardin']);
});

test('le dossier choisi avant les onglets remplit le premier, une seule fois', async ({ page }) => {
	await banc(page);
	await poser(page, { dossier: 't' });
	await page.goto('/#/videos/pretes');
	await expect(onglets(page)).toHaveText(['Prêtes Jardin']);
	expect(await page.evaluate((cle) => (JSON.parse(localStorage.getItem(cle)!) as { valeurs: object }).valeurs, CLE)).not.toHaveProperty('dossier');
});

test('une liste d’onglets abîmée ne bloque pas l’ouverture', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await poser(page, { onglets: '{"version":1,"onglets":[{"adresse":"javascript:alert(1)"},7' });
	await page.goto('/');
	await expect(onglets(page)).toHaveText(['Accueil']);
	expect(erreurs).toEqual([]);
});

test('une vidéo changée dans un onglet l’est dans l’autre ; retirée, son onglet le dit', async ({ page }) => {
	const { vues, annoncer } = await banc(page);
	await page.goto('/#/video/v1');
	await expect(choisi(page)).toHaveText('Le pain sans pétrir');
	await plus(page).click();
	await page.evaluate(() => { location.hash = '#/video/v1'; });
	await expect(onglets(page)).toHaveText(['Le pain sans pétrir', 'Le pain sans pétrir']);
	const change = { type: 'videos', videos: null } as const;
	vues.videos = [video(1, { etape: PRETE, titre: 'Le pain au levain' }), ...VIDEOS.slice(1)];
	await annoncer(change);
	await expect(onglets(page)).toHaveText(['Le pain au levain', 'Le pain au levain']);
	await onglets(page).first().getByRole('button').first().click();
	await expect(titre(page)).toContainText('Le pain au levain');

	await onglets(page).last().getByRole('button').first().click();
	await rubrique(page, 'Prêtes').click();
	vues.videos = VIDEOS.slice(1);
	await annoncer(change);
	await expect(onglets(page)).toHaveText(['Vidéo introuvable', 'Prêtes']);
});

test('changer d’onglet arrête la lecture, même vers la même vidéo ; au retour, la seconde est rendue, sans repartir', async ({ page }) => {
	await banc(page);
	await page.goto('/#/video/v1');
	await plus(page).click();
	await page.evaluate(() => { location.hash = '#/video/v1'; });
	await expect(onglets(page)).toHaveCount(2);
	await onglets(page).first().getByRole('button').first().click();
	await jouer(page);
	await page.evaluate(() => { document.querySelector('video')!.currentTime = 6; });
	await bouton(page, 'Lire').first().click();
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(6.2);
	const media = (await page.$('video'))!;
	const quitte = (await lecture(page)).instant;
	await onglets(page).last().getByRole('button').first().click();
	await jouer(page);
	expect(await media.evaluate((video) => (video as HTMLVideoElement).paused)).toBe(true);
	expect(await lecture(page)).toEqual({ instant: 0, arretee: true });
	await onglets(page).first().getByRole('button').first().click();
	await jouer(page);
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThanOrEqual(quitte);
	expect((await lecture(page)).instant).toBeLessThan(quitte + 2);
	expect((await lecture(page)).arretee).toBe(true);
});

test('au retour, la liste est à la même hauteur ; une page nouvelle repart du haut', async ({ page }) => {
	await banc(page, { videos: lot(80, { etape: PRETE }) });
	await page.goto('/#/videos/toutes');
	const liste = page.locator('.liste.virtuelle.defile');
	const hauteur = () => liste.evaluate((zone) => Math.round(zone.scrollTop));
	await expect(liste.getByRole('option').first()).toBeVisible();
	await liste.evaluate((zone) => { zone.scrollTop = 1300; });
	await expect.poll(hauteur).toBe(1300);
	await plus(page).click();
	await expect(titre(page)).toHaveText('Accueil');
	await onglets(page).first().getByRole('button').first().click();
	await expect.poll(hauteur).toBe(1300);
	await page.waitForTimeout(400);
	expect(await hauteur()).toBe(1300);
	await rubrique(page, 'Prêtes').click();
	await expect(titre(page)).toHaveText('Prêtes');
	await expect.poll(hauteur).toBe(0);
	await onglets(page).last().getByRole('button').first().click();
	await onglets(page).first().getByRole('button').first().click();
	await expect(liste.getByRole('option').first()).toBeVisible();
	await page.waitForTimeout(400);
	expect(await hauteur()).toBe(0);
});

test('⌘ clic, clic du milieu et menu d’une vidéo ouvrent à côté, sans y aller', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/toutes');
	await rubrique(page, 'Calendrier').click({ modifiers: [COMMANDE] });
	await rubrique(page, 'Idées').click({ button: 'middle' });
	await expect(onglets(page)).toHaveText(['Toutes', 'Calendrier', 'Idées']);
	await expect(titre(page)).toHaveText('Toutes');
	const ligne = page.getByRole('option').first();
	await ligne.click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Ouvrir dans un nouvel onglet' }).click();
	await expect(onglets(page)).toHaveText(['Toutes', 'Calendrier', 'Idées', 'Le pain sans pétrir']);
	await expect(titre(page)).toHaveText('Toutes');
	// Dans une liste, ⌘ clic garde son sens : choisir plusieurs lignes.
	await ligne.click({ modifiers: [COMMANDE] });
	await expect(onglets(page)).toHaveCount(4);
});

test('vingt onglets, pas un de plus : c’est dit, et la rangée tient jusqu’à 600 px', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await page.goto('/#/video/v1');
	for (let rang = 1; rang < 20; rang += 1) await plus(page).click();
	await expect(onglets(page)).toHaveCount(20);
	await plus(page).click();
	await expect(page.getByRole('status').filter({ hasText: "Vingt onglets sont ouverts, c'est le maximum. Ferme-en un d'abord." })).toBeVisible();
	await page.keyboard.press(`${COMMANDE}+t`);
	await rubrique(page, 'Calendrier').click({ modifiers: [COMMANDE] });
	await expect(onglets(page)).toHaveCount(20);
	await capture(page, 'onglets-fenetre-vingt');
	for (const largeur of [900, 600]) {
		await page.setViewportSize({ width: largeur, height: 800 });
		for (const bout of ['last', 'first'] as const) {
			await onglets(page)[bout]().getByRole('button').first().click();
			const dedans = async (quoi: ReturnType<typeof plus>) => { const { x, width } = (await quoi.boundingBox())!; return x >= 0 && x + width <= largeur; };
			await expect.poll(() => dedans(choisi(page))).toBe(true);
			expect(await dedans(plus(page))).toBe(true);
			// Rien ne passe sous les boutons du système ni sous les commandes de la fenêtre.
			const fin = await page.locator('.fenetre').evaluate((commandes) => commandes.getBoundingClientRect().right);
			expect((await rangee(page).getByRole('list').boundingBox())!.x).toBeGreaterThanOrEqual(largeur > 860 ? 0 : fin);
			await capture(page, `onglets-fenetre-vingt-${largeur}-${bout}`);
		}
		// Un nom coupé se lit en entier au survol.
		await page.mouse.move(0, 0);
		await onglets(page).first().hover();
		await expect(page.getByRole('tooltip')).toHaveText('Le pain sans pétrir');
		await sansFauteGrave(page);
	}
	expect(erreurs).toEqual([]);
});

test('sur Mac, le dernier onglet laisse la touche au menu et n’a pas de croix', async ({ page }) => {
	test.skip(process.platform !== 'darwin');
	await banc(page);
	await page.goto('/#/videos/pretes');
	await expect(onglets(page)).toHaveCount(1);
	await expect(croix(page, 'Prêtes')).toHaveCount(0);
	await page.evaluate(() => { addEventListener('keydown', (evenement) => { setTimeout(() => { document.title = String(evenement.defaultPrevented); }); }); });
	await page.keyboard.press('Meta+w');
	await expect(page).toHaveTitle('false');
	await expect(onglets(page)).toHaveText(['Prêtes']);
	await plus(page).click();
	await page.keyboard.press('Meta+w');
	await expect(page).toHaveTitle('true');
	await expect(onglets(page)).toHaveText(['Prêtes']);
});

test('un titre en cours de frappe s’enregistre quand le clavier change d’onglet', async ({ page }) => {
	for (const touche of [`${COMMANDE}+t`, 'Control+Tab', `${COMMANDE}+w`]) {
		const { demandes } = await banc(page);
		await page.goto('/#/video/v1');
		await page.reload();
		await rubrique(page, 'Calendrier').click({ modifiers: [COMMANDE] });
		await bouton(page, 'Changer le titre').click();
		await page.getByRole('textbox', { name: 'Titre de la vidéo' }).fill('Pain maison');
		await page.keyboard.press(touche);
		await expect.poll(() => demandes.filter(({ type }) => type === 'renommer').length, touche).toBe(1);
		await page.evaluate(() => { localStorage.clear(); });
		await page.unrouteAll();
	}
});

test('la touche qui ferme, tenue, laisse la fenêtre ouverte', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/pretes');
	await plus(page).click();
	await expect(onglets(page)).toHaveCount(2);
	const touche = (repeat: boolean) => page.evaluate(([meta, tenue]) => {
		const frappe = new KeyboardEvent('keydown', { key: 'w', metaKey: meta, ctrlKey: !meta, repeat: tenue, bubbles: true, cancelable: true });
		document.body.dispatchEvent(frappe);
		return frappe.defaultPrevented;
	}, [COMMANDE === 'Meta', repeat] as const);
	expect(await touche(false)).toBe(true);
	await expect(onglets(page)).toHaveCount(1);
	expect(await touche(true)).toBe(true);
	await expect(onglets(page)).toHaveCount(1);
});

test('un dossier de sons ne compte pas dans le nom des onglets', async ({ page }) => {
	await banc(page, { sources: [SOURCES[0]!, { ...source('m', 'Musiques'), usage: 'sons', videos: 0, sons: 9 }] });
	await poser(page, { dossier: SOURCES[0]!.id });
	await page.goto('/#/videos/pretes');
	await expect(onglets(page)).toHaveText(['Prêtes']);
});
