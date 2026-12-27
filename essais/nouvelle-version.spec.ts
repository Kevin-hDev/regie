// Le bouton de la nouvelle version, au-dessus de Réglages : l'installer, la suivre, l'arrêter. Banc joué.
import { expect, test, type Page } from '@playwright/test';
import type { EtatTravail } from '../ecrans/plateforme/contrat/EtatTravail.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import type { VersionVue } from '../ecrans/plateforme/contrat/VersionVue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc } from './videoDonnees.ts';

const DEPOT = 'https://github.com/Kevin-hDev/regie';
const PAGE = `${DEPOT}/releases/latest`;
const SORTIE: VersionVue = { chercher: true, nouvelle: '1.2.0', installable: true, depot: DEPOT, page: PAGE };
const INSTALLER = 'Installer la version 1.2.0. Régie se ferme, puis se rouvre toute seule.';
const ARRETER = 'Arrêter : Mise à jour de Régie';
const travail = (etat: EtatTravail): Travail => ({ id: 'maj-1', genre: 'mise_a_jour', video: null, etat });

async function ouvrir(page: Page, vue: VersionVue = SORTIE) {
	const gestes: unknown[] = [];
	const joue = await banc(page, { version: vue, mettre_a_jour: travail({ type: 'en_attente' }), arreter_travail: null });
	await page.route('**/geste', (route) => {
		gestes.push(route.request().postDataJSON());
		return route.fulfill({ json: null });
	});
	await page.goto('/#/');
	await expect.poll(() => demandees(joue.demandes, 'travaux')).toBeGreaterThan(0);
	const zone = page.locator('.nouvelle-version');
	return { ...joue, gestes, zone, bouton: zone.getByRole('button', { name: /1\.2\.0/ }), suivre: (etat: EtatTravail) => joue.annoncer({ type: 'travail', travail: travail(etat) }) };
}
const demandees = (demandes: { type: string }[], type: string) => demandes.filter((une) => une.type === type).length;

test('au repos : l\'icône et le numéro, juste au-dessus de Réglages', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { bouton, zone, demandes } = await ouvrir(page);
	await expect(bouton).toHaveText('1.2.0');
	await expect(bouton).toHaveAccessibleName(INSTALLER);
	const reglages = (await page.getByRole('link', { name: 'Réglages', exact: true }).boundingBox())!;
	const boite = (await zone.boundingBox())!;
	expect(boite.y + boite.height).toBeLessThanOrEqual(reglages.y);
	expect(reglages.y - boite.y - boite.height).toBeLessThan(12);
	const icones = await page.locator('.nouvelle-version svg, a[href="#/reglages"] svg').evaluateAll((toutes) => toutes.map((une) => { const { x, width } = une.getBoundingClientRect(); return x + width / 2; }));
	expect(Math.abs(icones[0]! - icones[1]!)).toBeLessThan(1);
	expect(demandees(demandes, 'mettre_a_jour')).toBe(0);
	await capture(page, 'nouvelle-version-repos');
	await bouton.hover();
	await expect(page.getByRole('tooltip')).toHaveText(INSTALLER);
	await capture(page, 'nouvelle-version-survol');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('un clic l\'installe : ce qui est reçu se voit, un second clic ne relance rien', async ({ page }) => {
	const { bouton, zone, demandes, suivre } = await ouvrir(page);
	await bouton.click();
	await expect.poll(() => demandees(demandes, 'mettre_a_jour')).toBe(1);
	await suivre({ type: 'en_cours', part: 0.426 });
	await expect(zone).toHaveText(/1\.2\.0\s*42\s%/u);
	expect(await bouton.locator('.coupe').evaluate((nom) => nom.scrollWidth - nom.clientWidth)).toBeLessThanOrEqual(0);
	expect((await zone.getByRole('button', { name: ARRETER }).boundingBox())!.width).toBeLessThan(40);
	await expect(bouton).toHaveAccessibleName(/^La version 1\.2\.0 arrive\. Tu peux continuer/);
	await expect(bouton).toBeFocused();
	await expect(zone.getByRole('button', { name: ARRETER })).toBeVisible();
	await capture(page, 'nouvelle-version-en-cours');
	await bouton.click({ force: true });
	await suivre({ type: 'en_cours', part: 1 });
	await expect(zone).toHaveText(/1\.2\.0\s*En attente/);
	expect(await bouton.locator('.coupe').evaluate((nom) => nom.scrollWidth - nom.clientWidth)).toBeLessThanOrEqual(0);
	await expect(bouton).toHaveAccessibleName(/^La version 1\.2\.0 est prête/);
	await capture(page, 'nouvelle-version-prete');
	await sansFauteGrave(page);
	await suivre({ type: 'fini', adresse: null });
	await expect(zone.getByRole('button', { name: ARRETER })).toHaveCount(0);
	await bouton.click({ force: true });
	expect(demandees(demandes, 'mettre_a_jour')).toBe(1);
});

test('s\'arrête d\'un clic, puis se redemande', async ({ page }) => {
	const { bouton, zone, demandes, suivre } = await ouvrir(page);
	await bouton.click();
	await suivre({ type: 'en_cours', part: 0.1 });
	await zone.getByRole('button', { name: ARRETER }).click();
	await expect.poll(() => demandes.filter((une) => une.type === 'arreter_travail')).toEqual([{ type: 'arreter_travail', travail: 'maj-1' }]);
	await suivre({ type: 'arrete' });
	await expect(bouton).toHaveAccessibleName(INSTALLER);
	await expect(page.locator('.avis')).toHaveCount(0);
	await bouton.click();
	await expect.poll(() => demandees(demandes, 'mettre_a_jour')).toBe(2);
});

test('un échec se dit, et le bouton resservit', async ({ page }) => {
	const { bouton, suivre } = await ouvrir(page);
	await bouton.click();
	await suivre({ type: 'en_cours', part: 0.5 });
	await suivre({ type: 'echec', message: 'La nouvelle version n\'est pas arrivée en entier. Réessaie.' });
	await expect(page.locator('.avis')).toContainText('pas arrivée en entier');
	await expect(bouton).toHaveAccessibleName(INSTALLER);
	await expect(bouton).not.toHaveAttribute('aria-disabled');
	await capture(page, 'nouvelle-version-echec');
});

test('demandée par une IA : son avancée se voit aussi', async ({ page }) => {
	const { bouton, zone, suivre } = await ouvrir(page);
	await expect(bouton).toHaveText('1.2.0');
	await suivre({ type: 'en_cours', part: 0.7 });
	await expect(zone).toHaveText(/70\s%/u);
});

test('quand Régie ne peut pas se remplacer, le bouton ouvre la page de la version', async ({ page }) => {
	const { bouton, demandes, gestes } = await ouvrir(page, { ...SORTIE, installable: false });
	await expect(bouton).toHaveAccessibleName('Voir la page de la version 1.2.0, pour la télécharger.');
	await bouton.click();
	await expect.poll(() => gestes).toEqual([{ geste: 'ouvrir_lien', adresse: PAGE }]);
	expect(demandees(demandes, 'mettre_a_jour')).toBe(0);
});

for (const [cas, vue] of [['à jour', { ...SORTIE, nouvelle: null }], ['recherche éteinte', { ...SORTIE, chercher: false }]] as const) {
	test(`${cas} : pas de bouton`, async ({ page }) => {
		const { demandes, zone } = await ouvrir(page, vue);
		await expect.poll(() => demandees(demandes, 'version')).toBeGreaterThan(0);
		await expect(page.getByRole('link', { name: 'Réglages', exact: true })).toBeVisible();
		await expect(zone).toHaveCount(0);
	});
}

test('au clavier : Tab l\'atteint avant Réglages, Entrée le lance', async ({ page }) => {
	const { bouton, demandes } = await ouvrir(page);
	await bouton.focus();
	await page.keyboard.press('Shift+Tab');
	await page.keyboard.press('Tab');
	await expect(bouton).toBeFocused();
	await capture(page, 'nouvelle-version-clavier');
	await page.keyboard.press('Enter');
	await expect.poll(() => demandees(demandes, 'mettre_a_jour')).toBe(1);
});

test('fenêtre la plus petite : dans la barre ouverte, rien ne déborde', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	const { zone, suivre } = await ouvrir(page);
	await suivre({ type: 'en_cours', part: 1 });
	await page.getByRole('button', { name: 'Montrer la barre' }).click();
	await zone.scrollIntoViewIfNeeded();
	await expect(zone).toBeInViewport({ ratio: 1 });
	expect(await zone.evaluate((une) => une.scrollWidth - une.clientWidth)).toBeLessThanOrEqual(0);
	await capture(page, 'nouvelle-version-etroit');
});
