// Prendre un son trouvé pour la vidéo ouverte : il se copie, puis se pose là où le geste l'avait voulu. Dans la Bibliothèque : sons.spec.ts.
import { PARTIES_MAX } from '../ecrans/plateforme/contrat/bornes.ts';
import { retenir } from './bancJoue.ts';
import { element } from './bibliothequeDonnees.ts';
import { montage, morceau, parSeconde, partie, piste, tirer } from './montageDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { dossiers, gouttes, joues, section, SONS, trouves } from './sonsDonnees.ts';
import { bouton, detail, jouer, lecture } from './videoDonnees.ts';

const matin = () => ({ ...element(0), id: 'matin', titre: 'Matin clair', adresse: 'm/son.webm?matin' });
const RATEAU = 'Ajouter « Râteau lent » à la vidéo';
const PLUIE = 'Ajouter « Pluie sur la serre » à la vidéo';

async function ouvrir(page: Page, options: Parameters<typeof montage>[1] = {}, bibliotheque = [matin()]) {
	const joue = await montage(page, { ...options, reponses: { ...dossiers(SONS(), bibliotheque).reponses, ...options.reponses } });
	await jouer(page);
	await expect(trouves(page)).toHaveCount(5);
	return joue;
}
type Ouverte = Awaited<ReturnType<typeof ouvrir>>;
const copies = ({ envois }: Ouverte) => envois('prendre_sons').map(({ sons }) => sons[0].chemin);
const poses = ({ etat }: Ouverte) => etat.fiche.musique.pistes.flatMap(({ parties }) => parties);

test('les sons trouvés suivent la bibliothèque ; un clic écoute, Espace rend la vidéo, « + » prend puis pose', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { envois } = await ouvrir(page);
	expect((await section(page).boundingBox())!.y).toBeGreaterThan((await page.getByRole('list', { name: 'Bibliothèque' }).boundingBox())!.y);
	await trouves(page).first().getByText('Pluie sur la serre').click();
	await expect.poll(() => joues(page)).toEqual(['Pluie sur la serre']);
	expect(await page.evaluate(() => document.querySelector('video')!.paused)).toBe(true);
	await page.keyboard.press('Space');
	await expect.poll(() => page.evaluate(() => document.querySelector('video')!.paused)).toBe(false);
	await expect.poll(() => joues(page).then((sons) => sons.includes('Pluie sur la serre'))).toBe(false);
	await expect(bouton(page, 'Écouter « Pluie sur la serre »')).toBeVisible();
	await page.keyboard.press('Space');
	await expect.poll(() => page.evaluate(() => document.querySelector('video')!.paused)).toBe(true);
	expect(await joues(page)).not.toContain('Pluie sur la serre');
	expect(envois('prendre_sons')).toEqual([]);
	expect(envois('changer_musique')).toEqual([]);
	await capture(page, `sons-video-${process.env.REGIE_THEME ?? 'dark'}`);
	await sansFauteGrave(page);

	await bouton(page, 'Ajouter « Râteau lent » à la vidéo').click();
	await expect.poll(() => envois('changer_musique').length).toBe(1);
	expect(envois('prendre_sons')).toEqual([{ type: 'prendre_sons', rayon: 'musique', sons: [{ source: 's', chemin: 'Râteau lent.wav' }] }]);
	expect(envois('changer_musique')[0]).toMatchObject({ geste: 'ajouter', pistes: [{ parties: [{ morceau: 'pris-1' }] }] });
	expect(erreurs).toEqual([]);
});

test('un double-clic écoute puis prend', async ({ page }) => {
	const joue = await ouvrir(page);
	await trouves(page).first().getByText('Pluie sur la serre').dblclick();
	await expect.poll(() => poses(joue).map(({ morceau }) => morceau)).toEqual(['pris-1']);
	expect(copies(joue)).toEqual(['Pluie sur la serre.wav']);
	expect(await joues(page)).toEqual([]);
});

test('la vidéo avance pendant la copie : le son se pose à l’instant du clic', async ({ page }) => {
	// Le premier morceau d'une vidéo commence avec elle : seuls les suivants se posent où en est la lecture.
	const joue = await ouvrir(page, { pistes: [piste('p', partie('a', 'matin', 0))] });
	const lacher = await retenir(page, 'prendre_sons');
	await page.keyboard.press('Space');
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(0.3);
	const avant = (await lecture(page)).instant;
	await bouton(page, RATEAU).click();
	const apres = (await lecture(page)).instant;
	await expect.poll(async () => (await lecture(page)).instant).toBeGreaterThan(apres + 1);
	lacher();
	await expect.poll(() => poses(joue).length).toBe(2);
	const { debut_s } = poses(joue).find(({ morceau }) => morceau === 'pris-1')!;
	expect(debut_s).toBeGreaterThanOrEqual(avant - 0.1);
	expect(debut_s).toBeLessThanOrEqual(apres + 0.1);
});

for (const [quoi, partir] of [
	['un morceau choisi sur les pistes', (page: Page) => morceau(page, 'a').click()],
	['un autre onglet du volet', (page: Page) => page.getByRole('tab', { name: /Légendes?/ }).first().click()],
] as const) test(`${quoi} pendant la copie : le son se pose quand même`, async ({ page }) => {
	const joue = await ouvrir(page, { pistes: [piste('p', partie('a', 'matin', 1, { duree_s: 4 }))] });
	const lacher = await retenir(page, 'prendre_sons');
	await bouton(page, RATEAU).click();
	await partir(page);
	await expect(section(page)).toHaveCount(0);
	lacher();
	await expect.poll(() => poses(joue).map(({ morceau }) => morceau).sort()).toEqual(['matin', 'pris-1']);
});

test('« + » sur deux sons pendant une copie : chacun est pris une fois, et occupé seul', async ({ page }) => {
	const joue = await ouvrir(page);
	const lacher = await retenir(page, 'prendre_sons');
	await bouton(page, RATEAU).click();
	await expect(bouton(page, RATEAU)).toHaveAttribute('aria-busy', 'true');
	await expect(bouton(page, PLUIE)).not.toHaveAttribute('aria-busy');
	await bouton(page, RATEAU).click();
	await bouton(page, PLUIE).click();
	lacher();
	await expect.poll(() => poses(joue).length).toBe(2);
	expect(new Set(poses(joue).map(({ morceau }) => morceau)).size).toBe(2);
	await expect.poll(() => copies(joue).sort()).toEqual(['Pluie sur la serre.wav', 'Râteau lent.wav']);
});

test('un morceau tenu à la souris quand la copie finit : son glissement va au bout, puis le son se pose', async ({ page }) => {
	const joue = await ouvrir(page, { pistes: [piste('p', partie('a', 'matin', 1, { duree_s: 4 }))] });
	const lacher = await retenir(page, 'prendre_sons');
	await bouton(page, RATEAU).click();
	await tirer(page, morceau(page, 'a'), 2 * await parSeconde(page), 0, { tenir: true });
	lacher();
	await expect(page.locator('.avis')).toContainText('ajouté');
	expect(joue.envois('changer_musique')).toEqual([]);
	await page.mouse.up();
	await expect.poll(() => poses(joue).map(({ morceau }) => morceau).sort()).toEqual(['matin', 'pris-1']);
	expect(poses(joue).find(({ id }) => id === 'a')!.debut_s).toBeCloseTo(3, 0);
});

test('une copie refusée se dit, ne pose rien, et le son se reprend', async ({ page }) => {
	const refus: NonNullable<Parameters<typeof montage>[1]>['refus'] = { prendre_sons: REFUS.disqueMuet };
	const joue = await ouvrir(page, { refus });
	await bouton(page, RATEAU).click();
	await expect(page.locator('.avis')).toContainText("Le disque n'a pas répondu", { timeout: 15000 });
	await expect(bouton(page, RATEAU)).not.toHaveAttribute('aria-busy');
	expect(poses(joue)).toEqual([]);
	delete refus!.prendre_sons;
	await bouton(page, RATEAU).click();
	await expect.poll(() => poses(joue).map(({ morceau }) => morceau)).toEqual(['pris-1']);
});

test('passer à une autre vidéo pendant la copie n’y pose rien', async ({ page }) => {
	const videos = { v1: detail(), v2: detail('vertical', { id: 'v2', titre: 'Autre vidéo' }) };
	const joue = await ouvrir(page, { reponses: { video: ({ video }: { video: 'v1' | 'v2' }) => videos[video] } });
	const aller = async (id: string, titre: string) => {
		await page.evaluate((id) => { location.hash = `#/video/${id}?onglet=musique`; }, id);
		await expect(page.getByRole('heading', { name: titre })).toBeVisible();
	};
	// Déjà lue, l'autre vidéo paraît aussitôt : rien ne vide l'écran entre les deux.
	await aller('v2', 'Autre vidéo');
	await aller('v1', 'Recette du pain');
	const lacher = await retenir(page, 'prendre_sons');
	await bouton(page, RATEAU).click();
	await aller('v2', 'Autre vidéo');
	lacher();
	await expect(trouves(page)).toHaveCount(4);
	await expect(page.getByRole('list', { name: 'Bibliothèque' })).toContainText('Râteau lent');
	expect(joue.envois('changer_musique')).toEqual([]);
});

test('« déjà dans la vidéo » : un son pris est coché, sans décocher les autres', async ({ page }) => {
	const joue = await ouvrir(page, { regler: ({ fiche }) => { fiche.musique = { choix: 'deja_dedans', deja: ['matin'], pistes: [] }; } });
	await section(page).getByRole('button', { name: /« Râteau lent »/ }).last().click();
	await expect.poll(() => joue.etat.fiche.musique.deja).toEqual(['matin', 'pris-1']);
	expect(joue.envois('changer_musique')).toEqual([]);
});

test('bibliothèque vide ou sans réponse à la recherche : rien ne le dit quand des sons trouvés sont là', async ({ page }) => {
	const vide = page.getByText('La bibliothèque ne contient encore aucun son.');
	const aucun = page.getByText('Aucun morceau ne correspond.');
	await ouvrir(page, {}, []);
	await expect(vide).toHaveCount(0);
	const recherche = page.locator('.volet-musique .chercher input');
	await recherche.fill('Pluie');
	await expect(trouves(page)).toHaveCount(1);
	await expect(vide.or(aucun)).toHaveCount(0);
	await recherche.fill('zzz');
	await expect(section(page)).toHaveCount(0);
	await expect(vide).toBeVisible();
});

test('« déjà dans la vidéo » : reprendre un son déjà coché ne le décoche pas', async ({ page }) => {
	const joue = await ouvrir(page, {
		regler: ({ fiche }) => { fiche.musique = { choix: 'deja_dedans', deja: ['matin'], pistes: [] }; },
		reponses: { prendre_sons: { action: null, ajoutes: [], deja_la: ['matin'], refuses: [] } },
	});
	const prendre = section(page).getByRole('button', { name: /« Râteau lent »/ }).last();
	await prendre.click();
	await expect(page.locator('.avis')).toBeVisible();
	await expect(prendre).not.toHaveAttribute('aria-busy');
	expect(joue.envois('choisir_musique')).toEqual([]);
	expect(joue.etat.fiche.musique.deja).toEqual(['matin']);
});

test('pas plus de sons en attente que ce qu’une vidéo peut porter', async ({ page }) => {
	const joue = await montage(page, { reponses: dossiers(gouttes(PARTIES_MAX + 1)).reponses });
	await jouer(page);
	await page.route('**/agir', (route) => (route.request().postDataJSON().type === 'prendre_sons' ? new Promise(() => {}) : route.fallback()));
	for (let rang = 0; rang < PARTIES_MAX; rang += 1) await bouton(page, `Ajouter « Goutte ${rang} » à la vidéo`).click();
	await expect(page.locator('.avis')).toHaveCount(0);
	await bouton(page, `Ajouter « Goutte ${PARTIES_MAX} » à la vidéo`).click();
	await expect(page.locator('.avis')).toContainText(`Une vidéo a ${PARTIES_MAX} morceaux au plus`);
	await expect(bouton(page, `Ajouter « Goutte ${PARTIES_MAX} » à la vidéo`)).not.toHaveAttribute('aria-busy');
	expect(joue.envois('changer_musique')).toEqual([]);
});
