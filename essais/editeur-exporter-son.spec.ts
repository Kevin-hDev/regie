// Le son du montage exporté seul : la feuille ne montre que ce qui le règle, envoie le bon format, et la fin le dit prêt.
import type { Cible } from '../ecrans/plateforme/contrat/Cible.ts';
import { video } from './donneesEcrans.ts';
import { avis, bouton, enCours, feuille, ouvrirAExporter, quiPrevient, travailExport } from './exportDonnees.ts';
import { montagePlein, partie, piste } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { phrase } from './parolesDonnees.ts';
import { auClavier, capture, sansFauteGrave } from './regard.ts';
import { FAIT, detail } from './videoDonnees.ts';

const THEME = process.env.REGIE_THEME === 'light' ? 'clair' : 'sombre';
const DE_BASE = montagePlein({ pistes: [piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5))] });
const DEMANDE = { type: 'exporter_montage', video: 'v1', nom: 'Recette du pain', taille: '1080p', images_par_s: 30, qualite: 'conseillee', srt: false };
const lu = detail('vertical');
const avecSon = (nom: string, adresse: string | null = null) => ({ ...lu, fichiers: [...lu.fichiers, { ...lu.fichiers[0]!, chemin: `film/${nom}`, nom, genre: 'son' as const, role: null, adresse }] });

const sorte = (page: Page, nom: string) => feuille(page).getByRole('radiogroup', { name: 'Fichier' }).getByRole('radio', { name: nom });
const exporter = (page: Page) => feuille(page).getByRole('button', { name: 'Exporter' });

test('choisi à la souris, le son cache ce qui ne règle que l’image, et part dans son format', async ({ page }) => {
	const trier = video(1, { id: 'v1', titre: 'Recette du pain', montage: true, affiche: null, etape: { type: 'a_trier' } });
	const parle = { ...DE_BASE, montage: { ...DE_BASE.montage, sous_titres: { ...DE_BASE.montage.sous_titres, medias: [{ media: 'v1', phrases: [phrase('s1', 0, 2, 'On arrose les semis')] }] } } };
	const { envois } = await ouvrirAExporter(page, parle, { classer: FAIT, videos: [trier] });
	await bouton(page).click();
	const ici = feuille(page);
	const deLImage = [ici.locator('canvas'), ...['Taille', 'Images par seconde', 'Qualité'].map((name) => ici.getByRole('radiogroup', { name })), ici.getByRole('switch', { name: /Sous-titres à part/ }), ici.getByRole('switch', { name: /Ranger dans/ })];
	await expect(sorte(page, 'Vidéo MP4')).toBeChecked();
	for (const un of deLImage) await expect(un).toBeVisible();
	await ici.getByRole('switch', { name: /Sous-titres à part/ }).click();
	const poids = ici.locator('.pied-export .discret');
	await sorte(page, 'Son M4A').click();
	for (const un of deLImage) await expect(un).toHaveCount(0);
	await expect(ici).toContainText(/Régie l'enregistre sous «\sRecette du pain-son\.m4a\s»\./);
	await expect(ici).toContainText(/le son garde le montage tel qu'il est maintenant/);
	await expect(ici).not.toContainText('1080 × 1920');
	await expect(poids).toHaveText(/^Environ 768\sKo$/);
	await sansFauteGrave(page);
	await capture(page, `editeur-exporter-son-${THEME}`);
	await sorte(page, 'Son WAV').click();
	await expect(ici).toContainText(/«\sRecette du pain-son\.wav\s»/);
	await expect(poids).toHaveText(/^Environ 4,6\sMo$/);
	await exporter(page).click();
	await expect(ici).toHaveCount(0);
	expect(envois('exporter_montage')).toEqual([{ ...DEMANDE, format: 'wav' }]);
	// La vidéo n'est pas finie : elle reste à trier.
	expect(envois('classer')).toEqual([]);
});

test('au clavier : les flèches changent le fichier, Entrée exporte, et revenir à la vidéo rend ses réglages', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE);
	await auClavier(page, 'Exporter');
	// « Changer… », puis « Fichier ».
	await page.keyboard.press('Tab');
	await page.keyboard.press('Tab');
	await expect(sorte(page, 'Vidéo MP4')).toBeFocused();
	await page.keyboard.press('ArrowRight');
	await expect(sorte(page, 'Son M4A')).toBeChecked();
	await expect(sorte(page, 'Son M4A')).toBeFocused();
	await page.keyboard.press('ArrowLeft');
	const toile = feuille(page).locator('canvas');
	await expect.poll(() => toile.evaluate((une: HTMLCanvasElement) => une.width > 0 && !une.hidden)).toBe(true);
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('Escape');
	// Le choix reste d'une ouverture à l'autre.
	await auClavier(page, 'Exporter');
	await expect(sorte(page, 'Son M4A')).toBeChecked();
	await page.keyboard.press('Enter');
	await expect.poll(() => envois('exporter_montage')).toEqual([{ ...DEMANDE, format: 'm4a' }]);
});

test('un nom vide ne part pas ; un son déjà là ne se remplace pas, il prend un numéro', async ({ page }) => {
	const { envois } = await ouvrirAExporter(page, DE_BASE, { video: avecSon('Jardin-son.m4a') });
	await bouton(page).click();
	const [ici, champ] = [feuille(page), feuille(page).getByRole('textbox')];
	await sorte(page, 'Son M4A').click();
	await champ.fill(' ');
	await expect(ici).toContainText('Donne un nom au son.');
	await champ.press('Enter');
	expect(envois('exporter_montage')).toEqual([]);
	await champ.fill('jardin');
	await expect(ici).toContainText(/«\sjardin-son\.m4a\s» est déjà là\. Régie le garde et ajoute un numéro au nom du nouveau\./);
	await expect(ici).not.toContainText('remplace');
	await capture(page, 'editeur-exporter-son-pris');
	await sorte(page, 'Son WAV').click();
	await expect(ici).not.toContainText('est déjà là');
});

test('une piste coupée se dit, pas le fond noir ; une image perdue ne retient que la vidéo', async ({ page }) => {
	await ouvrirAExporter(page, quiPrevient(montagePlein({ perdu: 'recolte' })));
	await bouton(page).click();
	const ici = feuille(page);
	await expect(ici.getByRole('alert')).toContainText('Il manque');
	await expect(ici.locator('.avertit')).toHaveCount(2);
	await sorte(page, 'Son M4A').click();
	await expect(ici.getByRole('alert')).toHaveCount(0);
	await expect(ici.locator('.avertit')).toHaveText([/^Son coupé, absent du fichier\s: .+\.$/]);
	await expect(exporter(page)).not.toHaveAttribute('aria-disabled');
});

test('rien à entendre : le son ne part pas, la feuille dit pourquoi, et la vidéo s’exporte encore', async ({ page }) => {
	const plein = montagePlein();
	await ouvrirAExporter(page, montagePlein({ plans: plein.montage.plans.filter(({ media }) => media === 'recolte'), pistes: [] }));
	await bouton(page).click();
	await expect(exporter(page)).not.toHaveAttribute('aria-disabled');
	await sorte(page, 'Son WAV').click();
	await expect(feuille(page).getByRole('alert')).toHaveText("Il n'y a aucun son à exporter dans ce montage. Ajoute une voix, une musique ou un bruitage, ou exporte la vidéo.");
	await expect(exporter(page)).toHaveAttribute('aria-disabled', 'true');
	await capture(page, 'editeur-exporter-son-vide');
});

test('la fin nomme le son, le montre dans son dossier et ouvre sa vidéo ; perdu entre-temps, elle le dit prêt sans le nommer', async ({ page }) => {
	const montres: Cible[] = [];
	const { dire } = await ouvrirAExporter(page, DE_BASE, { video: avecSon('jardin-son-2.m4a', 'm/son') });
	await page.route('**/geste', (route) => { montres.push(route.request().postDataJSON().cible); return route.fulfill({ json: null }); });
	await dire(enCours(0.5));
	await page.goto('/#/videos');
	await dire(travailExport({ type: 'fini', adresse: 'm/son' }));
	await expect(avis(page)).toContainText('jardin-son-2.m4a est prêt');
	await capture(page, `editeur-exporter-son-avis-${THEME}`);
	await avis(page).getByRole('button', { name: /^Montrer dans / }).click();
	await expect.poll(() => montres).toEqual([{ type: 'video', video: 'v1', chemin: 'film/jardin-son-2.m4a' }]);
	await dire(travailExport({ type: 'fini', adresse: 'm/ailleurs' }, 'x2'));
	await expect(avis(page)).toContainText('Ton son est prêt.');
	await avis(page).getByRole('button', { name: 'Voir la vidéo' }).click();
	await expect(page).toHaveURL(/#\/video\/v1$/);
});
