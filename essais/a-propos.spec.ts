// Le bas des réglages : zones cachées, journal, à propos, licences et nouvelle version. Banc joué.
import { expect, test, type Page } from './page.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { VersionVue } from '../ecrans/plateforme/contrat/VersionVue.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc } from './videoDonnees.ts';

const DEPOT = 'https://github.com/Kevin-hDev/regie';
const PAGE = `${DEPOT}/releases/latest`;
const AUCUNE: VersionVue = { chercher: true, nouvelle: null, installable: false, depot: DEPOT, page: PAGE };
const SORTIE: VersionVue = { ...AUCUNE, nouvelle: '0.2.0' };
const TEXTE = `Régie est faite avec les briques ci-dessous.\n\n${Array.from({ length: 200 }, (_, rang) => `brique-${rang} 1.0.0 — MIT`).join('\n')}\n\n${'un-mot-sans-coupure'.repeat(20)}\n`;
const REFUS: Erreur = { code: 'introuvable', message: "Ce fichier n'est plus là.", reessayable: false };

async function reglages(page: Page, depart: VersionVue = AUCUNE) {
	const etat = { vue: depart, licences: true, refus: null as Erreur | null };
	const pannes: { demander_version?: Erreur } = {};
	const gestes: unknown[] = [];
	const joue = await banc(page, {
		version: () => etat.vue,
		demander_version: () => etat.vue,
		mettre_a_jour: { id: 'maj-1', genre: 'mise_a_jour', video: null, etat: { type: 'en_attente' } },
		chercher_versions: ({ oui }: { oui: boolean }) => (etat.vue = { ...etat.vue, chercher: oui }),
	}, pannes);
	await page.route('**/geste', (route) => {
		gestes.push(route.request().postDataJSON());
		return etat.refus ? route.fulfill({ status: 400, json: etat.refus }) : route.fulfill({ json: null });
	});
	await page.route('**/licences.txt', (route) => (etat.licences ? route.fulfill({ contentType: 'text/plain; charset=utf-8', body: TEXTE }) : route.fulfill({ status: 404, body: '' })));
	await page.goto('/#/reglages/version');
	const zone = (name: string) => page.getByRole('region', { name, exact: true });
	const aPropos = zone('À propos');
	return { ...joue, etat, pannes, gestes, aPropos, journal: zone('Journal'), zones: zone('Texte caché par les boutons'), interrupteur: aPropos.getByRole('switch', { name: 'Chercher les nouvelles versions' }) };
}

const bouton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

test('les trois sections et leurs textes', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { zones, journal, aPropos } = await reglages(page);
	await page.goto('/#/reglages/comptes');
	await expect(zones).toContainText('te montre ce qu\'ils cachent, dans le contrôle de chaque vidéo.');
	await expect(zones.getByRole('listitem').filter({ hasText: 'TikTok' })).toContainText(/Relevé le \d+/);
	await expect(zones).toContainText('regarde ta vidéo dans leur appli.');
	await page.goto('/#/reglages/version');
	await expect(journal).toContainText('ni nom de fichier, ni dossier, ni texte à toi');
	await expect(aPropos).toContainText('Régie est gratuite, et son code est ouvert à tous sous licence MIT.');
	await expect(aPropos).toContainText('Version 0.1.0');
	await expect(aPropos).toContainText('Rien ne s\'installe tout seul.');
	await expect(aPropos.locator('.bandeau')).toHaveCount(0);
	await expect(page.locator('.reglages > section > h2')).toHaveText(['Historique', 'Journal', 'À propos']);
	await aPropos.scrollIntoViewIfNeeded();
	await capture(page, 'a-propos');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('l’interrupteur au clavier, puis le code s’ouvre', async ({ page }) => {
	const { interrupteur, demandes, gestes } = await reglages(page);
	await expect(interrupteur).toHaveAttribute('aria-checked', 'true');
	await interrupteur.press('Space');
	await expect(interrupteur).toHaveAttribute('aria-checked', 'false');
	await expect.poll(() => demandes.filter(({ type }) => type === 'chercher_versions')).toEqual([{ type: 'chercher_versions', oui: false }]);
	await bouton(page, 'Voir le code').press('Enter');
	await expect.poll(() => gestes).toEqual([{ geste: 'ouvrir_lien', adresse: DEPOT }]);
});

test('une version plus récente : le bandeau et sa page', async ({ page }) => {
	const { aPropos, gestes, etat, annoncer } = await reglages(page);
	await expect(aPropos).toContainText('Version 0.1.0');
	etat.vue = SORTIE;
	await annoncer({ type: 'version' });
	await expect(aPropos.locator('.bandeau')).toContainText('La version 0.2.0 est sortie.');
	await expect(page.locator('.avis')).toHaveCount(0);
	await aPropos.getByRole('button', { name: 'Voir la page' }).click();
	await expect.poll(() => gestes).toEqual([{ geste: 'ouvrir_lien', adresse: PAGE }]);
});

test('chercher maintenant : à jour, en panne, puis une version à installer', async ({ page }) => {
	const { aPropos, etat, pannes, demandes } = await reglages(page, { ...AUCUNE, chercher: false });
	const chercher = bouton(page, 'Chercher maintenant');
	const compte = (type: string) => demandes.filter((une) => une.type === type).length;
	await chercher.press('Enter');
	await expect(page.locator('.avis')).toContainText('Régie est déjà à jour.');
	await expect(chercher).toBeFocused();
	pannes.demander_version = { code: 'interne', message: "Régie n'a pas pu joindre GitHub.", reessayable: true };
	await chercher.click();
	await expect(page.locator('.avis[data-erreur]')).toContainText('joindre GitHub');
	delete pannes.demander_version;
	etat.vue = { ...SORTIE, chercher: false, installable: true };
	await chercher.click();
	await expect(aPropos.locator('.bandeau')).toContainText('La version 0.2.0 est sortie.');
	expect(compte('demander_version')).toBe(3);
	await aPropos.scrollIntoViewIfNeeded();
	await capture(page, 'chercher-maintenant');
	await sansFauteGrave(page);
	await aPropos.getByRole('button', { name: 'Installer', exact: true }).click();
	await expect.poll(() => compte('mettre_a_jour')).toBe(1);
	await expect(page.locator('.nouvelle-version')).toBeVisible();
});

test('le journal se montre, et un refus se dit', async ({ page }) => {
	const { gestes, etat } = await reglages(page);
	await bouton(page, 'Montrer le journal').click();
	await expect.poll(() => gestes).toEqual([{ geste: 'montrer', cible: { type: 'journal' } }]);
	await expect(page.locator('.avis')).toHaveCount(0);
	etat.refus = REFUS;
	await bouton(page, 'Montrer le journal').click();
	await expect(page.locator('.avis[data-erreur]')).toContainText(REFUS.message);
});

test('les licences s’ouvrent, défilent au clavier, se ferment par Échap', async ({ page }) => {
	await reglages(page);
	const ouvre = bouton(page, 'Licences des programmes');
	await ouvre.press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Licences des programmes' });
	const texte = feuille.getByRole('region', { name: 'Licences des programmes' });
	await expect(texte).toContainText('brique-199');
	await texte.focus();
	const corps = feuille.locator('.corps-feuille');
	await page.keyboard.press('PageDown');
	await expect.poll(() => corps.evaluate((element) => element.scrollTop)).toBeGreaterThan(0);
	expect(await feuille.locator('.corps-feuille, .licences').evaluateAll((elements) => elements.every((element) => element.scrollWidth <= element.clientWidth + 1))).toBe(true);
	await capture(page, 'licences');
	await sansFauteGrave(page);
	await page.keyboard.press('Escape');
	await expect(feuille).toHaveCount(0);
	await expect(ouvre).toBeFocused();
});

test('licences illisibles, puis « Réessayer »', async ({ page }) => {
	const { etat } = await reglages(page);
	etat.licences = false;
	await bouton(page, 'Licences des programmes').click();
	const feuille = page.getByRole('dialog', { name: 'Licences des programmes' });
	await expect(feuille).toContainText("Les licences n'ont pas pu être lues. Relance Régie ; si ça continue, réinstalle-la.");
	etat.licences = true;
	await feuille.getByRole('button', { name: 'Réessayer' }).click();
	await expect(feuille).toContainText('brique-199');
});

test('à 640 de large, rien ne déborde', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	const { aPropos } = await reglages(page, SORTIE);
	await expect(aPropos.locator('.bandeau')).toBeVisible();
	const debordent = await page.locator('main, .reglages > section, .reglages > section *').evaluateAll((elements) => elements.filter((element) => element.scrollWidth > element.clientWidth + 1 && !element.matches('.lu-seulement, .coupe, input, select')).map((element) => element.outerHTML.slice(0, 80)));
	expect(debordent).toEqual([]);
	await aPropos.scrollIntoViewIfNeeded();
	await capture(page, 'a-propos-640');
	await sansFauteGrave(page);
});
