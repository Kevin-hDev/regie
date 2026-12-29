// Les pistes d'une vidéo : chaque geste part une seule fois, avec toutes les pistes, et l'écran ne revient jamais en arrière.
import { expect, test, type Page } from './page.ts';
import type { ActionPassee } from '../ecrans/plateforme/contrat/ActionPassee.ts';
import { retenir } from './bancJoue.ts';
import { montage, morceau, parSeconde, partie, piste, poigneeDe, tirer, type Montage } from './montageDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';

const DEUX = () => [
	piste('p1', partie('a', 'matin', 0, { duree_s: 4, fondu_debut_s: 1 })),
	piste('p2', partie('b', 'pluie', 6, { duree_s: 5, volume: [{ t: 0, db: -19 }, { t: 2, db: -6 }, { t: 4, db: -20 }] })),
];
const avis = (page: Page) => page.locator('.avis');
const partieDe = (pistes: Montage['etat']['fiche']['musique']['pistes'], id: string) => pistes.flatMap(({ parties }) => parties).find((une) => une.id === id)!;

/** Le geste doit donner un seul envoi, avec toutes les pistes. Rend la partie envoyée. */
async function unSeul(joue: Montage, geste: string, faire: () => Promise<unknown>, id = 'a', pistes: number | null = 2) {
	const avant = joue.envois('changer_musique').length;
	await faire();
	await expect.poll(() => joue.envois('changer_musique').length, geste).toBe(avant + 1);
	const envoi = joue.envois('changer_musique').at(-1)!;
	expect(envoi.geste).toBe(geste);
	expect(envoi.video).toBe('v1');
	if (pistes !== null) expect(envoi.pistes).toHaveLength(pistes);
	return partieDe(envoi.pistes, id);
}

test('à la souris, chaque geste part une fois, au lâcher, avec toutes les pistes', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await montage(page, { pistes: DEUX() });
	await jouer(page);
	const s = await parSeconde(page);
	const { envois } = joue;

	await tirer(page, morceau(page, 'a'), 1.5 * s, 0, { tenir: true });
	expect(envois('changer_musique')).toHaveLength(0);
	expect((await unSeul(joue, 'deplacer', () => page.mouse.up())).debut_s).toBeCloseTo(1.5, 1);
	await expect(morceau(page, 'a')).toHaveAttribute('aria-pressed', 'true');

	const court = await unSeul(joue, 'raccourcir', () => tirer(page, poigneeDe(page, 'a', 'data-bout', 'fin'), -s));
	expect(court.duree_s).toBeCloseTo(3, 1);
	const entame = await unSeul(joue, 'raccourcir', () => tirer(page, poigneeDe(page, 'a', 'data-bout', 'debut'), 0.5 * s));
	expect([entame.debut_s, entame.depart_s]).toEqual([expect.closeTo(2, 1), expect.closeTo(0.5, 1)]);
	expect((await unSeul(joue, 'fondu', () => tirer(page, poigneeDe(page, 'a', 'data-coin', 'debut'), -0.5 * s))).fondu_debut_s).toBeLessThan(0.7);
	expect((await unSeul(joue, 'fondu', () => tirer(page, poigneeDe(page, 'a', 'data-coin', 'fin'), 0.5 * s))).fondu_fin_s).toBeLessThan(1.2);

	// Le volume moment par moment : un point se tire, dans le temps et en hauteur.
	await morceau(page, 'b').click();
	const monte = await unSeul(joue, 'volume', () => tirer(page, page.getByRole('slider', { name: /Volume à 0:08/ }), 0.5 * s, -5), 'b');
	expect((monte.volume as { t: number; db: number }[])[1]).toEqual({ t: expect.closeTo(2.5, 1), db: expect.any(Number) });
	expect((monte.volume as { t: number; db: number }[])[1].db).toBeGreaterThan(-6);

	// D'une piste à l'autre, puis sous la dernière : une nouvelle piste s'ouvre.
	const haut = (await page.locator('.piste.musique').nth(1).boundingBox())!.y - (await page.locator('.piste.musique').first().boundingBox())!.y;
	await unSeul(joue, 'deplacer', () => tirer(page, morceau(page, 'b'), 0, -haut, { prise: 0.25 }), 'b', 1);
	const ouverte = await unSeul(joue, 'deplacer', () => tirer(page, morceau(page, 'b'), 0, haut, { prise: 0.25 }), 'b', 2);
	expect(ouverte.debut_s).toBeCloseTo(6, 1);
	expect(erreurs).toEqual([]);
});

test('Échap pendant un geste ne laisse rien et n’envoie rien ; un simple clic non plus', async ({ page }) => {
	const { envois } = await montage(page, { pistes: DEUX() });
	await jouer(page);
	const s = await parSeconde(page);
	const place = () => page.locator('.morceau').first().getAttribute('style');
	const avant = await place();
	for (const cible of [morceau(page, 'a'), poigneeDe(page, 'a', 'data-bout', 'fin'), poigneeDe(page, 'a', 'data-coin', 'debut')]) {
		await morceau(page, 'a').click();
		await tirer(page, cible, s, 0, { tenir: true });
		await page.keyboard.press('Escape');
		await page.mouse.up();
		await expect.poll(place).toBe(avant);
	}
	await morceau(page, 'b').dblclick();
	expect(envois('changer_musique')).toEqual([]);
	// Échap, sans geste en cours, rend la liste.
	await expect(page.getByRole('heading', { name: 'Pluie fine' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(page.getByRole('list', { name: 'Bibliothèque' })).toBeVisible();
});

test('au clavier : déplacer, changer de piste, couper, dupliquer, retirer ; une touche tenue ne part qu’une fois', async ({ page }) => {
	const joue = await montage(page, { pistes: DEUX() });
	await jouer(page);
	await morceau(page, 'a').focus();
	await page.keyboard.press('Enter');
	const deplace = await unSeul(joue, 'deplacer', async () => {
		for (let fois = 0; fois < 5; fois += 1) await page.keyboard.down('ArrowRight');
		expect(joue.envois('changer_musique')).toHaveLength(0);
		await page.keyboard.up('ArrowRight');
	});
	expect(deplace.debut_s).toBeCloseTo(0.5, 3);
	expect((await unSeul(joue, 'deplacer', () => page.keyboard.press('Shift+ArrowRight'))).debut_s).toBeCloseTo(1.5, 3);
	await unSeul(joue, 'deplacer', () => page.keyboard.press('ArrowDown'), 'a', 1);
	await expect(morceau(page, 'a')).toBeFocused();

	// Couper au trait : hors du morceau, l'écran dit pourquoi et n'envoie rien.
	await page.keyboard.press('c');
	await expect(avis(page)).toContainText('Mets le trait sur le morceau choisi');
	const regle = (await page.locator('.graduations').boundingBox())!;
	await page.mouse.click(regle.x + regle.width / 4, regle.y + regle.height / 2);
	const debut = await unSeul(joue, 'couper', () => page.keyboard.press('c'), 'a', 1);
	expect(debut.duree_s).toBeCloseTo(1.5, 1);
	await expect(page.locator('.morceau')).toHaveCount(3);

	await unSeul(joue, 'ajouter', () => bouton(page, 'Dupliquer').click(), 'a', null);
	await expect(page.locator('.morceau')).toHaveCount(4);
	await page.locator('.morceau[data-choisi] .morceau-corps').focus();
	await page.keyboard.press('Delete');
	await expect(page.locator('.morceau')).toHaveCount(3);
	await expect.poll(() => joue.envois('changer_musique').at(-1)!.geste).toBe('retirer');
	// Le clavier passe au voisin, jamais à la page.
	await expect(page.locator('.morceau-corps:focus')).toHaveCount(1);
	await expect(avis(page)).toContainText('Morceau retiré');
	await expect(avis(page).getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('une touche agit sur le morceau qui a le clavier, même quand un autre est choisi', async ({ page }) => {
	const joue = await montage(page, { pistes: DEUX() });
	await jouer(page);
	await morceau(page, 'b').click();
	await morceau(page, 'a').focus();
	await page.keyboard.press('Delete');
	await expect.poll(() => joue.envois('changer_musique').map(({ geste, pistes }) => [geste, pistes.map(({ id }) => id)])).toEqual([['retirer', ['p2']]]);
	await expect(morceau(page, 'b')).toBeFocused();
	// Le dernier retiré, il ne reste aucun morceau à qui passer le clavier : il va aux outils ou au volet, jamais à la page.
	await page.keyboard.press('Delete');
	await expect(page.locator('.morceau')).toHaveCount(0);
	await expect(page.locator('main:focus, main :focus')).toHaveCount(1);
});

test('un curseur tenu au clavier, le son d’une piste, la hauteur : un geste chacun', async ({ page }) => {
	const joue = await montage(page, { pistes: DEUX() });
	await jouer(page);
	await morceau(page, 'a').click();
	const volume = page.getByRole('slider', { name: 'Volume', exact: true });
	await volume.focus();
	const regle = await unSeul(joue, 'volume', async () => {
		for (let fois = 0; fois < 4; fois += 1) await page.keyboard.down('ArrowRight');
		await page.keyboard.up('ArrowRight');
	});
	expect(regle.volume).toBeGreaterThan(-19);
	await expect(volume).toBeFocused();
	expect((await unSeul(joue, 'hauteur', () => page.getByRole('switch', { name: 'Garder la hauteur du son' }).click())).garder_hauteur).toBe(false);
	await unSeul(joue, 'silence', () => bouton(page, 'Couper le son de la piste 1').click());
	expect(joue.envois('changer_musique').at(-1)!.pistes.map(({ coupee }) => coupee)).toEqual([true, false]);
	await expect(bouton(page, 'Remettre le son de la piste 1')).toHaveAttribute('aria-pressed', 'true');
});

/** Note chaque place du morceau « a » dessinée à l'écran. */
const suivrePlaces = (page: Page) => page.evaluate(() => {
	const places: number[] = [];
	(window as unknown as { places: number[] }).places = places;
	const voir = () => {
		const lue = parseFloat(document.querySelector<HTMLElement>('[data-partie="a"]')!.parentElement!.style.left);
		if (places.at(-1) !== lue) places.push(lue);
		requestAnimationFrame(voir);
	};
	voir();
});
const places = (page: Page) => page.evaluate(() => (window as unknown as { places: number[] }).places);
const troisPas = async (page: Page) => { await morceau(page, 'a').focus(); for (let fois = 0; fois < 3; fois += 1) await page.keyboard.press('Shift+ArrowRight'); };
const debuts = ({ envois }: Montage) => envois('changer_musique').map(({ pistes }) => partieDe(pistes, 'a').debut_s);

test('trois gestes rapides et un moteur lent : trois envois dans l’ordre, aucun retour en arrière', async ({ page }) => {
	const joue = await montage(page, { pistes: DEUX() });
	await jouer(page);
	const lacher = await retenir(page, 'changer_musique');
	await suivrePlaces(page);
	await troisPas(page);
	// Une annonce d'avant les gestes relit l'état du moteur, encore à zéro : l'écran garde ce que la personne a posé.
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	await page.waitForTimeout(300);
	expect(debuts(joue)).toEqual([]);
	lacher();
	await expect.poll(() => debuts(joue)).toEqual([1, 2, 3]);
	await page.waitForTimeout(500);
	const vues = await places(page);
	expect(vues).toEqual([...vues].sort((un, deux) => un - deux));
	expect(vues.at(-1)).toBeCloseTo(25, 1);
});

test('le deuxième refusé : l’écran rend l’état du moteur et le dit, le troisième ne part pas', async ({ page }) => {
	let demandes = 0;
	const joue = await montage(page, { pistes: DEUX(), refus: { get changer_musique() { demandes += 1; return demandes === 2 ? REFUS.changeAilleurs : undefined; } } });
	await jouer(page);
	const lacher = await retenir(page, 'changer_musique');
	await troisPas(page);
	lacher();
	await expect(avis(page)).toContainText(`${REFUS.changeAilleurs.message} La musique est revenue comme avant.`);
	await page.waitForTimeout(400);
	expect(debuts(joue)).toEqual([1, 2]);
	await expect(page.locator('.morceau').first()).toHaveAttribute('style', /left: 8\.3/);
	// L'écran repart de l'état du moteur.
	await morceau(page, 'a').focus();
	await page.keyboard.press('Shift+ArrowRight');
	await expect.poll(() => debuts(joue)).toEqual([1, 2, 2]);
});

const RETIRE: ActionPassee = { id: 'a1', le: '2026-03-04T10:20:00Z', quoi: 'Morceau retiré', video: 'v1', par: 'utilisateur', annulable: true, annulee: false };
/** La touche prend l'« Annuler » de l'avis, le bouton cherche la dernière action de la vidéo : deux chemins. */
const ANNULER: [string, (page: Page) => Promise<void>][] = [
	['la touche', (page) => page.keyboard.press('ControlOrMeta+z')],
	['le bouton des pistes', (page) => page.locator('.outils-pistes').getByRole('button', { name: 'Annuler' }).click()],
];
for (const [par, annuler] of ANNULER) {
	test(`un geste fait pendant une annulation, par ${par}, garde le morceau qu’elle a rendu`, async ({ page }) => {
		const joue = await montage(page, { pistes: [piste('p1', partie('a', 'matin', 0, { duree_s: 3 }), partie('b', 'pluie', 5, { duree_s: 3 }))], reponses: { historique: [RETIRE] } });
		await jouer(page);
		const avant = structuredClone(joue.etat.fiche.musique.pistes);
		// Le moteur annule tout de suite ; seule sa réponse tarde.
		let lacher = () => {};
		const attente = new Promise<void>((suite) => { lacher = suite; });
		let annulee = false;
		await page.route('**/agir', async (route) => {
			if (route.request().postDataJSON().type !== 'annuler') return route.fallback();
			joue.etat.fiche.musique.pistes = avant;
			joue.etat.fiche.revision += 1;
			annulee = true;
			await attente;
			await route.fulfill({ json: { type: 'annuler', donnees: { quoi: 'Morceau retiré' } } });
			void joue.dire();
		});
		await morceau(page, 'a').focus();
		await page.keyboard.press('Delete');
		await expect(avis(page)).toContainText('Morceau retiré');
		await annuler(page);
		await expect.poll(() => annulee).toBe(true);
		const place = () => page.locator('.morceau', { has: morceau(page, 'b') }).getAttribute('style');
		const depart = await place();
		await morceau(page, 'b').press('ArrowRight');
		await expect.poll(place, 'l’écran suit le geste sans attendre').not.toBe(depart);
		lacher();
		await expect.poll(() => joue.envois('changer_musique').map(({ geste }) => geste)).toEqual(['retirer', 'deplacer']);
		await expect(page.locator('.morceau')).toHaveCount(2);
		await page.waitForTimeout(500);
		await expect(page.locator('.morceau')).toHaveCount(2);
		const { pistes } = joue.etat.fiche.musique;
		expect(partieDe(pistes, 'a').debut_s).toBe(0);
		expect(partieDe(pistes, 'b').debut_s).toBeCloseTo(5.1, 3);
	});
}

test('les pistes s’agrandissent, dans le temps et en hauteur', async ({ page }) => {
	await montage(page, { pistes: DEUX() });
	await jouer(page);
	const avant = await parSeconde(page);
	await bouton(page, 'Agrandir les pistes').click();
	await expect.poll(() => parSeconde(page)).toBeGreaterThan(1.9 * avant);
	await page.locator('.outils-pistes button').first().focus();
	await page.keyboard.press('ControlOrMeta+0');
	await expect.poll(() => parSeconde(page)).toBeCloseTo(avant, 0);
	const pistes = page.locator('.pistes');
	const hauteur = async () => (await pistes.boundingBox())!.height;
	const depart = await hauteur();
	// Chaque séparation est sur le bord qu'elle règle, pas en travers de la fenêtre.
	const milieu = async (nom: string, axe: 'x' | 'y', cote: 'width' | 'height') => { const place = (await page.getByRole('separator', { name: nom }).boundingBox())!; return place[axe] + place[cote] / 2; };
	expect(Math.abs(await milieu('Hauteur des pistes', 'y', 'height') - (await pistes.boundingBox())!.y)).toBeLessThan(2);
	expect(Math.abs(await milieu('Largeur du volet de droite', 'x', 'width') - (await page.locator('.inspecteur').boundingBox())!.x)).toBeLessThan(6);
	await page.getByRole('separator', { name: 'Hauteur des pistes' }).focus();
	await page.keyboard.press('Shift+ArrowUp');
	await expect.poll(hauteur).toBeGreaterThan(depart + 40);
});
