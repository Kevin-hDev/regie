// Pendant et après un export : la part sur l'onglet, « Arrêter », l'avis de fin et « Recommencer », qu'il vienne d'ici ou d'une IA.
import type { Cible } from '../ecrans/plateforme/contrat/Cible.ts';
import { FINI, avis, bouton, enCours, feuille, ouvrirAExporter, travailExport } from './exportDonnees.ts';
import { montagePlein, partie, piste, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const DE_BASE = montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5))] });
const DEMANDE = { type: 'exporter_montage', video: 'v1', nom: 'Recette du pain', taille: '1080p', images_par_s: 30, qualite: 'conseillee', srt: false };
const lu = detail('vertical');
const FINIE = { ...lu, fiche: { ...lu.fiche, fabriques: { finale: { chemin: 'film/jardin-finale.mp4', repere: { octets: 1, bouts: 'x' } } } } };

const onglet = (page: Page) => page.getByRole('navigation', { name: 'Onglets', exact: true }).getByRole('listitem').first();
const travaux = (page: Page) => page.getByRole('list', { name: 'Travaux en cours' });
async function partir(page: Page) {
	await bouton(page).click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	await expect(feuille(page)).toHaveCount(0);
}

test('la même part partout, le montage reste modifiable, et l’arrêt demandé ne se dit pas comme une panne', async ({ page }) => {
	const { envois, dire, gestes } = await ouvrirAExporter(page, DE_BASE);
	await partir(page);
	await dire(enCours(0.624));
	await expect(bouton(page)).toHaveText(/^Arrêter62\s%$/);
	await expect(onglet(page).locator('.rondeau')).toHaveAttribute('style', /0\.624/);
	await expect(onglet(page).locator('.part')).toHaveText(/^62\s%$/);
	await expect(onglet(page).getByRole('button').first()).toHaveAccessibleName(/^Recette du pain .*62\s%$/);
	await expect(travaux(page)).toHaveText(/Export62\s%/);
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-cours-${THEME}`);
	// D'un autre écran, l'onglet ne parle plus de cette vidéo : la barre, elle, le dit encore.
	await page.goto('/#/videos');
	await expect(onglet(page).locator('.rondeau')).toHaveCount(0);
	await expect(travaux(page)).toBeVisible();
	await page.goto('/#/video/v1');
	await expect(onglet(page).locator('.part')).toHaveText(/^62\s%$/);
	await page.goto('/#/montage/v1');
	await pose(page, 'f').click();
	await page.keyboard.press('Delete');
	await expect.poll(() => gestes.length).toBe(1);
	await avis(page).getByRole('button', { name: 'Fermer' }).click();
	await bouton(page).click();
	await expect.poll(() => envois('arreter_travail')).toEqual([{ type: 'arreter_travail', travail: 'x1' }]);
	await dire(travailExport({ type: 'arrete' }));
	await expect(bouton(page)).toHaveText('Exporter');
	await expect(onglet(page).locator('.rondeau')).toHaveCount(0);
	await expect(avis(page)).toHaveCount(0);
});

test('la fin se dit une fois, où qu’on soit : montrer le fichier, voir la vidéo', async ({ page }) => {
	const montres: Cible[] = [];
	const liste = { travaux: [enCours(0.5)] };
	const { dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE, travaux: () => liste.travaux });
	await page.route('**/geste', (route) => { montres.push(route.request().postDataJSON().cible); return route.fulfill({ json: null }); });
	await expect(bouton(page)).toHaveText(/^Arrêter50\s%$/);
	await page.goto('/#/videos');
	await dire(travailExport(FINI));
	liste.travaux = [travailExport(FINI)];
	await expect(avis(page)).toContainText('jardin-finale.mp4 est prêt');
	await expect(avis(page)).not.toHaveAttribute('data-erreur');
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-avis-${THEME}`);
	await avis(page).getByRole('button', { name: /^Montrer dans / }).click();
	await expect.poll(() => montres).toEqual([{ type: 'video', video: 'v1', chemin: 'film/jardin-finale.mp4' }]);
	await expect(avis(page)).toHaveCount(0);
	// Rechargée, la page relit un export fini : il est déjà dit.
	await page.reload();
	await expect(page.locator('main')).toBeVisible();
	await dire(enCours(0.2, 'x2'));
	await expect(travaux(page)).toBeVisible();
	await expect(avis(page)).toHaveCount(0);
	await dire(travailExport(FINI, 'x2'));
	await avis(page).getByRole('button', { name: 'Voir la vidéo' }).click();
	await expect(page).toHaveURL(/#\/video\/v1$/);
});

test('fini pendant que la page se recharge : l’avis attend la page', async ({ page }) => {
	const liste = { travaux: [enCours(0.9)] };
	await ouvrirAExporter(page, DE_BASE, { video: FINIE, travaux: () => liste.travaux });
	await expect(bouton(page)).toHaveText(/^Arrêter90\s%$/);
	liste.travaux = [travailExport(FINI)];
	await page.reload();
	await expect(avis(page)).toContainText('jardin-finale.mp4 est prêt');
	await page.reload();
	await expect(pose(page, 'a')).toBeVisible();
	await expect(avis(page)).toHaveCount(0);
});

test('un échec dit les mots du moteur, et « Recommencer » relance la même demande', async ({ page }) => {
	const message = 'La vidéo n’a pas pu être dessinée jusqu’au bout. Recommence, ou choisis une taille plus petite.';
	const { envois, dire } = await ouvrirAExporter(page, DE_BASE);
	await partir(page);
	await page.goto('/#/videos');
	await dire(travailExport({ type: 'echec', message }));
	await expect(avis(page)).toContainText(message);
	await expect(avis(page)).toHaveAttribute('data-erreur');
	await capture(page, `editeur-exporter-echec-${THEME}`);
	await avis(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect.poll(() => envois('exporter_montage')).toEqual([DEMANDE, DEMANDE]);
	await expect(avis(page)).toHaveCount(0);
});

test('l’export d’une IA se montre pareil ; raté, « Recommencer » ouvre la feuille', async ({ page }) => {
	const { envois, dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await dire(enCours(0.31, 'ia'));
	await expect(bouton(page)).toHaveText(/^Arrêter31\s%$/);
	await expect(onglet(page).locator('.part')).toHaveText(/^31\s%$/);
	await bouton(page).click();
	await expect.poll(() => envois('arreter_travail')).toEqual([{ type: 'arreter_travail', travail: 'ia' }]);
	await dire(travailExport(FINI, 'ia'));
	await expect(avis(page)).toContainText('jardin-finale.mp4 est prêt');
	await page.goto('/#/videos');
	await dire(travailExport({ type: 'echec', message: 'Il n’y a plus de place.' }, 'ia2'));
	await avis(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect(page).toHaveURL(/#\/montage\/v1$/);
	await expect(feuille(page)).toBeVisible();
	expect(envois('exporter_montage')).toEqual([]);
});
