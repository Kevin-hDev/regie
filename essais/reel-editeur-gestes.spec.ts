// Monter sur les vraies commandes : les gestes et leur annulation, un fichier perdu qu'on redonne, une IA qui passe pendant un geste.
import { readdirSync, renameSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';
import type { Montage } from '../ecrans/plateforme/contrat/Montage.ts';
import { tirer } from './montageDonnees.ts';
import { suivreErreurs } from './regard.ts';
import { test, type VraiBanc } from './vraiBanc.ts';

const outil = (page: Page, nom: string) => page.getByRole('toolbar').getByRole('button', { name: nom, exact: true });
const plans = (page: Page) => page.locator('.morceau.plan [data-partie]');

/** Trois plans de trois secondes : semis, arrosage, puis la photo. */
async function ouvrir(page: Page, reel: VraiBanc) {
	reel.film('Films/Pain/montage.mp4');
	for (const [nom, modele] of [['a-semis.mp4', 'h264.mp4'], ['b-arrosage.mp4', 'h264.mp4'], ['c-recolte.jpg', 'mire.jpg']] as const) reel.film(`Apport/${nom}`, modele);
	await reel.preparer('Films', 'dossier', 'Apport');
	await page.goto(`${reel.adresse}/#/videos/montages`);
	await page.getByRole('button', { name: 'Nouveau montage' }).click();
	const feuille = page.getByRole('dialog', { name: 'Nouveau montage' });
	await feuille.getByRole('textbox').fill('Semis au balcon');
	await feuille.getByRole('button', { name: 'Créer' }).click();
	await expect(page).toHaveURL(/#\/montage\//);
	const video = await reel.id('Semis au balcon');
	const lire = async () => {
		const lu = await reel.agir<'lire_montage'>({ type: 'lire_montage', video });
		if (lu.type !== 'ouvert') throw new Error(`Montage ${lu.type}`);
		return lu.vu;
	};
	await page.getByRole('button', { name: 'Choisir des fichiers' }).click();
	await page.getByRole('dialog').getByRole('button', { name: /Le[s]? copier à côté de la vidéo/ }).click();
	await expect(plans(page)).toHaveCount(3);
	await expect.poll(async () => (await lire()).a_preparer, { timeout: 30_000 }).toBe(0);
	return { video, lire, ecrit: async () => (await lire()).montage };
}
/** Un montage sans ce qui change à chaque écriture. */
const fond = ({ revision: _revision, modifie_le: _date, ...reste }: Montage) => reste;
const durees = ({ plans: ecrits }: Montage) => ecrits.map(({ duree_s }) => Math.round(duree_s * 10) / 10);
async function auTrait(page: Page, t: number, dureeS: number) {
	const boites = await plans(page).evaluateAll((boutons) => boutons.map((bouton) => bouton.getBoundingClientRect()).map(({ left, right }) => [left, right]));
	const [debut, fin] = [Math.min(...boites.map(([gauche]) => gauche)), Math.max(...boites.map(([, droite]) => droite))];
	const regle = (await page.locator('.pistes-montage .graduations').boundingBox())!;
	await page.mouse.click(debut + ((t + 1 / 60) / dureeS) * (fin - debut), regle.y + regle.height / 2);
}

test('couper, enlever avant, déplacer, puis annuler trois fois rend le montage de départ', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const erreurs = suivreErreurs(page);
	const { ecrit } = await ouvrir(page, reel);
	const depart = await ecrit();
	expect(durees(depart)).toEqual([3, 3, 3]);

	await auTrait(page, 1.5, 9);
	await outil(page, 'Couper ici').click();
	await expect.poll(async () => durees(await ecrit())).toEqual([1.5, 1.5, 3, 3]);
	await auTrait(page, 4, 9);
	await outil(page, 'Enlever ce qui est avant').click();
	await expect.poll(async () => durees(await ecrit())).toEqual([1.5, 1.5, 2, 3]);
	const ordre = (await ecrit()).plans.map(({ id }) => id);
	const large = (await plans(page).nth(0).boundingBox())!.width;
	await tirer(page, page.locator(`[data-partie="${ordre[0]}"]`), large * 1.4);
	await expect.poll(async () => (await ecrit()).plans.map(({ id }) => id)).toEqual([ordre[1], ordre[0], ordre[2], ordre[3]]);
	await expect(plans(page)).toHaveCount(4);

	for (const attendues of [[1.5, 1.5, 2, 3], [1.5, 1.5, 3, 3], [3, 3, 3]]) {
		await outil(page, 'Annuler').click();
		await expect.poll(async () => durees(await ecrit())).toEqual(attendues);
	}
	expect(fond(await ecrit())).toEqual(fond(depart));
	await expect(plans(page)).toHaveCount(3);
	expect(erreurs).toEqual([]);
});

test('« Retrouver le fichier » : un fichier effacé se redonne, et son plan reprend', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const { lire, ecrit } = await ouvrir(page, reel);
	const [avant] = (await ecrit()).plans;
	const perdu = (await ecrit()).medias.find(({ id }) => id === avant.media)!;
	if (perdu.origine.type !== 'fichier') throw new Error('La vidéo choisie devait être un fichier.');
	const { chemin } = perdu.origine;
	const copie = readdirSync(reel.racine, { recursive: true, encoding: 'utf8' }).find((lieu) => lieu.endsWith(chemin))!;
	renameSync(reel.chemin(copie), reel.chemin('parti.mp4'));
	await page.reload();
	await expect(page.locator('.morceau.plan[data-absent]')).toHaveCount(1);
	expect(Object.values((await lire()).medias).filter(({ fichier }) => fichier !== 'present')).toHaveLength(1);

	// Un seul fichier à choisir : le même film, sous un autre nom.
	for (const nom of ['a-semis.mp4', 'b-arrosage.mp4', 'c-recolte.jpg']) renameSync(reel.chemin(`Apport/${nom}`), reel.chemin(`${nom}.range`));
	reel.film('Apport/semis-retrouve.mp4');
	await page.locator('.morceau.plan').getByRole('button', { name: 'Retrouver le fichier' }).click();
	await page.getByRole('dialog').getByRole('button', { name: /Le copier à côté de la vidéo/ }).click();
	await expect(page.locator('.morceau.plan[data-absent]')).toHaveCount(0, { timeout: 20_000 });
	await expect.poll(async () => { const { medias, a_preparer } = await lire(); return [Object.values(medias).every(({ fichier }) => fichier === 'present'), a_preparer]; }, { timeout: 30_000 }).toEqual([true, 0]);
	const apres = await ecrit();
	expect(apres.plans).toHaveLength(3);
	expect(apres.plans[0]).toMatchObject({ id: avant.id, debut_s: avant.debut_s, duree_s: avant.duree_s });
	expect(apres.medias.find(({ id }) => id === apres.plans[0].media)!.nom).toContain('retrouve');
});

test('une IA qui change le montage pendant un geste : les deux restent', async ({ page, reel }) => {
	test.setTimeout(90_000);
	const { video, ecrit } = await ouvrir(page, reel);
	const { revision, plans: [semis, arrosage, photo] } = await ecrit();
	const large = (await plans(page).nth(0).boundingBox())!.width;
	await tirer(page, page.locator(`[data-partie="${semis.id}"]`), large * 1.4, 0, { tenir: true });
	await reel.agir<'changer_montage'>({ type: 'changer_montage', video, revision, geste: 'retirer', aimant: true, changements: [{ quoi: 'retirer_plan', id: photo.id }] });
	// Le temps que l'annonce arrive à l'écran, geste toujours tenu.
	await page.waitForTimeout(800);
	expect((await ecrit()).plans.map(({ id }) => id)).toEqual([semis.id, arrosage.id]);
	await page.mouse.up();
	await expect.poll(async () => (await ecrit()).plans.map(({ id }) => id)).toEqual([arrosage.id, semis.id]);
	await expect(plans(page)).toHaveCount(2);
});
