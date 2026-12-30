// Les écrans des vidéos, avec un banc joué.
import { expect, test, type Page, type Request } from './page.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { bancJoue, demarrage, retenir } from './bancJoue.ts';
import { EN_COURS, affiches, annonces, atelier, lot, proposition, video } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const MELANGE: VideoVue[] = [
	video(1, { etape: EN_COURS('montage'), fichier: 'aucun', mesures: null, affiche: null, manque: [{ quoi: 'video', etape: 'montage', maintenant: true }] }),
	video(2, { manque: [{ quoi: 'couverture', etape: 'finition', maintenant: true }, { quoi: 'legende', etape: 'finition', maintenant: true }] }),
	video(3, { retours_ouverts: 2 }),
	video(4, { etape: EN_COURS('prete') }),
	video(5, { fichier: 'introuvable' }),
	video(6, { fichier: 'source_absente' }),
	video(7, { etape: EN_COURS('script'), fichier: 'en_ecriture' }),
	video(8, { etape: { type: 'publiee' } }),
	video(9, { etape: { type: 'a_trier' } }),
	video(10, { etape: { type: 'abandonnee' } }),
	video(11, { etape: EN_COURS('idee'), fichier: 'dans_le_nuage' }),
];

async function banc(page: Page, videos = MELANGE) {
	await affiches(page);
	return bancJoue(page, {
		demarrage: demarrage(atelier()), videos, travaux: [], classer: { action: 'c1' }, retirer_videos: { action: 'r1' }, retirer_montages: { action: 'm1' }, monter: { action: 'm2' },
		annuler: { id: 'c1', le: '', quoi: 'Étape changée', video: null, par: 'utilisateur', annulable: false },
	});
}

/** Laisse partir la réponse retenue sur ce fichier, puis le temps que l'écran la dessine. */
async function apresReponse(page: Page, nom: string, repondre: () => void) {
	const tardive = page.waitForResponse((reponse) => reponse.request().postData()?.includes(nom) ?? false);
	repondre();
	await (await tardive).finished();
	await page.evaluate(() => new Promise((suite) => { requestAnimationFrame(() => requestAnimationFrame(suite)); }));
}

const lignes = (page: Page) => page.getByRole('main').getByRole('option');
const ligne = (page: Page, titre: string) => lignes(page).filter({ hasText: titre });
const classements = (demandes: { type: string }[]) => demandes.filter(({ type }) => type === 'classer');

test('la liste, la grille et les colonnes, et le choix se garde', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	await expect(ligne(page, 'Le pain sans pétrir')).toContainText('Pas encore de vidéo');
	await capture(page, 'videos-liste');
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: "Grille d'affiches" }).click();
	await expect(lignes(page)).toHaveCount(7);
	await capture(page, 'videos-grille');
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: 'Colonnes par étape' }).click();
	await expect(page.getByRole('region', { name: 'En ligne' }).getByRole('option')).toHaveCount(1);
	await expect(page.getByRole('region', { name: 'Finition' }).getByRole('option')).toHaveCount(4);
	// La prête garde sa colonne, sans compter dans « À finir ».
	await expect(page.getByRole('region', { name: 'Prête' }).getByRole('option')).toHaveCount(1);
	// Les cinq étapes se lisent en entier, sans défiler.
	const zone = (await page.locator('.colonnes').boundingBox())!;
	const cinquieme = (await page.getByRole('region', { name: 'Prête' }).boundingBox())!;
	expect(cinquieme.x + cinquieme.width).toBeLessThanOrEqual(zone.x + zone.width);
	await capture(page, 'videos-colonnes');
	await sansFauteGrave(page);
	await page.reload();
	await expect(page.getByRole('radio', { name: 'Colonnes par étape' })).toHaveAttribute('aria-checked', 'true');
	expect(erreurs).toEqual([]);
});

test('chaque état de fichier a ses mots et dit quoi faire', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/finir');
	const etats = [
		['Le pain sans pétrir', 'Pas encore de vidéo', 'Exporte ta vidéo'],
		['Réparer une lampe', 'Fichier introuvable', 'déplacé ou effacé'],
		['Le potager en hiver', 'Dossier absent', 'Branche le disque'],
		['Dessiner une main', "En cours d'écriture", "Attends la fin de l'export"],
		['partie 11', 'Pas encore sur cet ordinateur', 'Télécharge-le'],
	];
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	for (const [titre, mot, quoiFaire] of etats) {
		await ligne(page, titre).click();
		await expect(ligne(page, titre)).toContainText(mot);
		await expect(apercu).toContainText(quoiFaire);
	}
	await capture(page, 'videos-fichier-absent');
	await ligne(page, 'Ranger son atelier').click();
	await expect(apercu).not.toContainText('Fichier introuvable');
});

test('cliquer regarde, cocher choisit, et Entrée ouvre', async ({ page }) => {
	await banc(page, lot(20));
	await page.goto('/#/videos/finir');
	const choisies = page.getByRole('main').getByRole('option', { selected: true });
	const regardee = page.locator('[role="option"][aria-current="true"]');
	const barre = page.getByRole('toolbar', { name: 'Actions' });
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	await expect(apercu).toBeVisible();
	await lignes(page).nth(1).click();
	await expect(regardee).toHaveAttribute('data-rang', '1');
	await expect(choisies).toHaveCount(0);
	await expect(barre).toHaveCount(0);
	// Comme dans le Finder : la vidéo regardée ouvre la suite, ⌘ en ajoute une.
	await lignes(page).nth(4).click({ modifiers: ['Shift'] });
	await expect(choisies).toHaveCount(4);
	await lignes(page).nth(6).click({ modifiers: ['ControlOrMeta'] });
	await expect(choisies).toHaveCount(5);
	await expect(barre).toContainText('5 vidéos choisies');
	// On garde sous les yeux la vidéo regardée pendant qu'on en coche d'autres.
	await expect(regardee).toHaveAttribute('data-rang', '1');
	await expect(apercu).toBeVisible();
	await capture(page, 'videos-selection');
	// Regarder une autre vidéo ne perd pas ce qu'on a coché.
	await lignes(page).nth(8).click();
	await expect(choisies).toHaveCount(5);
	await barre.getByRole('checkbox', { name: 'Tout choisir' }).click();
	await expect(choisies).toHaveCount(20);
	await page.keyboard.press('Escape');
	await expect(choisies).toHaveCount(20);
	await barre.getByRole('checkbox', { name: 'Tout choisir' }).click();
	await expect(choisies).toHaveCount(0);
	await lignes(page).nth(3).dblclick();
	await expect(page).toHaveURL(/#\/video\//);
});

test('au clavier : Espace coche, Maj et les flèches cochent à la suite, ⌘A tout, Échap rien', async ({ page }) => {
	await banc(page, lot(20));
	await page.goto('/#/videos/finir');
	const choisies = page.getByRole('main').getByRole('option', { selected: true });
	await lignes(page).nth(0).click();
	await page.keyboard.press('ArrowDown');
	await expect(choisies).toHaveCount(0);
	await page.keyboard.press('Space');
	await expect(lignes(page).nth(1)).toHaveAttribute('aria-selected', 'true');
	await expect(lignes(page).nth(1)).toBeFocused();
	await page.keyboard.press('Shift+ArrowDown');
	await page.keyboard.press('Shift+ArrowDown');
	await expect(choisies).toHaveCount(3);
	await page.keyboard.press('Space');
	await expect(choisies).toHaveCount(2);
	await page.keyboard.press('ControlOrMeta+a');
	await expect(choisies).toHaveCount(20);
	await page.keyboard.press('Escape');
	await expect(choisies).toHaveCount(0);
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/#\/video\//);
	const garde = await page.evaluate(() => JSON.parse(sessionStorage.getItem('regie-liste')!));
	expect(garde).toMatchObject({ version: 1, vue: 'finir' });
	expect(garde.ids).toHaveLength(20);
});

test('2 000 vidéos : moins de 150 lignes dans la page, en liste comme en grille', async ({ page }) => {
	await banc(page, lot(2000));
	await page.goto('/#/videos/toutes');
	const liste = page.getByRole('listbox', { name: 'Toutes' });
	await expect(lignes(page).first()).toBeVisible();
	for (const forme of ['Liste', "Grille d'affiches"]) {
		await page.getByRole('radio', { name: forme }).click();
		await expect(lignes(page).first()).toBeVisible();
		expect(await lignes(page).count()).toBeLessThan(150);
		await liste.evaluate((zone) => { zone.scrollTop = zone.scrollHeight; });
		await expect(liste.locator('[aria-posinset="2000"]')).toBeVisible();
		expect(await lignes(page).count()).toBeLessThan(150);
		await liste.evaluate((zone) => { zone.scrollTop = 0; });
	}
	await lignes(page).first().click();
	await page.keyboard.press('End');
	await expect(liste.locator('[aria-posinset="2000"]')).toBeFocused();
});

test('défiler vite abandonne les affiches déjà passées : celles qu’on regarde n’attendent pas derrière', async ({ page }) => {
	await banc(page, lot(2000).map((une, rang) => ({ ...une, affiche: `affiche-${rang + 1}` })));
	const [demandees, abandonnees] = [new Set<string>(), new Set<string>()];
	const rang = (demande: Request) => demande.url().split('-').at(-1)!;
	page.on('requestfailed', (demande) => abandonnees.add(rang(demande)));
	// Un disque très lent : aucune affiche n'arrive.
	await page.route('**/affiche-*', (route) => { demandees.add(rang(route.request())); });
	await page.goto('/#/videos/toutes');
	await expect.poll(() => demandees.has('2')).toBe(true);
	await page.getByRole('listbox', { name: 'Toutes' }).evaluate((zone) => { zone.scrollTop = zone.scrollHeight; });
	await expect.poll(() => demandees.has('2000')).toBe(true);
	await expect.poll(() => abandonnees.has('2')).toBe(true);
	expect(abandonnees.has('2000')).toBe(false);
});

test('« À trier » : 300 vidéos classées en un seul appel, sans rien signaler comme manquant', async ({ page }) => {
	const demandes = await banc(page, lot(300, { etape: { type: 'a_trier' }, fichier: 'present', manque: [{ quoi: 'script', etape: 'script', maintenant: true }] }));
	await page.goto('/#/videos/a-trier');
	const tout = page.getByRole('checkbox', { name: 'Tout choisir' });
	await expect(page.getByText('Coche les vidéos à classer ensemble.')).toBeVisible();
	await expect(page.getByRole('main')).not.toContainText('Script à écrire');
	await capture(page, 'videos-a-trier');
	await sansFauteGrave(page);
	// Rien ne se classe sans avoir été coché.
	const classer = page.getByRole('toolbar', { name: 'Actions', includeHidden: true });
	await expect(classer).toHaveAttribute('inert');
	await tout.click();
	await expect(page.getByText('300 vidéos choisies')).toBeVisible();
	await classer.getByRole('button', { name: 'Déjà en ligne' }).click();
	await expect(page.getByRole('status').filter({ hasText: '300 vidéos classées' })).toBeAttached();
	expect(classements(demandes)).toHaveLength(1);
	expect((classements(demandes)[0] as unknown as { videos: string[] }).videos).toHaveLength(300);
	await expect(page.getByText('Rien à trier')).toBeVisible();
	// Le banc joué rend toujours les mêmes vidéos : la page relue les retrouve à trier.
	await page.reload();
	await tout.click();
	await page.getByRole('button', { name: 'En cours', exact: true }).click();
	await page.getByRole('menuitem', { name: 'Script' }).click();
	await expect.poll(() => classements(demandes).length).toBe(2);
	expect(classements(demandes)[1]).toMatchObject({ etape: { type: 'en_cours', liste: 'l', etape: 'script' } });
});

test('l’aperçu pour une vidéo, la barre pour plusieurs : un appel, ce qui manquait, et « Annuler » défait', async ({ page }) => {
	const demandes = await banc(page);
	await annonces(page, () => (demandes.at(-1)?.type === 'annuler' ? [{ nom: 'message', donnees: { type: 'videos', videos: ['v2'] } }] : []));
	await page.goto('/#/videos/finir');
	await ligne(page, 'Trois nœuds').click();
	await expect(page.getByRole('toolbar')).toHaveCount(0);
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	await apercu.getByRole('button', { name: 'Étape : Finition' }).click();
	await expect(page.getByRole('menuitemradio', { name: 'Finition' })).toBeChecked();
	await page.getByRole('menuitemradio', { name: 'En ligne' }).click();
	await expect(page.locator('.avis')).toContainText('Vidéo classée « En ligne ». Il manquait : la couverture, la légende.');
	await expect(ligne(page, 'Trois nœuds')).toHaveCount(0);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes).toContainEqual({ type: 'annuler', action: 'c1' });
	await ligne(page, 'Trois nœuds').click();
	await ligne(page, 'Ranger son').click({ modifiers: ['ControlOrMeta'] });
	await page.getByRole('toolbar').getByRole('button', { name: 'Retirer de Régie' }).click();
	await expect(page.locator('.avis')).toContainText('2 vidéos retirées de Régie. Tes fichiers restent à leur place.');
	expect(demandes.filter(({ type }) => type === 'retirer_videos')).toEqual([{ type: 'retirer_videos', videos: ['v2', 'v3'] }]);
	await ligne(page, 'Trois nœuds').click();
	await apercu.getByRole('button', { name: 'Étape : Finition' }).click();
	await page.getByRole('menuitem', { name: 'Retirer de Régie' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'retirer_videos').at(-1)).toEqual({ type: 'retirer_videos', videos: ['v2'] });
});

test('« Retirer de Montages » sort la vidéo de la page, pas de Régie', async ({ page }) => {
	const videos = [2, 3, 4].map((rang) => video(rang, { montage: true, ...(rang === 4 && { hors_montages: true }) }));
	const demandes = await banc(page, videos);
	const sorties = () => demandes.filter(({ type }) => type === 'retirer_montages');
	const THEME = process.env.REGIE_THEME ?? 'dark';
	await page.goto('/#/videos/montages');
	// Celle qu'on a déjà sortie n'y est plus.
	await expect(lignes(page)).toHaveCount(2);
	await ligne(page, 'Trois nœuds').click();
	const apercu = page.getByRole('complementary', { name: 'Vidéo choisie' });
	await apercu.getByRole('button', { name: 'Étape : Finition' }).click();
	await expect(page.getByRole('menuitem', { name: 'Retirer de Régie' })).toBeVisible();
	await capture(page, `montages-retirer-menu-${THEME}`);
	await page.getByRole('menuitem', { name: 'Retirer de Montages' }).click();
	await expect(page.locator('.avis')).toContainText('1 vidéo retirée de Montages. Son montage est gardé.');
	await expect.poll(sorties).toEqual([{ type: 'retirer_montages', videos: ['v2'] }]);
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes).toContainEqual({ type: 'annuler', action: 'm1' });

	await capture(page, `montages-retirer-une-${THEME}`);
	await apercu.getByRole('button', { name: 'Retirer de Montages' }).click();
	await expect.poll(sorties).toHaveLength(2);
	await ligne(page, 'Trois nœuds').click({ button: 'right' });
	await page.getByRole('menuitem', { name: 'Retirer de Montages' }).click();
	await expect.poll(sorties).toHaveLength(3);

	await ligne(page, 'Trois nœuds').click();
	await ligne(page, 'Ranger son').click({ modifiers: ['ControlOrMeta'] });
	const barre = page.getByRole('toolbar');
	// La barre porte alors le geste : pas deux boutons du même nom qui ne feraient pas la même chose.
	await expect(apercu.getByRole('button', { name: 'Retirer de Montages' })).toHaveCount(0);
	await expect(barre.getByRole('button', { name: 'Retirer de Régie' })).toBeVisible();
	await sansFauteGrave(page);
	await capture(page, `montages-retirer-${THEME}`);
	await page.setViewportSize({ width: 900, height: 700 });
	for (const bouton of await barre.getByRole('button').all()) await expect(bouton).toBeInViewport({ ratio: 1 });
	await capture(page, `montages-retirer-etroit-${THEME}`);
	await barre.getByRole('button', { name: 'Retirer de Montages' }).click();
	await expect(page.locator('.avis')).toContainText('2 vidéos retirées de Montages. Leurs montages sont gardés.');
	expect(sorties().at(-1)).toEqual({ type: 'retirer_montages', videos: ['v2', 'v3'] });
	expect(demandes.filter(({ type }) => type === 'retirer_videos')).toEqual([]);

	// Ailleurs, la barre ne parle que de Régie ; sur une vidéo déjà sortie, le menu non plus.
	await page.setViewportSize({ width: 1280, height: 800 });
	await page.goto('/#/videos/finir');
	await ligne(page, 'Trois nœuds').click();
	await ligne(page, 'Ranger son').click({ modifiers: ['ControlOrMeta'] });
	await expect(barre.getByRole('button', { name: 'Retirer de Régie' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Retirer de Montages' })).toHaveCount(0);
	await lignes(page).nth(2).click({ button: 'right' });
	await expect(page.getByRole('menuitem', { name: 'Retirer de Régie' })).toBeVisible();
	await expect(page.getByRole('menuitem', { name: 'Retirer de Montages' })).toHaveCount(0);
	// S'y remettre la remet dans la page.
	await page.getByRole('menuitem', { name: 'Ouvrir le montage' }).click();
	await expect.poll(() => demandes).toContainEqual({ type: 'monter', video: 'v4' });
	await expect(page.locator('.avis')).toContainText('De nouveau dans Montages.');
	await expect(page).toHaveURL(/#\/montage\/v4$/);
});

test('colonnes : glisser une carte, ou Alt et les flèches, ou le menu', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/#/videos/toutes');
	await page.getByRole('radio', { name: 'Colonnes par étape' }).click();
	const colonne = (nom: string) => page.getByRole('region', { name: nom });
	await expect(page.getByText('2 vidéos hors des colonnes')).toBeVisible();
	const carte = colonne('Finition').getByRole('option').filter({ hasText: 'Trois nœuds' });
	const depart = (await carte.boundingBox())!;
	const arrivee = (await colonne('Prête').boundingBox())!;
	await page.mouse.move(depart.x + 20, depart.y + 10);
	await page.mouse.down();
	await page.mouse.move(arrivee.x + 40, arrivee.y + 200, { steps: 8 });
	await capture(page, 'videos-colonnes-tirage');
	await page.mouse.up();
	await expect.poll(() => classements(demandes).length).toBe(1);
	expect(classements(demandes)[0]).toEqual({ type: 'classer', videos: ['v2'], etape: EN_COURS('prete') });
	await expect(page.locator('.avis')).toContainText('Il manquait : la couverture, la légende.');
	await colonne('Finition').getByRole('option').filter({ hasText: 'Ranger son' }).click();
	await page.keyboard.press('Alt+ArrowLeft');
	await expect.poll(() => classements(demandes).length).toBe(2);
	expect(classements(demandes)[1]).toEqual({ type: 'classer', videos: ['v3'], etape: EN_COURS('montage') });
	await page.getByRole('toolbar').getByRole('button', { name: "Changer d'étape" }).click();
	await page.getByRole('menuitem', { name: 'Idée' }).click();
	await expect.poll(() => classements(demandes).length).toBe(3);
	await expect(page).toHaveURL(/videos\/toutes/);
});

test('recherche, tri et filtres', async ({ page }) => {
	await banc(page);
	await page.goto('/#/videos/toutes');
	await page.getByRole('textbox', { name: 'Rechercher une vidéo' }).fill('reparer lampe');
	await expect(lignes(page)).toHaveCount(1);
	await page.getByRole('textbox', { name: 'Rechercher une vidéo' }).fill('zzz');
	await expect(page.getByText('Aucune vidéo ne correspond.')).toBeVisible();
	await capture(page, 'videos-filtre-vide');
	await page.getByRole('main').getByRole('button', { name: 'Retirer les filtres' }).click();
	await expect(lignes(page)).toHaveCount(11);
	await page.getByRole('button', { name: 'Filtres' }).click();
	await page.getByRole('menuitemcheckbox', { name: 'Retours ouverts' }).click();
	await expect(lignes(page)).toHaveCount(1);
	await page.keyboard.press('Escape');
	await page.getByRole('button', { name: /^Trier par/ }).click();
	await page.getByRole('menuitemradio', { name: 'Titre' }).click();
	await expect(page).toHaveURL(/tri=titre/);
});

test('vide, en cours, en erreur, et une liste gardée quand la relecture échoue', async ({ page }) => {
	await banc(page, []);
	await page.goto('/#/videos/publiees');
	await expect(page.getByText('Aucune vidéo en ligne.')).toBeVisible();
	await capture(page, 'videos-vide');
	await sansFauteGrave(page);
	await page.unrouteAll();
	await affiches(page);
	await bancJoue(page, { demarrage: demarrage(atelier()), travaux: [] }, { videos: REFUS.disqueMuet });
	await page.reload();
	await expect(page.getByText(REFUS.disqueMuet.message)).toBeVisible({ timeout: 15_000 });
	await capture(page, 'videos-erreur');
	await sansFauteGrave(page);
});

test('à 640 de large, sans aperçu, la case choisit, un clic ouvre, et le titre reste lisible', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 700 });
	await banc(page);
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	await expect(page.getByRole('complementary', { name: 'Vidéo choisie' })).toHaveCount(0);
	await lignes(page).nth(1).locator('[data-case]').click();
	await expect(page.getByRole('toolbar')).toContainText('1 vidéo choisie');
	await capture(page, 'videos-640');
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: 'Colonnes par étape' }).click();
	await capture(page, 'videos-640-colonnes');
	await sansFauteGrave(page);
	await page.getByRole('radio', { name: 'Liste' }).click();
	await lignes(page).nth(1).click();
	await expect(page).toHaveURL(/#\/video\//);
});

test('déposer : un fichier connu ouvre sa vidéo ; un fichier d’ailleurs ne se copie que sur demande', async ({ page }) => {
	let lacher = false;
	await affiches(page);
	const demandes = await bancJoue(page, {
		demarrage: demarrage(atelier()), videos: MELANGE, travaux: [], examiner_source: proposition(2),
		examiner_depot: [{ type: 'ailleurs', nom: 'essai.mp4', lieu: '/Bureau/essai.mp4', dossier: '/Bureau', genre: 'video' }],
		copier_dans_atelier: { ajoutees: 1, retrouvees: 0, introuvables: 0, sources_absentes: 0 },
	});
	await annonces(page, () => {
		if (!lacher) return [];
		lacher = false;
		return [{ nom: 'depot', donnees: ['/Bureau/essai.mp4'] }];
	});
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	lacher = true;
	const feuille = page.getByRole('dialog', { name: 'Fichiers déposés' });
	await expect(feuille).toContainText('essai.mp4');
	await capture(page, 'videos-depot');
	await sansFauteGrave(page);
	expect(demandes.filter(({ type }) => type === 'copier_dans_atelier')).toHaveLength(0);
	await feuille.getByRole('button', { name: 'Copier dans le dossier de Régie' }).click();
	await expect(page.locator('.avis')).toContainText('1 vidéo ajoutée');
	await expect(feuille).toHaveCount(0);
});

test('deux dépôts coup sur coup : le dernier reste, même si le premier répond après', async ({ page }) => {
	await bancJoue(page, {
		demarrage: demarrage(atelier()), videos: MELANGE, travaux: [],
		examiner_depot: ({ lieux: [lieu] }: { lieux: string[] }) => [{ type: 'ailleurs', nom: lieu.split('/').at(-1), lieu, dossier: '/Bureau', genre: 'video' }],
	});
	const repondre = await retenir(page, 'examiner_depot');
	const lieux: string[] = [];
	await annonces(page, () => lieux.splice(0).map((lieu) => ({ nom: 'depot', donnees: [lieu] })));
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	lieux.push('/Bureau/lent.mp4', '/Bureau/vite.mp4');
	const feuille = page.getByRole('dialog', { name: 'Fichiers déposés' });
	await expect(feuille).toContainText('vite.mp4');
	await apresReponse(page, 'lent.mp4', repondre);
	await expect(feuille).toContainText('vite.mp4');
});

test('un dépôt refermé pendant l’examen ne se rouvre pas tout seul', async ({ page }) => {
	await bancJoue(page, { demarrage: demarrage(atelier()), videos: MELANGE, travaux: [], examiner_depot: [{ type: 'ailleurs', nom: 'lent.mp4', lieu: '/Bureau/lent.mp4', dossier: '/Bureau', genre: 'video' }] });
	const repondre = await retenir(page, 'examiner_depot');
	const lieux: string[] = [];
	await annonces(page, () => lieux.splice(0).map((lieu) => ({ nom: 'depot', donnees: [lieu] })));
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	lieux.push('/Bureau/lent.mp4');
	const feuille = page.getByRole('dialog', { name: 'Fichiers déposés' });
	await expect(feuille).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(feuille).toHaveCount(0);
	await apresReponse(page, 'lent.mp4', repondre);
	await expect(feuille).toHaveCount(0);
});

test('déposer un dossier : on montre ce qu’il contient avant de l’ajouter', async ({ page }) => {
	let lacher = false;
	const demandes = await bancJoue(page, {
		demarrage: demarrage(atelier()), videos: MELANGE, travaux: [], examiner_source: proposition(2),
		examiner_depot: [{ type: 'dossier', nom: 'Films', lieu: '/Films/Autres' }],
		ajouter_source: { ajoutees: 2, retrouvees: 0, introuvables: 0, sources_absentes: 0 },
	});
	await annonces(page, () => {
		if (!lacher) return [];
		lacher = false;
		return [{ nom: 'depot', donnees: ['/Films/Autres'] }];
	});
	await page.goto('/#/videos/finir');
	await expect(lignes(page)).toHaveCount(7);
	lacher = true;
	const feuille = page.getByRole('dialog', { name: 'Ajouter ce dossier' });
	await expect(feuille).toContainText('2 vidéos trouvées');
	expect(demandes.filter(({ type }) => type === 'ajouter_source')).toHaveLength(0);
	await feuille.getByRole('checkbox', { name: proposition(2).videos[1].titre }).click();
	await expect(feuille).toContainText('1 vidéo à ajouter sur 2');
	await feuille.getByRole('button', { name: 'Ajouter ce dossier' }).click();
	await expect(feuille).toHaveCount(0);
	expect(demandes.at(-1)).toMatchObject({ type: 'ajouter_source', ignores: ['d1'] });
});

test('le filtre « il manque » propose le contrôle à passer', async ({ page }) => {
	await banc(page, [video(1, { titre: 'Sans contrôle', manque: [{ quoi: 'controle', etape: 'finition', maintenant: true }] }), video(2, { titre: 'Contrôlée' })]);
	await page.goto('/#/videos/toutes');
	await expect(page.getByText('Contrôlée')).toBeVisible();
	await page.getByRole('button', { name: 'Filtres' }).press('Enter');
	await page.getByRole('menuitemcheckbox', { name: 'Contrôle à passer' }).press('Enter');
	await expect(page.getByText('Contrôlée')).toHaveCount(0);
	await expect(page.getByText('Sans contrôle').first()).toBeVisible();
});
