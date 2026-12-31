// Le dossier d'un export : celui de la vidéo, un autre choisi, et ce que l'avis de fin dit de la copie.
import type { Cible } from '../ecrans/plateforme/contrat/Cible.ts';
import type { CopieExport } from '../ecrans/plateforme/contrat/CopieExport.ts';
import { FINI, avis, bouton, feuille, ouvrirAExporter, travailExport } from './exportDonnees.ts';
import { montagePlein, partie, piste } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const DE_BASE = montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5))] });
const lu = detail('vertical');
const FINIE = { ...lu, fiche: { ...lu.fiche, fabriques: { finale: { chemin: 'film/jardin-finale.mp4', repere: { octets: 1, bouts: 'x' } } } } };
const AILLEURS = '/Volumes/Cle du jardin/Films a montrer au club de jardinage';
const COPIE = `${AILLEURS}/jardin-finale-2.mp4`;

async function choisir(page: Page) {
	await page.route('**/choisir', (route) => route.fulfill({ json: AILLEURS }));
	await feuille(page).getByRole('button', { name: 'Changer…' }).click();
}

test('la feuille montre le dossier, en prend un autre, le garde pour la vidéo, et le remet', async ({ page }) => {
	const { envois, dire } = await ouvrirAExporter(page, DE_BASE);
	await bouton(page).click();
	const ici = feuille(page);
	await expect(ici.locator('.dossier-export')).toContainText('Vidéos');
	await expect(ici.getByRole('button', { name: 'Remettre' })).toHaveCount(0);
	await capture(page, `editeur-exporter-dossier-depart-${THEME}`);
	await choisir(page);
	await expect(ici.locator('.dossier-export')).toContainText(AILLEURS);
	await expect(ici).toContainText('Régie en garde aussi une dans le dossier de la vidéo, pour la suite.');
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-dossier-choisi-${THEME}`);
	// Fermée puis rouverte, elle le montre toujours.
	await page.keyboard.press('Escape');
	await bouton(page).click();
	await expect(ici.locator('.dossier-export')).toContainText(AILLEURS);
	await ici.getByRole('button', { name: 'Remettre' }).click();
	await expect(ici.locator('.dossier-export')).not.toContainText(AILLEURS);
	await choisir(page);
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect(ici).toHaveCount(0);
	expect(envois('exporter_montage').map((une) => une.dossier)).toEqual([AILLEURS]);
	// « Recommencer » renvoie le dossier avec le reste.
	await dire(travailExport({ type: 'echec', message: 'La vidéo n’a pas pu être dessinée.' }));
	await avis(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect.poll(() => envois('exporter_montage').map((une) => une.dossier)).toEqual([AILLEURS, AILLEURS]);
});

test('au clavier, Entrée sur « Changer… » et « Remettre » fait ce que dit le bouton, sans exporter', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE);
	await bouton(page).click();
	const ici = feuille(page);
	await page.route('**/choisir', (route) => route.fulfill({ json: AILLEURS }));
	await ici.getByRole('button', { name: 'Changer…' }).press('Enter');
	await expect(ici.locator('.dossier-export')).toContainText(AILLEURS);
	await ici.getByRole('button', { name: 'Remettre' }).press('Enter');
	await expect(ici.locator('.dossier-export')).not.toContainText(AILLEURS);
	await expect(ici).toBeVisible();
	expect(envois('exporter_montage')).toEqual([]);
});

test('ailleurs, l’aide sous le nom ne promet aucun remplacement, et le refus d’avant s’efface', async ({ page }) => {
	await ouvrirAExporter(page, DE_BASE);
	const message = 'Le dossier choisi pour l’export est introuvable. Rebranche son disque, ou choisis-en un autre.';
	await page.route('**/agir', (route) => (route.request().postDataJSON().type === 'exporter_montage' ? route.fulfill({ status: 400, json: { code: 'introuvable', message, reessayable: true } }) : route.fallback()));
	await bouton(page).click();
	const ici = feuille(page);
	await choisir(page);
	await expect(ici).toContainText("sans rien remplacer : un numéro s'ajoute au nom si besoin.");
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect(ici.getByRole('alert')).toHaveText(message);
	await ici.getByRole('button', { name: 'Remettre' }).click();
	await expect(ici.getByRole('alert')).toHaveCount(0);
	await expect(ici).not.toContainText('sans rien remplacer');
});

test('désigner le dossier de la vidéo revient à ne rien changer', async ({ page }) => {
	await ouvrirAExporter(page, DE_BASE);
	await bouton(page).click();
	const ici = feuille(page);
	await page.route('**/choisir', (route) => route.fulfill({ json: 'v' }));
	const choisi = page.waitForResponse('**/choisir');
	await ici.getByRole('button', { name: 'Changer…' }).click();
	await choisi;
	await expect(ici.locator('.dossier-export')).toContainText('Vidéos');
	await expect(ici.getByRole('button', { name: 'Remettre' })).toHaveCount(0);
	await expect(ici).not.toContainText('Régie en garde aussi une');
});

test('le film de départ disparu, la feuille montre le dossier de la vidéo, comme le moteur', async ({ page }) => {
	await ouvrirAExporter(page, DE_BASE, { video: { ...lu, musique: { ...lu.musique, depart: 'Rendus/parti.mp4' } } });
	await bouton(page).click();
	await expect(feuille(page).locator('.dossier-export')).toContainText('Vidéos');
	await expect(feuille(page).locator('.dossier-export')).not.toContainText('Rendus');
});

async function finir(page: Page, copie: CopieExport): Promise<Cible[]> {
	const montres: Cible[] = [];
	const { dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await page.route('**/geste', (route) => { montres.push(route.request().postDataJSON().cible); return route.fulfill({ json: null }); });
	await dire({ ...travailExport(FINI), copie });
	return montres;
}

test('la fin nomme la copie, et montre celle-là', async ({ page }) => {
	const montres = await finir(page, { lieu: COPIE });
	await expect(avis(page)).toContainText('jardin-finale-2.mp4 est prêt');
	await expect(avis(page)).not.toHaveAttribute('data-erreur');
	await capture(page, `editeur-exporter-dossier-fin-${THEME}`);
	await avis(page).getByRole('button', { name: /^Montrer dans / }).click();
	await expect.poll(() => montres).toEqual([{ type: 'lieu', lieu: COPIE }]);
});

test('une copie ratée se dit, et montre la vidéo restée chez elle', async ({ page }) => {
	const montres = await finir(page, { panne: 'Le disque est plein. Libère de la place, puis recommence.' });
	await expect(avis(page)).toContainText('jardin-finale.mp4 est prêt, mais pas sa copie dans le dossier choisi.');
	await expect(avis(page)).toContainText('Libère de la place');
	await expect(avis(page)).toHaveAttribute('data-erreur');
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-dossier-rate-${THEME}`);
	await avis(page).getByRole('button', { name: /^Montrer dans / }).click();
	await expect.poll(() => montres).toEqual([{ type: 'video', video: 'v1', chemin: 'film/jardin-finale.mp4' }]);
});
