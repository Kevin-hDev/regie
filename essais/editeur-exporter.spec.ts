// La feuille « Exporter » : ce qu'elle dit de la vidéo, ce qu'elle envoie, et ce qui l'empêche de partir.
import { retenir } from './bancJoue.ts';
import { video } from './donneesEcrans.ts';
import { bouton, enCours, feuille, ouvrirAExporter, quiPrevient } from './exportDonnees.ts';
import { montagePlein, partie, piste, pose } from './montagePlein.ts';
import { expect, test } from './page.ts';
import { auClavier, capture, sansFauteGrave } from './regard.ts';
import { FAIT, detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const COMMANDE = process.platform === 'darwin' ? 'Meta' : 'Control';
const CONSEILLE = { type: 'exporter_montage', video: 'v1', nom: 'Recette du pain', taille: '1080p', images_par_s: 30, qualite: 'conseillee', srt: false };
const DE_BASE = montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5))] });

test('la feuille dit ce que sera la vidéo, et envoie ce qu’elle montre', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE);
	await bouton(page).click();
	const ici = feuille(page);
	await expect(ici).toContainText('0:24, 1080 × 1920');
	await expect(ici).toContainText(/Régie l'enregistre sous «\sRecette du pain-finale\.mp4\s»\./);
	await expect(ici).toContainText('Vidéo MP4');
	await expect(ici.locator('.avertit')).toHaveCount(0);
	await expect(ici.getByRole('radiogroup', { name: 'Images par seconde' }).getByRole('radio')).toHaveText(['24', '30', '60']);
	// Une image dessinée : la toile n'est pas restée vide.
	await expect.poll(() => ici.locator('canvas').evaluate((toile: HTMLCanvasElement) => toile.width > 0 && !toile.hidden)).toBe(true);
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-${THEME}`);
	const poids = () => ici.locator('.pied-export .discret').innerText();
	const avant = await poids();
	expect(avant).toMatch(/^Environ \d+,?\d*\s[MG]o$/);
	await ici.getByRole('radio', { name: '720p' }).click();
	await expect(ici).toContainText('0:24, 720 × 1280');
	await ici.getByRole('radio', { name: '60' }).click();
	await ici.getByRole('radio', { name: 'Légère' }).click();
	expect(await poids()).not.toBe(avant);
	await ici.getByRole('textbox').fill('Le pain du jardin');
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect(ici).toHaveCount(0);
	expect(envois('exporter_montage')).toEqual([{ type: 'exporter_montage', video: 'v1', nom: 'Le pain du jardin', taille: '720p', images_par_s: 60, qualite: 'legere', srt: false }]);
	expect(envois('classer')).toEqual([]);
	await expect(bouton(page)).toHaveText('Arrêter');
	await expect(bouton(page)).toBeFocused();
});

test('au clavier seul : la commande ouvre, Échap rend la main, Entrée exporte, et les choix restent', async ({ page }) => {
	const { envois, dire } = await ouvrirAExporter(page, DE_BASE);
	const ici = feuille(page);
	await auClavier(page, 'Exporter');
	await expect(ici.getByRole('textbox')).toBeFocused();
	await page.keyboard.type(' au levain');
	// « Changer… » (le dossier), « Fichier », puis « Taille ».
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	await page.keyboard.press('ArrowLeft');
	await page.keyboard.press('Escape');
	await expect(ici).toHaveCount(0);
	await expect(bouton(page)).toBeFocused();
	// D'un autre écran, on revient aux mêmes choix.
	await page.goto('/#/videos');
	await expect(bouton(page)).toHaveCount(0);
	await page.goto('/#/montage/v1');
	await expect(pose(page, 'a')).toBeVisible();
	await page.keyboard.press(`${COMMANDE}+e`);
	const nom = await ici.getByRole('textbox').inputValue();
	expect(nom).toContain('au levain');
	await expect(ici.getByRole('radio', { name: '720p' })).toBeChecked();
	// Entrée, tenue sur le bouton, ouvre la feuille sans l'envoyer.
	await page.keyboard.press('Escape');
	await bouton(page).focus();
	for (let fois = 0; fois < 5; fois += 1) await page.keyboard.down('Enter');
	await page.keyboard.up('Enter');
	await expect(ici.getByRole('textbox')).toBeFocused();
	expect(envois('exporter_montage')).toEqual([]);
	// La feuille rend la main au bouton : Entrée, tenue, ne lance qu'une fois et n'arrête pas ce qu'elle vient de lancer.
	await page.keyboard.down('Enter');
	await expect(ici).toHaveCount(0);
	await dire(enCours(0.1));
	await expect(bouton(page)).toContainText('Arrêter');
	await expect(bouton(page)).toBeFocused();
	for (let fois = 0; fois < 5; fois += 1) await page.keyboard.down('Enter');
	await page.keyboard.up('Enter');
	expect(envois('exporter_montage')).toEqual([{ ...CONSEILLE, nom, taille: '720p' }]);
	expect(envois('arreter_travail')).toEqual([]);
	// Un export tourne : la commande n'en ouvre pas un second.
	await page.keyboard.press(`${COMMANDE}+e`);
	await expect(ici).toHaveCount(0);
});

test('un nom vide ne part pas ; un nom étrange dit sous quel fichier il se range ; un nom pris se dit', async ({ page }) => {
	const lu = detail('vertical');
	const { envois } = await ouvrirAExporter(page, DE_BASE, { video: { ...lu, fichiers: [...lu.fichiers, { ...lu.fichiers[0]!, chemin: 'jardin-finale.mp4', nom: 'Jardin-finale.mp4' }] } });
	await bouton(page).click();
	const ici = feuille(page);
	const champ = ici.getByRole('textbox');
	for (const vide of ['', '   ']) {
		await champ.fill(vide);
		await expect(ici).toContainText('Donne un nom à la vidéo.');
		await expect(ici.getByRole('button', { name: 'Exporter' })).toHaveAttribute('aria-disabled', 'true');
		await champ.press('Enter');
		await ici.getByRole('button', { name: 'Exporter' }).click({ force: true });
	}
	for (const [nom, fichier] of [['../../secret', '_._secret-finale.mp4'], ['semis/avril', 'semis_avril-finale.mp4'], ['Été à l’étang', 'Été à l’étang-finale.mp4']]) {
		await champ.fill(nom!);
		await expect(ici, nom).toContainText(new RegExp(`Régie l'enregistre sous «\\s${fichier!.replaceAll('.', '\\.')}\\s»`));
	}
	await champ.fill('jardin');
	await expect(ici).toContainText(/«\sjardin-finale\.mp4\s» est déjà là\. Si c'est la version d'avant/);
	await champ.fill('n'.repeat(260));
	expect((await champ.inputValue()).length).toBe(200);
	expect(await ici.evaluate((un) => un.scrollWidth <= un.clientWidth)).toBe(true);
	expect(envois('exporter_montage')).toEqual([]);
	await champ.press('Enter');
	await expect.poll(() => envois('exporter_montage').map(({ nom }) => nom.length)).toEqual([200]);
});

test('rien dans le montage : le bouton est éteint et dit pourquoi', async ({ page }) => {
	await ouvrirAExporter(page, montagePlein({ plans: [], pistes: [] }));
	await expect(bouton(page)).toHaveAttribute('aria-disabled', 'true');
	await bouton(page).click({ force: true });
	await page.keyboard.press(`${COMMANDE}+e`);
	await expect(feuille(page)).toHaveCount(0);
	await page.mouse.move(0, 0);
	await bouton(page).hover();
	await expect(page.getByText("Ajoute une image, une vidéo ou un son avant d'exporter.").last()).toBeVisible();
	await capture(page, 'editeur-exporter-vide');
});

test('un fichier manquant empêche de partir, et la feuille le nomme', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, montagePlein({ perdu: 'compost' }));
	await bouton(page).click();
	const ici = feuille(page);
	await expect(ici.getByRole('alert')).toHaveText(/Il manque «\scompost\.mp4\s»\. Retrouve-le dans le montage, puis exporte\./);
	await expect(ici.getByRole('button', { name: 'Exporter' })).toHaveAttribute('aria-disabled', 'true');
	await ici.getByRole('textbox').press('Enter');
	expect(envois('exporter_montage')).toEqual([]);
	await sansFauteGrave(page);
	await capture(page, 'editeur-exporter-manque');
});

test('une piste coupée et un son trop long se disent, sans empêcher de partir', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, quiPrevient(montagePlein()));
	await bouton(page).click();
	const ici = feuille(page);
	await expect(ici.locator('.avertit')).toHaveText([/^Son coupé, absent de la vidéo\s: .+\.$/, /^Aucune image à partir de .+\s: la fin sera sur fond noir\.$/]);
	await capture(page, 'editeur-exporter-previent');
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect.poll(() => envois('exporter_montage')).toEqual([CONSEILLE]);
});

test('un refus du moteur reste dans la feuille, avec ce qu’on y a réglé ; deux clics n’envoient qu’une demande', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE);
	const message = "Un export est déjà en cours. Attends la fin, ou arrête-le.";
	let refuser = true;
	await page.route('**/agir', (route) => (refuser && route.request().postDataJSON().type === 'exporter_montage' ? route.fulfill({ status: 400, json: { code: 'occupe', message, reessayable: true } }) : route.fallback()));
	await bouton(page).click();
	const ici = feuille(page);
	await ici.getByRole('radio', { name: '4K' }).click();
	await ici.getByRole('button', { name: 'Exporter' }).click();
	await expect(ici.getByRole('alert')).toHaveText('Un export est déjà en cours. Attends la fin, ou arrête-le.');
	await capture(page, 'editeur-exporter-refus');
	refuser = false;
	const lacher = await retenir(page, 'exporter_montage');
	const partir = ici.getByRole('button', { name: 'Exporter' });
	// Pas un double clic : la feuille se resserre quand l'erreur s'en va, et le second tomberait à côté.
	await partir.click();
	await expect(ici.getByRole('alert')).toHaveCount(0);
	await partir.click({ force: true });
	await capture(page, 'editeur-exporter-envoi');
	lacher();
	await expect(ici).toHaveCount(0);
	// Une seconde demande attendrait son tour : elle partirait après la réponse à la première.
	await page.waitForTimeout(400);
	expect(envois('exporter_montage')).toEqual([{ ...CONSEILLE, taille: '4k' }]);
});

for (const allume of [true, false]) test(`une vidéo à trier ${allume ? 'se range une fois l’export parti' : 'reste à trier si on le veut'}`, async ({ page }) => {
	const { demandes } = await ouvrirAExporter(page, DE_BASE, { classer: FAIT, videos: [video(1, { id: 'v1', titre: 'Recette du pain', montage: true, affiche: null, etape: { type: 'a_trier' } })] });
	await bouton(page).click();
	const ranger = feuille(page).getByRole('switch', { name: /Ranger dans «\sÀ finir\s»/ });
	await expect(ranger).toBeChecked();
	if (!allume) await ranger.click();
	await feuille(page).getByRole('button', { name: 'Exporter' }).click();
	const partis = () => demandes.filter(({ type }) => type === 'classer' || type === 'exporter_montage');
	await expect.poll(partis).toEqual([CONSEILLE, ...(allume ? [{ type: 'classer', videos: ['v1'], etape: { type: 'en_cours', liste: 'l', etape: 'montage' } }] : [])]);
});
