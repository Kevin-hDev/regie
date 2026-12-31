// Le ménage, au banc joué : rien de coché d'avance, ce qui est gardé n'a pas de case, deux clics pour les versions.
import { expect, test, type Page } from './page.ts';
import type { FichierTrouve } from '../ecrans/plateforme/contrat/FichierTrouve.ts';
import type { MenageVu } from '../ecrans/plateforme/contrat/MenageVu.ts';
import { REFUS } from './motsDuMoteur.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc, bouton } from './videoDonnees.ts';

const trouve = (nom: string, genre: FichierTrouve['genre'], suite: Partial<FichierTrouve> = {}): FichierTrouve =>
	({ fichier: { type: 'source', source: 's', chemin: `Décembre/${nom}` }, nom, place: 'Rushs / Décembre', genre, octets: 420_000_000, modifie_le: '2026-03-04T10:20:00Z', utilise_par: null, ...suite });
const BILAN: MenageVu['bilan'] = {
	fait_le: '2026-10-04T10:00:00Z',
	doublons: [
		{ octets: 420_000_000, exemplaires: [trouve('prise.mp4', 'video'), trouve('prise (1).mp4', 'video'), trouve('prise (2).mp4', 'video')] },
		{ octets: 3_000_000, exemplaires: [trouve('fond.jpg', 'image', { octets: 3_000_000, utilise_par: 'Les trois réglages' }), trouve('fond copie.jpg', 'image', { octets: 3_000_000 })] },
	],
	oublies: [trouve('entretien complet.mov', 'video', { octets: 1_600_000_000 })],
	incompletes: ['Rushs'], tronque: true,
};
const VU: MenageVu = { bilan: BILAN, restes: { cache: 1_200_000_000, copies: 3_200_000_000, versions: 80_000_000 } };
const caseDe = (page: Page, nom: string) => page.getByRole('checkbox', { name: `${nom}, Rushs / Décembre` });
const barre = (page: Page) => page.getByRole('toolbar', { name: 'Fichiers choisis' });
const PROJET = "Un projet de montage peut encore s'en servir";

async function ouvrir(page: Page, reponses: Parameters<typeof banc>[1] = {}, refus: Parameters<typeof banc>[2] = {}) {
	const joue = await banc(page, { menage: VU, jeter: { nombre: 1, octets: 420_000_000, refus: [] }, vider_reste: { retires: 1 }, chercher_menage: { id: 'm1', genre: 'menage', video: null, etat: { type: 'en_cours', part: 0.25 } }, arreter_travail: { action: 'a' }, ...reponses }, refus);
	await page.goto('/#/menage');
	return joue;
}

test('avant la première recherche, puis la recherche qui avance et s’arrête', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await ouvrir(page, { menage: { bilan: null, restes: { cache: 0, copies: 0, versions: 0 } } });
	await expect(page.getByText('Régie compare tes fichiers entre eux. Elle ne jette rien sans toi.')).toBeVisible();
	await capture(page, 'menage-avant');
	await sansFauteGrave(page);
	await page.getByRole('main').focus();
	await auClavier(page, 'Chercher les fichiers en trop');
	await expect(page.getByRole('main').getByText('Recherche de fichiers en trop : 25 %')).toBeVisible();
	await expect(bouton(page, 'Arrêter')).toBeFocused();
	await capture(page, 'menage-recherche');
	await page.goto('/#/erreurs');
	await page.goto('/#/menage');
	expect(joue.demandes.filter(({ type }) => type === 'arreter_travail')).toEqual([]);
	await bouton(page, 'Arrêter').click();
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'arreter_travail').length).toBe(1);
	expect(erreurs).toEqual([]);
});

test('rien de coché, le dernier exemplaire impossible, le gardé sans case, la phrase sur CapCut', async ({ page }) => {
	const joue = await ouvrir(page);
	await expect(page.getByText("Pas tout vu dans « Rushs » : disque débranché, fichiers restés en ligne, dossier illisible ou trop de fichiers.")).toBeVisible();
	await expect(page.getByText('Il y en a trop pour tout montrer.')).toBeVisible();
	await expect(page.getByRole('checkbox')).toHaveCount(5);
	await expect(page.getByRole('checkbox', { checked: true })).toHaveCount(0);
	await expect(barre(page)).toHaveCount(0);
	await expect(page.getByText("Gardé : la vidéo « Les trois réglages » s'en sert")).toBeVisible();
	await expect(caseDe(page, 'fond.jpg')).toHaveCount(0);
	await capture(page, 'menage-trouves');
	await sansFauteGrave(page);
	await caseDe(page, 'fond copie.jpg').click();
	await expect(barre(page)).toContainText('1 fichier, 3 Mo');
	await expect(barre(page)).not.toContainText(PROJET);
	await caseDe(page, 'prise.mp4').click();
	await caseDe(page, 'prise (1).mp4').click();
	const dernier = caseDe(page, 'prise (2).mp4');
	await expect(dernier).toHaveAttribute('aria-disabled', 'true');
	await expect(page.getByText('Il en faut un.')).toBeVisible();
	await dernier.click({ force: true });
	await expect(dernier).toHaveAttribute('aria-checked', 'false');
	await expect(barre(page)).toContainText('3 fichiers, 843 Mo');
	await expect(barre(page)).toContainText(PROJET);
	await capture(page, 'menage-coches');
	await sansFauteGrave(page);
	expect(joue.demandes.filter(({ type }) => type === 'jeter')).toEqual([]);
});

test('au clavier : cocher et jeter ; les refus un par un', async ({ page }) => {
	const joue = await ouvrir(page, { jeter: { nombre: 1, octets: 420_000_000, refus: [{ nom: 'entretien complet.mov', message: REFUS.jeteChange.message }] } });
	await caseDe(page, 'prise.mp4').focus();
	await page.keyboard.press('Space');
	await caseDe(page, 'entretien complet.mov').focus();
	await page.keyboard.press('Space');
	await barre(page).getByRole('button', { name: 'Mettre à la corbeille' }).focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => joue.demandes.find(({ type }) => type === 'jeter')).toEqual({ type: 'jeter', fichiers: [BILAN!.doublons[0].exemplaires[0].fichier, BILAN!.oublies[0].fichier] });
	await expect(page.getByText("1 fichier dans la corbeille, 420 Mo. Tu peux l'y reprendre.")).toBeVisible();
	await expect(page.getByText(`entretien complet.mov : ${REFUS.jeteChange.message}`)).toBeVisible();
	await expect(barre(page)).toHaveCount(0);
	await capture(page, 'menage-jetes');
	await sansFauteGrave(page);
});

test('un refus entier : la phrase dans la barre, les cases restent, rien n’est annoncé', async ({ page }) => {
	const phrase = REFUS.sansCorbeille.message;
	// Le moteur garde aussi le travail raté : il ne doit pas répéter la phrase sous la recherche.
	await ouvrir(page, { travaux: [{ id: 'j1', genre: 'jeter', video: null, etat: { type: 'echec', message: phrase } }] }, { jeter: REFUS.sansCorbeille });
	await caseDe(page, 'prise.mp4').click();
	await bouton(page, 'Mettre à la corbeille').click();
	await expect(barre(page).getByRole('alert')).toHaveText(phrase);
	await expect(page.getByText(phrase)).toHaveCount(1);
	await expect(caseDe(page, 'prise.mp4')).toHaveAttribute('aria-checked', 'true');
	await expect(page.getByText('dans la corbeille')).toHaveCount(0);
	await capture(page, 'menage-refus');
});

test('vider les versions demande deux clics, et le premier s’oublie si on part ; vider le cache dit ce qui reste', async ({ page }) => {
	const joue = await ouvrir(page);
	const vides = () => joue.demandes.filter(({ type }) => type === 'vider_reste');
	const versions = bouton(page, 'Vider les anciennes versions');
	const sur = bouton(page, 'Vider : plus rien ne sera annulable');
	await versions.click();
	await expect(sur).toBeFocused();
	await capture(page, 'menage-vider');
	await page.goto('/#/erreurs');
	await page.goto('/#/menage');
	await expect(sur).toHaveCount(0);
	await versions.click();
	await page.keyboard.press('Shift+Tab');
	await expect(sur).toHaveCount(0);
	// Le second appui d'un double-clic passe à travers : rien ne se vide.
	await versions.dblclick();
	await page.waitForTimeout(800);
	expect(vides()).toEqual([]);
	if (await sur.count() === 0) await versions.click();
	await page.waitForTimeout(800);
	await sur.click();
	await expect.poll(vides).toEqual([{ type: 'vider_reste', reste: 'versions' }]);
	await bouton(page, 'Vider les images et les mesures').click();
	await expect(page.getByText('Le reste sert en ce moment.')).toBeVisible();
	await expect.poll(() => vides().at(-1)).toEqual({ type: 'vider_reste', reste: 'cache' });
	await expect(page.getByText('Copies des vidéos montées : 3,2 Go. Elles se refont quand tu ouvres le montage.')).toBeVisible();
	await bouton(page, 'Vider les copies des vidéos montées').click();
	await expect.poll(() => vides().at(-1)).toEqual({ type: 'vider_reste', reste: 'copies' });
});

test('les états : en attente, en panne, rien trouvé ; la largeur étroite', async ({ page }) => {
	let lacher = () => {};
	const attente = new Promise<void>((suite) => { lacher = suite; });
	await ouvrir(page, { menage: { bilan: { ...BILAN, doublons: [], oublies: [], incompletes: [], tronque: false }, restes: VU.restes } });
	await expect(page.getByText('Aucun doublon.')).toBeVisible();
	await expect(page.getByText('Aucun gros fichier oublié.')).toBeVisible();
	await page.route('**/agir', async (route) => {
		if (route.request().postDataJSON().type !== 'menage') return route.fallback();
		await attente;
		return route.fulfill({ status: 400, json: REFUS.disqueMuet });
	});
	await page.reload();
	await expect(page.getByRole('status').first()).toBeVisible();
	await capture(page, 'menage-attente');
	lacher();
	await expect(page.getByText(REFUS.disqueMuet.message)).toBeVisible();
	await capture(page, 'menage-panne');
	await page.unroute('**/agir');
	await ouvrir(page);
	await page.reload();
	await page.setViewportSize({ width: 390, height: 800 });
	await caseDe(page, 'prise.mp4').click();
	await capture(page, 'menage-etroit');
	await sansFauteGrave(page);
	expect(await page.evaluate(() => document.querySelector('main')!.scrollWidth <= document.querySelector('main')!.clientWidth)).toBe(true);
});
