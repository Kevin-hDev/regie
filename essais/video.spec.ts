// L'écran d'une vidéo, avec un banc joué et de vraies vidéos d'essai.
import { expect, test } from './page.ts';
import { REFUS } from './motsDuMoteur.ts';
import { ATELIER, FAIT, banc, bouton, detail, jouer, lecture, ouvrir, retour } from './videoDonnees.ts';
import { demarrage } from './bancJoue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const RETOURS = [retour('r1', 3, 'Couper la respiration avant cette phrase.', { point: { x: 0.3, y: 0.6 } }), retour('r2', 8, 'Le son baisse ici.', { etat: 'fait', reponse: 'Niveau remonté.', par: 'ia' })];

for (const forme of ['vertical', 'horizontal', 'carre', 'son'] as const) {
	test(`${forme} : la vidéo tient dans sa zone, à 1280 et à 640`, async ({ page }) => {
		const erreurs = suivreErreurs(page);
		await ouvrir(page, forme, { retours: RETOURS });
		await jouer(page);
		for (const [largeur, hauteur] of [[1280, 800], [640, 480]]) {
			await page.setViewportSize({ width: largeur, height: hauteur });
			// La barre de gauche se replie juste après le changement de taille : on remesure jusqu'à la mise en page posée.
			await expect(async () => {
				const scene = (await page.locator('.scene').boundingBox())!;
				const cadre = (await page.locator('.cadre').boundingBox())!;
				expect(cadre.x).toBeGreaterThanOrEqual(scene.x - 1);
				expect(cadre.x + cadre.width).toBeLessThanOrEqual(scene.x + scene.width + 1);
				expect(cadre.y + cadre.height).toBeLessThanOrEqual(scene.y + scene.height + 1);
				expect(cadre.height).toBeGreaterThan(40);
			}).toPass({ timeout: 5000 });
			if (forme !== 'son') await expect(page.locator('.piste.image img')).toHaveCount(12);
			await capture(page, `video-${forme}-${largeur}`);
			await sansFauteGrave(page);
		}
		expect(erreurs).toEqual([]);
	});
}

for (const [etape, rubrique] of [[{ type: 'a_trier' }, /^À trier/], [{ type: 'en_cours', liste: 'l', etape: 'montage' }, /^À finir/], [{ type: 'publiee' }, 'En ligne'], [{ type: 'abandonnee' }, 'Toutes']] as const) {
	test(`la barre allume la rubrique où se trouve la vidéo : ${etape.type}`, async ({ page }) => {
		const video = detail('vertical');
		video.vue.etape = video.fiche.etape = etape;
		await banc(page, { video });
		await page.goto('/#/video/v1');
		const allumee = page.getByRole('navigation', { name: 'Rubriques' }).locator('[aria-current]');
		await expect(allumee).toHaveCount(1);
		await expect(allumee).toHaveText(rubrique);
	});
}

test('au clavier seul : lire, R, un point, enregistrer, retrouver le retour et y revenir', async ({ page }) => {
	const video = detail('vertical');
	const joue = await banc(page, { video: () => video, videos: [video.vue], ajouter_retour: (action: { instant_s: number; texte: string; point: { x: number; y: number } | null }) => {
		video.fiche.retours.push(retour('neuf', action.instant_s, action.texte, { point: action.point }));
		video.vue.retours_ouverts = 1;
		return FAIT;
	} });
	await page.goto('/#/video/v1');
	await jouer(page);
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(1);
	await page.keyboard.press('r');
	const saisie = page.getByRole('textbox', { name: /Ce qu.il faut changer/ });
	await expect(saisie).toBeFocused();
	const { instant, arretee } = await lecture(page);
	expect(arretee).toBe(true);
	await page.keyboard.type('Couper ici, puis relire.');
	// Rien ne se déclenche pendant qu'on écrit : l'espace est une espace, J ne recule pas.
	expect((await lecture(page)).instant).toBeCloseTo(instant, 1);
	await page.keyboard.press('Tab');
	await page.getByRole('button', { name: 'Montrer un endroit' }).focus();
	await page.keyboard.press('Enter');
	await expect(page.locator('.point-image.saisi')).toBeFocused();
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('Shift+ArrowUp');
	expect((await lecture(page)).instant).toBeCloseTo(instant, 1);
	await capture(page, 'video-saisie');
	await sansFauteGrave(page);
	await page.keyboard.press('Enter');
	await expect(saisie).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('status').filter({ hasText: 'Retour ajouté' }).first()).toBeAttached();
	const envoi = joue.demandes.find(({ type }) => type === 'ajouter_retour');
	expect(envoi).toMatchObject({ texte: 'Couper ici, puis relire.', point: { x: 0.52, y: 0.4 } });
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	const marque = page.locator('.regle .repere');
	await expect(marque).toHaveAccessibleName(/Retour à 0:0\d\s*:\s*Couper ici/);
	await page.locator('.graduations').focus();
	await page.keyboard.press('Home');
	await expect.poll(async () => (await lecture(page)).instant).toBeLessThan(0.1);
	await marque.focus();
	await page.keyboard.press('Enter');
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(Math.round(instant * 10) / 10, 1);
	await expect(page.locator('.point-image')).toBeVisible();
	await capture(page, 'video-retour-retrouve');
});

test('les flèches sautent d’une seconde ou cinq, la virgule et le point d’une image', async ({ page }) => {
	await ouvrir(page);
	await jouer(page);
	const attendre = async (touche: string, instant: number) => {
		await page.keyboard.press(touche);
		await expect.poll(async () => Math.abs((await lecture(page)).instant - instant)).toBeLessThan(0.02);
	};
	await attendre('ArrowRight', 1);
	await attendre('Shift+ArrowRight', 6);
	await attendre('.', 6 + 1 / 30);
	await attendre(',', 6);
	await attendre('j', 4);
	await attendre('End', 12);
	await attendre('Home', 0);
});

test('un brouillon survit à Échap, au changement d’écran et à un refus', async ({ page }) => {
	await banc(page, { video: detail('vertical') }, { ajouter_retour: REFUS.disquePlein });
	await page.goto('/#/video/v1');
	await jouer(page);
	await page.keyboard.press('r');
	await page.keyboard.type('À garder');
	await page.keyboard.press('Enter');
	await expect(page.getByText(REFUS.disquePlein.message)).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(bouton(page, 'Reprendre ton retour à 0:00,0')).toBeVisible();
	await page.reload();
	await jouer(page);
	await page.keyboard.press('r');
	await expect(page.getByRole('textbox', { name: /Ce qu.il faut changer/ })).toHaveValue('À garder');
});

test('les états d’un retour, la réponse facultative et « Retirer » s’envoient au complet', async ({ page }) => {
	const joue = await ouvrir(page, 'vertical', { retours: RETOURS });
	await expect(page.getByText('Écrit par une IA')).toBeVisible();
	await capture(page, 'video-retours');
	await bouton(page, 'Marquer comme fait').click();
	await page.getByRole('button', { name: 'Actions sur ce retour' }).first().click();
	await page.getByRole('menuitem', { name: 'Fait, avec une réponse…' }).click();
	await page.getByRole('textbox', { name: 'Réponse' }).fill('Coupé.');
	await capture(page, 'video-reponse');
	await page.getByRole('dialog').getByRole('button', { name: 'Marquer comme fait' }).click();
	await page.getByRole('button', { name: 'Actions sur ce retour' }).first().click();
	await page.getByRole('menuitem', { name: 'Retirer' }).click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'retirer_retour').length).toBe(1);
	expect(joue.demandes.filter(({ type }) => type === 'modifier_retour')).toEqual([
		{ type: 'modifier_retour', video: 'v1', retour: 'r1', texte: null, etat: 'fait', reponse: null },
		{ type: 'modifier_retour', video: 'v1', retour: 'r1', texte: null, etat: 'fait', reponse: 'Coupé.' },
	]);
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('une annonce pendant la lecture ne coupe rien', async ({ page }) => {
	const joue = await ouvrir(page, 'vertical', { retours: RETOURS });
	await jouer(page);
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(0.5);
	await page.evaluate(() => { const video = document.querySelector('video')!; (window as unknown as { coupures: number }).coupures = 0; for (const nom of ['pause', 'emptied', 'seeking']) video.addEventListener(nom, () => (window as unknown as { coupures: number }).coupures++); });
	const lues = () => joue.demandes.filter(({ type }) => type === 'video').length;
	const avant = lues();
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	await expect.poll(lues).toBeGreaterThan(avant);
	await page.waitForTimeout(300);
	expect(await page.evaluate(() => (window as unknown as { coupures: number }).coupures)).toBe(0);
	expect((await lecture(page)).arretee).toBe(false);
});

test('illisible : une copie se prépare, avance, puis se lit', async ({ page }) => {
	const video = detail('illisible');
	const travail = { id: 't1', genre: 'copie_de_lecture', video: 'v1', etat: { type: 'en_cours', part: 0.25 } };
	const joue = await banc(page, { video, preparer_lecture: travail, arreter_travail: { action: null } });
	await page.goto('/#/video/v1');
	await expect(page.getByText('Ce fichier ne se lit pas ici.')).toBeVisible();
	await capture(page, 'video-illisible');
	await sansFauteGrave(page);
	await bouton(page, 'Préparer une copie de lecture').click();
	await expect(page.getByText(/Préparation de la copie\s*:\s*25/)).toBeVisible();
	await capture(page, 'video-copie-en-cours');
	await bouton(page, 'Arrêter').click();
	await expect.poll(() => joue.demandes.some(({ type }) => type === 'arreter_travail')).toBe(true);
	await joue.annoncer({ type: 'travail', travail: { ...travail, genre: 'copie_de_lecture', etat: { type: 'fini', adresse: 'm/vertical.webm' } } });
	await jouer(page);
	await expect(page.getByRole('group', { name: 'Commandes de lecture' })).toBeVisible();
});

test('les fichiers : choisir lequel regarder, changer un rôle, montrer, glisser', async ({ page }) => {
	const gestes: unknown[] = [];
	await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ body: '' }); });
	const video = detail('vertical');
	video.tronque = true;
	const joue = await banc(page, { video, designer: FAIT });
	await page.goto('/#/video/v1?onglet=fichiers');
	await expect(page.getByText('trop de fichiers')).toBeVisible();
	await jouer(page);
	await capture(page, 'video-fichiers');
	await sansFauteGrave(page);
	// L'état et l'action ne se confondent pas : une coche et un texte discret d'un côté, un lien de l'autre.
	const regarde = page.locator('.regarde');
	await expect(regarde).toHaveText('Fichier regardé');
	await expect(regarde.locator('svg')).toHaveCount(1);
	const couleur = (element: Element) => getComputedStyle(element).color;
	expect(await regarde.evaluate(couleur)).not.toBe(await bouton(page, 'Regarder celui-ci').evaluate(couleur));
	await bouton(page, 'Regarder celui-ci').click();
	await page.getByRole('button', { name: 'Actions sur notes.md' }).click();
	await page.getByRole('menuitemcheckbox', { name: 'Légende' }).click();
	await page.keyboard.press('Escape');
	await page.getByRole('button', { name: 'Actions sur script.txt' }).click();
	await page.getByRole('menuitem', { name: /Montrer dans/ }).click();
	await page.getByRole('listitem').filter({ hasText: 'affiche.jpg' }).dispatchEvent('dragstart');
	await expect.poll(() => gestes).toEqual([{ geste: 'montrer', cible: { type: 'video', video: 'v1', chemin: 'script.txt' } }, { geste: 'glisser', cibles: [{ type: 'video', video: 'v1', chemin: 'affiche.jpg' }] }]);
	expect(joue.demandes.filter(({ type }) => type === 'designer')).toEqual([
		{ type: 'designer', video: 'v1', role: 'regarder', chemin: 'brouillon.webm' },
		{ type: 'designer', video: 'v1', role: 'legende', chemin: 'notes.md' },
	]);
});

test('le titre, l’étape et la vidéo suivante', async ({ page }) => {
	const joue = await ouvrir(page);
	const deux = ['v1', 'v2'].map((id) => detail('vertical', { id }).vue);
	await page.route('**/agir', (route) => (route.request().postDataJSON().type === 'videos' ? route.fulfill({ json: { type: 'videos', donnees: deux } }) : route.fallback()));
	await page.evaluate(() => sessionStorage.setItem('regie-liste', JSON.stringify({ version: 1, ids: ['v1', 'v2'], vue: 'toutes' })));
	await page.reload();
	const volet = page.getByRole('complementary', { name: 'Détails de la vidéo' });
	const large = (await volet.boundingBox())!.width;
	await page.getByRole('separator', { name: 'Largeur du volet de droite' }).focus();
	await page.keyboard.press('Shift+ArrowLeft');
	await expect.poll(async () => (await volet.boundingBox())!.width).toBeGreaterThan(large + 40);
	await bouton(page, 'Changer le titre').click();
	await page.getByRole('textbox', { name: 'Titre de la vidéo' }).fill('Pain maison');
	await page.keyboard.press('Enter');
	await page.getByRole('button', { name: 'Étape : Montage' }).click();
	await page.getByRole('menuitemradio', { name: 'Relecture' }).click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'classer')).toEqual([{ type: 'classer', videos: ['v1'], etape: { type: 'en_cours', liste: 'l', etape: 'relecture' } }]);
	expect(joue.demandes).toContainEqual({ type: 'renommer', video: 'v1', titre: 'Pain maison' });
	await expect(page.getByText('Il manque : la couverture')).toBeVisible();
	await expect(bouton(page, 'Vidéo précédente')).toBeDisabled();
	await bouton(page, 'Vidéo suivante').click();
	await expect(page).toHaveURL(/video\/v2/);
});

test('absente, pas de fichier, en panne : chaque état a ses mots', async ({ page }) => {
	await banc(page, {}, { video: REFUS.videoIntrouvable });
	await page.goto('/#/video/v1');
	await expect(page.getByText(/n.est plus dans Régie/)).toBeVisible();
	await capture(page, 'video-absente');
	const vide = detail('vertical', { fichiers: [] });
	vide.vue.fichier = 'aucun';
	await banc(page, { video: vide });
	await page.reload();
	await expect(page.getByText(/Exporte ta vidéo dans son dossier/).first()).toBeVisible();
	await capture(page, 'video-sans-fichier');
	await sansFauteGrave(page);
	await banc(page, {}, { video: REFUS.rate });
	await page.reload();
	await expect(page.getByRole('button', { name: 'Réessayer' })).toBeVisible();
	await capture(page, 'video-erreur');
});

test('revenir par la flèche sur une vidéo retirée entre-temps le dit, avec un lien vers la liste', async ({ page }) => {
	const refus: Parameters<typeof banc>[2] = {};
	const joue = await banc(page, { video: detail('vertical', { retours: RETOURS }) }, refus);
	await page.goto('/#/video/v1');
	await jouer(page);
	await page.goto('/#/videos/toutes');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Toutes');
	refus.video = REFUS.videoIntrouvable;
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	await page.goBack();
	await expect(page.getByText(/n.est plus dans Régie/)).toBeVisible();
	await expect(page.locator('video')).toHaveCount(0);
	await capture(page, 'video-retiree');
	await sansFauteGrave(page);
	await page.getByRole('link', { name: /Voir toutes/ }).click();
	await expect(page).toHaveURL(/videos\/toutes/);
});

for (const [fichier, mots] of [['introuvable', /déplacé ou effacé/], ['source_absente', /Branche le disque/], ['en_ecriture', /fin de l.export/]] as const) {
	test(`fichier ${fichier} : dit quoi faire, sans lecteur cassé`, async ({ page }) => {
		const video = detail();
		video.vue.fichier = fichier;
		await banc(page, { video });
		await page.goto('/#/video/v1');
		await expect(page.locator('.sans-copie')).toContainText(mots);
		await expect(page.getByRole('group', { name: 'Commandes de lecture' })).toHaveCount(0);
		await capture(page, `video-${fichier}`);
		await sansFauteGrave(page);
	});
}

test('une vidéo de douze heures garde des temps lisibles', async ({ page }) => {
	const video = detail();
	video.vue.fichier = 'aucun';
	video.vue.mesures!.duree_s = 43_200;
	await banc(page, { video: { ...video, fiche: { ...video.fiche, retours: [retour('r', 3723, 'Tard.')] } } });
	await page.goto('/#/video/v1?onglet=retours');
	await expect(page.getByRole('button', { name: /1:02:03,0/ })).toBeVisible();
});

test('J K L et la vitesse ; « Laisser Régie choisir » rend le choix', async ({ page }) => {
	const video = detail();
	video.fiche.pieces.regarder = { chemin: video.fichiers[0]!.chemin, repere: { octets: 1, bouts: 'x' }, choisi: true };
	const joue = await banc(page, { video, designer: FAIT });
	await page.goto('/#/video/v1?onglet=fichiers');
	await jouer(page);
	const vu = () => page.evaluate(() => { const { paused, playbackRate } = document.querySelector('video')!; return { paused, playbackRate }; });
	await page.keyboard.press('k');
	await page.keyboard.press('l');
	await expect.poll(vu).toMatchObject({ paused: false, playbackRate: 1 });
	await expect(page.locator('.commandes .lire')).toHaveAccessibleName(/^Pause/);
	await page.keyboard.press('l');
	await expect.poll(vu).toMatchObject({ paused: false, playbackRate: 1.5 });
	await page.keyboard.press('k');
	await expect.poll(async () => (await vu()).paused).toBe(true);
	await bouton(page, 'Laisser Régie choisir').click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'designer')).toEqual([{ type: 'designer', video: 'v1', role: 'regarder', chemin: null }]);
});

test('une vidéo d’un seul fichier : rien à laisser choisir', async ({ page }) => {
	const video = detail();
	video.fiche.pieces.regarder = { chemin: 'vertical.webm', repere: { octets: 1, bouts: 'x' }, choisi: true };
	const [source] = ATELIER.sources;
	await banc(page, { video, demarrage: demarrage({ ...ATELIER, sources: [{ ...source, decoupe: 'fichier' }] }) });
	await page.goto('/#/video/v1?onglet=fichiers');
	await expect(page.getByText('Fichier choisi par toi')).toBeVisible();
	await expect(bouton(page, 'Laisser Régie choisir')).toHaveCount(0);
});

test('un fichier illisible dont le dossier s’en va : l’écran dit que le dossier manque, sans proposer de copie', async ({ page }) => {
	const video = detail('illisible');
	const joue = await banc(page, { video });
	await page.goto('/#/video/v1');
	await expect(page.getByText('Ce fichier ne se lit pas ici.')).toBeVisible();
	video.vue.fichier = 'source_absente';
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	await expect(page.getByText("Son dossier n'est pas accessible.")).toBeVisible();
	await expect(page.getByText('Ce fichier ne se lit pas ici.')).toHaveCount(0);
});
