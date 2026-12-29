// Autour de l'export : annuler, renoncer, rouvrir. Chaque geste ne fait que ce qu'il dit.
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { retenir } from './bancJoue.ts';
import { video } from './donneesEcrans.ts';
import { FINI, avis, bouton, enCours, feuille, ouvrirAExporter, travailExport } from './exportDonnees.ts';
import { montagePlein, partie, piste, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { FAIT, detail } from './videoDonnees.ts';

const COMMANDE = process.platform === 'darwin' ? 'Meta' : 'Control';
const DE_BASE = montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5))] });
const lu = detail('vertical');
const FINIE = { ...lu, fiche: { ...lu.fiche, fabriques: { finale: { chemin: 'film/jardin-finale.mp4', repere: { octets: 1, bouts: 'x' } } } } };
const A_TRIER = [video(1, { id: 'v1', titre: 'Recette du pain', montage: true, affiche: null, etape: { type: 'a_trier' } })];
const SANS_PLAN = "Ajoute une image, une vidéo ou un son avant d'exporter.";
const vider = (montage: MontageVu['montage']) => ({ ...montage, plans: [], pistes: [] });
const rendre = (montage: MontageVu['montage']) => ({ ...montage, plans: DE_BASE.montage.plans, pistes: DE_BASE.montage.pistes });

async function partir(page: Page) {
	await bouton(page).click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	await expect(feuille(page)).toHaveCount(0);
}

const FINS: [string, Travail, string][] = [
	['la réussite', travailExport(FINI), 'est prêt'],
	['l’échec', travailExport({ type: 'echec', message: 'Raté.' }), 'Raté.'],
];
for (const [quoi, fin, dit] of FINS) test(`annuler au clavier devant l’avis de ${quoi} défait le dernier geste, sans toucher aux boutons de l’avis`, async ({ page }) => {
	let montres = 0;
	const { dire, envois, gestes } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await page.route('**/geste', (route) => { montres += 1; return route.fulfill({ json: null }); });
	await partir(page);
	await dire(enCours(0.5));
	await pose(page, 'f').click();
	await page.keyboard.press('Delete');
	await expect.poll(() => gestes.length).toBe(1);
	await dire(fin);
	await expect(avis(page)).toContainText(dit);
	await page.keyboard.press(`${COMMANDE}+z`);
	await expect.poll(() => envois('annuler').length).toBe(1);
	expect(envois('exporter_montage')).toHaveLength(1);
	expect(montres).toBe(0);
});

test('un double clic sur « Exporter » laisse la feuille ouverte', async ({ page }) => {
	await ouvrirAExporter(page, DE_BASE);
	await bouton(page).dblclick();
	await expect(feuille(page)).toBeVisible();
	await page.waitForTimeout(300);
	await expect(feuille(page)).toBeVisible();
	// Un clic à côté la ferme toujours.
	await page.mouse.click(5, 400);
	await expect(feuille(page)).toHaveCount(0);
});

test('le dernier plan s’en va pendant que la feuille est ouverte : elle se ferme, dit pourquoi, et ne revient pas seule', async ({ page }) => {
	const { ailleurs } = await ouvrirAExporter(page, DE_BASE);
	await bouton(page).click();
	await expect(feuille(page)).toBeVisible();
	await ailleurs(vider);
	await expect(feuille(page)).toHaveCount(0);
	await expect(avis(page)).toContainText(SANS_PLAN);
	await ailleurs(rendre);
	await expect(pose(page, 'f')).toBeVisible();
	await page.waitForTimeout(300);
	await expect(feuille(page)).toHaveCount(0);
});

test('« Recommencer » sur un montage vidé dit ce qui manque', async ({ page }) => {
	const { ailleurs, dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await ailleurs(vider);
	await dire(travailExport({ type: 'echec', message: 'Raté.' }, 'ia'));
	await avis(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect(avis(page)).toContainText(SANS_PLAN);
	await ailleurs(rendre);
	await expect(pose(page, 'f')).toBeVisible();
	await page.waitForTimeout(300);
	await expect(feuille(page)).toHaveCount(0);
});

test('un nouvel export retire l’avis du précédent, pas celui d’une autre vidéo', async ({ page }) => {
	const { dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await dire({ ...travailExport({ type: 'echec', message: 'Raté ailleurs.' }, 'ailleurs'), video: 'v2' });
	await expect(avis(page)).toContainText('Raté ailleurs.');
	await dire(enCours(0.2, 'un'));
	await expect(bouton(page)).toContainText('20');
	await expect(avis(page)).toContainText('Raté ailleurs.');
	await dire(travailExport({ type: 'echec', message: 'Raté.' }, 'un'));
	await expect(avis(page)).toContainText('Raté.');
	await dire(enCours(0.4, 'deux'));
	await expect(bouton(page)).toContainText('40');
	await expect(avis(page)).toHaveCount(0);
});

test('un avis qui s’efface seul rend le clavier à ce qui l’avait', async ({ page }) => {
	const { dire } = await ouvrirAExporter(page, DE_BASE, { video: FINIE });
	await dire(travailExport({ type: 'echec', message: 'Raté.' }, 'un'));
	await pose(page, 'f').focus();
	await expect(pose(page, 'f')).toBeFocused();
	await avis(page).getByRole('button', { name: 'Recommencer' }).focus();
	await dire(enCours(0.4, 'deux'));
	await expect(avis(page)).toHaveCount(0);
	await expect(pose(page, 'f')).toBeFocused();
});

test('renoncer pendant que la demande part arrête l’export, et laisse la vidéo à trier', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE, { classer: FAIT, videos: A_TRIER });
	const lacher = await retenir(page, 'exporter_montage');
	await bouton(page).click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	await feuille(page).getByRole('button', { name: 'Renoncer' }).click();
	await expect(feuille(page)).toHaveCount(0);
	lacher();
	await expect.poll(() => envois('arreter_travail')).toEqual([{ type: 'arreter_travail', travail: 'x1' }]);
	expect(envois('classer')).toEqual([]);
});

test('un export refusé laisse la vidéo à trier', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE, { classer: FAIT, videos: A_TRIER });
	await page.route('**/agir', (route) => (route.request().postDataJSON().type === 'exporter_montage' ? route.fulfill({ status: 400, json: { code: 'occupe', message: 'Un export est déjà en cours.', reessayable: true } }) : route.fallback()));
	await bouton(page).click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	await expect(feuille(page).getByRole('alert')).toHaveText('Un export est déjà en cours.');
	expect(envois('classer')).toEqual([]);
});
