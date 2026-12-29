// Le volet Paroles : chaque état, écouter, réécouter, exporter. Avec un banc joué.
import { expect, test, type Page } from './page.ts';
import { retenir } from './bancJoue.ts';
import { REFUS } from './motsDuMoteur.ts';
import { PHRASES, ecoute, ecoutee, lignes, mot, outil, travail, volet } from './parolesDonnees.ts';
import { capture, auClavier as parTab, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const JAMAIS = { ecoute: null };
/** Depuis la barre des volets : ce qui la précède a ses propres essais. */
const auClavier = async (page: Page, nom: string) => { await bouton(page, 'Autres volets : Paroles').focus(); await parTab(page, nom); };
const avis = (page: Page) => page.locator('.avis');

test('le volet s’ouvre par le menu « Autres volets », au clavier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ecoutee(page, { adresse: 'video/v1?onglet=retours' });
	await bouton(page, 'Autres volets').focus();
	await page.keyboard.press('Enter');
	await page.getByRole('menuitemradio', { name: 'Paroles' }).press('Enter');
	await expect(page).toHaveURL(/onglet=paroles$/);
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await expect(lignes(page).first()).toContainText('Ce pain, on ne le pétrit jamais.');
	await expect(page.locator('.onglets [role="tab"]')).toHaveCount(4);
	await expect(volet(page)).toContainText('Français, écoutées le 4 mars');
	await capture(page, 'paroles');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

const EMPECHEES: [string, Parameters<typeof ecoutee>[1], string][] = [
	['fichier introuvable', { paroles: { empeche: { type: 'fichier_absent', etat: 'introuvable' }, ...JAMAIS } }, 'Fichier introuvable.'],
	['disque absent', { paroles: { empeche: { type: 'fichier_absent', etat: 'source_absente' }, ...JAMAIS } }, 'disque'],
	['sans son', { paroles: { empeche: { type: 'sans_son' }, ...JAMAIS } }, "Cette vidéo n'a pas de son : il n'y a rien à écouter."],
	['programme absent', { paroles: JAMAIS, outil: outil({ type: 'pret' }, { programme: false }) }, REFUS.sansProgramme.message],
];
for (const [cas, options, attendu] of EMPECHEES) {
	test(`rien à écouter : ${cas}`, async ({ page }) => {
		await ecoutee(page, options);
		await expect(volet(page).locator('.message p')).toContainText(attendu);
		await expect(volet(page).getByRole('button')).toHaveCount(0);
		await sansFauteGrave(page);
	});
}

test('la lecture se fait attendre, puis échoue : « Réessayer » la refait', async ({ page }) => {
	const refus = { paroles: REFUS.rate } as { paroles?: typeof REFUS.rate };
	await ecoutee(page, { refus });
	await expect(volet(page)).toContainText(REFUS.rate.message);
	delete refus.paroles;
	await bouton(page, 'Réessayer').click();
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await page.goto('about:blank');
	const lacher = await retenir(page, 'paroles');
	await page.goto('/#/video/v1?onglet=paroles');
	await expect(volet(page)).toContainText('Lecture en cours…');
	lacher();
	await expect(lignes(page)).toHaveCount(PHRASES.length);
});

test('écouter : la langue au choix, l’avancement, arrêter, recommencer, et les paroles arrivent', async ({ page }) => {
	const { tenu, avancer, annoncer, envois } = await ecoutee(page, { paroles: JAMAIS });
	const langue = volet(page).getByRole('button', { name: 'Langue parlée' });
	await expect(langue).toContainText('Reconnue toute seule');
	await langue.click();
	await expect(page.getByRole('menuitemradio')).toHaveCount(15);
	await capture(page, 'paroles-langues');
	await page.getByRole('menuitemradio', { name: 'Espagnol' }).click();
	await auClavier(page, 'Écouter la vidéo');
	await expect.poll(() => envois('ecouter')).toEqual([{ type: 'ecouter', video: 'v1', langue: 'es' }]);
	await expect(volet(page)).toContainText('Écoute de la vidéo : en attente');
	await avancer('0', { type: 'en_cours', part: 0.21 });
	await expect(volet(page)).toContainText('Écoute de la vidéo : 21 %');
	await expect(volet(page).getByRole('progressbar')).toHaveJSProperty('value', 0.21);
	await expect(bouton(page, 'Arrêter').and(volet(page).locator('.bouton'))).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => envois('arreter_travail')).toEqual([{ type: 'arreter_travail', travail: '0' }]);
	await expect(bouton(page, 'Écouter la vidéo')).toBeFocused();
	await expect(langue).toContainText('Espagnol');
	await page.keyboard.press('Enter');
	await avancer('1', { type: 'en_cours', part: 0.9 });
	await expect(volet(page)).toContainText('90 %');
	tenu.paroles = { empeche: null, ecoute: ecoute(PHRASES, { langue: 'es' }), du_montage: null };
	await annoncer({ type: 'videos', videos: ['v1'] });
	await avancer('1', { type: 'fini', adresse: null });
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await expect(volet(page)).toContainText('Espagnol, écoutées le 4 mars');
	await expect(volet(page).getByRole('progressbar')).toHaveCount(0);
	// Le bouton « Arrêter » est parti avec l'écoute : le clavier reste dans le volet.
	await expect(bouton(page, 'Réécouter')).toBeFocused();
});

test('l’écoute rate : pourquoi, et de quoi recommencer ; un refus se dit au même endroit', async ({ page }) => {
	const refus: Parameters<typeof ecoutee>[1] = { ecouter: REFUS.sansModele } as never;
	await ecoutee(page, { paroles: JAMAIS, travaux: [travail('ecoute', { type: 'echec', message: REFUS.disquePlein.message })], refus: refus as never });
	await expect(volet(page).getByRole('alert')).toHaveText(REFUS.disquePlein.message);
	await bouton(page, 'Écouter la vidéo').click();
	await expect(volet(page).getByRole('alert')).toHaveText(REFUS.sansModele.message);
	await expect(bouton(page, 'Écouter la vidéo')).toBeVisible();
	await sansFauteGrave(page);
});

test('une écoute en route se retrouve en revenant sur la vidéo', async ({ page }) => {
	await ecoutee(page, { paroles: JAMAIS, travaux: [travail('ecoute', { type: 'en_cours', part: 0.5 }), travail('ecoute', { type: 'en_cours', part: 0.1 }, 'v2', 'autre')] });
	await expect(volet(page)).toContainText('Écoute de la vidéo : 50 %');
	await page.getByRole('link', { name: 'Accueil' }).click();
	await page.goBack();
	await expect(volet(page)).toContainText('Écoute de la vidéo : 50 %');
});

test('personne n’y parle : c’est dit, et la vidéo peut se réécouter dans une autre langue', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute([]) } });
	await expect(volet(page)).toContainText("Aucune parole dans cette vidéo. Si quelqu'un y parle, réécoute-la en choisissant sa langue.");
	await expect(page.getByRole('button', { name: 'Exporter les sous-titres' })).toHaveCount(0);
	await bouton(page, 'Réécouter').click();
	await expect(volet(page).getByRole('button', { name: 'Langue parlée' })).toBeVisible();
});

test('réécouter : ce que ça remplace se lit avant le clic, et les paroles restent là pendant ce temps', async ({ page }) => {
	const { avancer, envois } = await ecoutee(page);
	await auClavier(page, 'Réécouter');
	await expect(volet(page)).toContainText(/Réécouter remplace toutes ces paroles, tes corrections comprises\. Annuler \((⌘Z|Ctrl \+ Z)\) les rend\./);
	expect(envois('ecouter')).toEqual([]);
	await capture(page, 'paroles-reecouter');
	await sansFauteGrave(page);
	await bouton(page, 'Renoncer').focus();
	await page.keyboard.press('Enter');
	await expect(bouton(page, 'Remplacer les paroles')).toHaveCount(0);
	await expect(bouton(page, 'Réécouter')).toBeFocused();
	await page.keyboard.press('Enter');
	await bouton(page, 'Remplacer les paroles').click();
	await avancer('0', { type: 'en_cours', part: 0.4 });
	await expect(volet(page)).toContainText('40 %');
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await avancer('0', { type: 'echec', message: REFUS.disquePlein.message });
	await expect(volet(page).getByRole('alert')).toHaveText(REFUS.disquePlein.message);
	await bouton(page, 'Renoncer').click();
	await expect(volet(page).getByRole('alert')).toHaveCount(0);
});

test('l’écoute finie, relire les paroles ne rouvre rien et ne déplace pas la liste', async ({ page }) => {
	const { avancer, annoncer, demandes } = await ecoutee(page, { travaux: [travail('ecoute', { type: 'en_cours', part: 0.9 })] });
	await avancer('ecoute', { type: 'fini', adresse: null });
	await expect(volet(page).getByRole('progressbar')).toHaveCount(0);
	const avant = await lignes(page).first().boundingBox();
	const lues = () => demandes.filter(({ type }) => type === 'paroles').length;
	const deja = lues();
	const lacher = await retenir(page, 'paroles');
	await annoncer({ type: 'videos', videos: ['v1'] });
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await page.waitForTimeout(200);
	await expect(volet(page)).not.toContainText('Écoute de la vidéo');
	expect(await lignes(page).first().boundingBox()).toEqual(avant);
	lacher();
	await expect.poll(lues).toBeGreaterThan(deja);
});

test('paroles d’une version d’avant : c’est dit, rien n’est caché', async ({ page }) => {
	await ecoutee(page, { paroles: { ecoute: ecoute(PHRASES, { d_avant: true }) } });
	await expect(volet(page).locator('.bandeau')).toContainText("Ces paroles viennent de la version d'avant");
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await expect(bouton(page, 'Réécouter')).toHaveCount(1);
	await bouton(page, 'Réécouter').click();
	await expect(bouton(page, 'Remplacer les paroles')).toBeVisible();
	await capture(page, 'paroles-d-avant');
	await sansFauteGrave(page);
});

test('sans fichier, les paroles déjà écoutées restent lisibles ; réécouter dit ce qui manque', async ({ page }) => {
	await ecoutee(page, { paroles: { empeche: { type: 'fichier_absent', etat: 'introuvable' } } });
	await expect(lignes(page)).toHaveCount(PHRASES.length);
	await bouton(page, 'Réécouter').click();
	await expect(volet(page).locator('.message')).toContainText('Fichier introuvable.');
	await bouton(page, 'Renoncer').click();
	await expect(volet(page).locator('.message')).toHaveCount(0);
});

for (const [format, entree] of [['srt', 'Fichier .srt, le plus courant'], ['vtt', 'Fichier .vtt, pour les sites web']] as const) {
	test(`exporter en .${format} : à quoi ça sert, le dossier choisi, le nom du fichier écrit`, async ({ page }) => {
		const { envois } = await ecoutee(page);
		await auClavier(page, 'Exporter les sous-titres');
		await expect(page.getByRole('menu')).toContainText('À importer dans le réseau, ou dans ton logiciel de montage');
		await capture(page, 'paroles-exporter');
		await page.getByRole('menuitem', { name: entree }).press('Enter');
		await expect(avis(page)).toContainText(`« Recette du pain.${format} » est écrit dans « /Films/Sorties ».`);
		expect(envois('exporter_sous_titres')).toEqual([{ type: 'exporter_sous_titres', video: 'v1', format, lieu: '/Films/Sorties' }]);
	});
}

test('exporter : renoncer au dossier n’écrit rien, un refus se dit', async ({ page }) => {
	const refus = { exporter_sous_titres: REFUS.jamaisEcoutee };
	const { envois } = await ecoutee(page, { dossier: null, refus });
	const exporter = async () => { await bouton(page, 'Exporter les sous-titres').click(); await page.getByRole('menuitem', { name: /\.srt/ }).click(); };
	await exporter();
	await expect(mot(page, 'pain,')).toBeVisible();
	expect(envois('exporter_sous_titres')).toEqual([]);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Films' }));
	await exporter();
	await expect(avis(page)).toContainText(REFUS.jamaisEcoutee.message);
});
