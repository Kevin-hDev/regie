// Le modèle qui écoute, dans le volet Paroles et dans les Réglages : le même code, les mêmes gestes. Avec un banc joué.
import { expect, test, type Page } from './page.ts';
import { REFUS } from './motsDuMoteur.ts';
import { ecoutee, outil, travail, volet } from './parolesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const JAMAIS = { ecoute: null };
const ABSENT = outil({ type: 'absent' });
const COMMENCE = outil({ type: 'commence', octets: 700_000_000 });
const reglages = (page: Page) => page.getByRole('region', { name: 'Paroles et sous-titres' });
const LIEUX: [string, string, (page: Page) => ReturnType<typeof volet>][] = [['le volet', 'video/v1?onglet=paroles', volet], ['les Réglages', 'reglages/videos', reglages]];

for (const [ou, adresse, zone] of LIEUX) {
	const nom = adresse.split('/')[0];

	test(`dans ${ou} : ce qu’est le modèle, le télécharger, l’arrêter, le reprendre, jusqu’au bout`, async ({ page }) => {
		const erreurs = suivreErreurs(page);
		const { tenu, avancer, annoncer, envois } = await ecoutee(page, { paroles: JAMAIS, outil: ABSENT, adresse });
		await expect(zone(page)).toContainText(/«\smodèle\s»\s: un gros fichier \(1,6\sGo\) qui a appris à reconnaître la parole.*sur ton ordinateur\. Tes vidéos n'en sortent pas/);
		await expect(zone(page)).toContainText('Licence : MIT');
		await zone(page).scrollIntoViewIfNeeded();
		await capture(page, `modele-absent-${nom}`);
		await sansFauteGrave(page);
		const telecharger = zone(page).getByRole('button', { name: 'Télécharger (1,6 Go)' });
		await telecharger.focus();
		await page.keyboard.press('Enter');
		await expect.poll(() => envois('telecharger_modele').length).toBe(1);
		await expect(zone(page)).toContainText('Installation du modèle : en attente');
		await avancer('0', { type: 'en_cours', part: 0.43 });
		await expect(zone(page)).toContainText('Installation du modèle : 43 %');
		await expect(zone(page).getByRole('progressbar', { name: 'Installation du modèle' })).toHaveJSProperty('value', 0.43);
		await expect(zone(page).getByRole('button', { name: 'Choisir le fichier déjà là' })).toHaveCount(0);
		const arreter = zone(page).getByRole('button', { name: 'Arrêter' });
		await expect(arreter).toBeFocused();
		await page.keyboard.press('Enter');
		tenu.outil = COMMENCE;
		await annoncer({ type: 'outil_ecoute' });
		await expect(zone(page)).toContainText('Déjà là : 700 Mo sur 1,6 Go');
		const reprendre = zone(page).getByRole('button', { name: 'Reprendre' });
		await expect(reprendre).toBeFocused();
		await page.keyboard.press('Enter');
		await avancer('1', { type: 'en_cours', part: 0.99 });
		await expect(zone(page)).toContainText('99 %');
		tenu.outil = outil({ type: 'pret' });
		await annoncer({ type: 'outil_ecoute' });
		await avancer('1', { type: 'fini', adresse: null });
		await expect(zone(page).getByRole('progressbar')).toHaveCount(0);
		// Le bouton « Arrêter » est parti avec le téléchargement : le clavier reste dans la zone.
		await expect(zone(page).getByRole('button').first()).toBeFocused();
		await expect(zone(page).getByRole('button', { name: nom === 'video' ? 'Écouter la vidéo' : 'Effacer le modèle' })).toBeVisible();
		expect(erreurs).toEqual([]);
	});

	test(`dans ${ou} : choisir le fichier déjà là, quel que soit le nom de ce travail ; un autre fichier est refusé`, async ({ page }) => {
		const refus = { choisir_modele: REFUS.autreFichier } as { choisir_modele?: typeof REFUS.autreFichier };
		const { avancer, envois } = await ecoutee(page, { paroles: JAMAIS, outil: ABSENT, adresse, refus });
		const choisir = zone(page).getByRole('button', { name: 'Choisir le fichier déjà là' });
		await choisir.click();
		await expect(zone(page).getByRole('alert')).toHaveText(REFUS.autreFichier.message);
		delete refus.choisir_modele;
		await choisir.click();
		await expect.poll(() => envois('choisir_modele').at(-1)).toEqual({ type: 'choisir_modele', lieu: '/Téléchargements/ggml-large-v3-turbo.bin' });
		await expect(zone(page)).toContainText('Installation du modèle : en attente');
		await avancer('0', { type: 'en_cours', part: 0.6 });
		await expect(zone(page)).toContainText('Installation du modèle : 60 %');
		await expect(zone(page).getByRole('alert')).toHaveCount(0);
		await avancer('0', { type: 'echec', message: REFUS.autreFichier.message });
		await expect(zone(page).getByRole('alert')).toHaveText(REFUS.autreFichier.message);
		await expect(choisir).toBeVisible();
	});

	test(`dans ${ou} : sans moyen de télécharger, seul le fichier à choisir est proposé, avec son nom`, async ({ page }) => {
		await ecoutee(page, { paroles: JAMAIS, outil: { ...ABSENT, telechargeable: false }, adresse, fichiers: [] });
		await expect(zone(page)).toContainText('Prends le fichier « ggml-large-v3-turbo.bin » sur sa page, puis choisis-le ici.');
		await expect(zone(page).getByRole('button', { name: /Télécharger|Reprendre/ })).toHaveCount(0);
		// Renoncer au choix ne lance rien.
		await zone(page).getByRole('button', { name: 'Choisir le fichier déjà là' }).click();
		await expect(zone(page)).toContainText('Pas encore installé');
	});

	test(`dans ${ou} : un téléchargement coupé dit pourquoi, et se reprend ; en route, il se retrouve`, async ({ page }) => {
		const { avancer } = await ecoutee(page, { paroles: JAMAIS, outil: COMMENCE, adresse, travaux: [travail('telechargement', { type: 'en_cours', part: 0.2 })] });
		await expect(zone(page)).toContainText('Installation du modèle : 20 %');
		await avancer('telechargement', { type: 'echec', message: REFUS.coupe.message });
		await expect(zone(page).getByRole('alert')).toHaveText(REFUS.coupe.message);
		await expect(zone(page).getByRole('button', { name: 'Reprendre' })).toBeVisible();
		await zone(page).scrollIntoViewIfNeeded();
		await capture(page, `modele-coupe-${nom}`);
		await sansFauteGrave(page);
		// Sans le finir, sa place se récupère.
		await zone(page).getByRole('button', { name: 'Effacer le téléchargement' }).click();
		await expect(page.locator('.avis')).toContainText('Téléchargement effacé');
		await expect(zone(page)).toContainText('Pas encore installé');
		await expect(zone(page).getByRole('button', { name: /Effacer/ })).toHaveCount(0);
	});
}

test('Réglages : effacer dit avant ce que ça change, et un refus se dit', async ({ page }) => {
	const refus = { effacer_modele: REFUS.enTravail } as { effacer_modele?: typeof REFUS.enTravail };
	const { envois } = await ecoutee(page, { adresse: 'reglages/videos', refus });
	await expect(reglages(page)).toContainText("L'effacer libère 1,6 Go. Tes paroles restent, mais il faudra le réinstaller pour écouter une autre vidéo.");
	await reglages(page).scrollIntoViewIfNeeded();
	await capture(page, 'modele-pret');
	await sansFauteGrave(page);
	await bouton(page, 'Effacer le modèle').click();
	await expect(page.locator('.avis')).toContainText(REFUS.enTravail.message);
	delete refus.effacer_modele;
	await bouton(page, 'Effacer le modèle').focus();
	await page.keyboard.press('Enter');
	await expect(page.locator('.avis')).toContainText('Modèle effacé');
	await expect(reglages(page)).toContainText('Pas encore installé');
	await expect(bouton(page, 'Choisir le fichier déjà là')).toBeFocused();
	expect(envois('effacer_modele')).toHaveLength(2);
});

test('Réglages : le programme manquant se dit, sa page s’ouvre dans le navigateur', async ({ page }) => {
	const ouverts: unknown[] = [];
	await ecoutee(page, { adresse: 'reglages/videos', outil: { ...ABSENT, programme: false } });
	await page.route('**/geste', (route) => { ouverts.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
	await expect(reglages(page).locator('.bandeau')).toContainText(REFUS.sansProgramme.message);
	await bouton(page, "Sa page d'origine").click();
	await expect.poll(() => JSON.stringify(ouverts)).toContain('https://huggingface.co/ggerganov/whisper.cpp');
});
