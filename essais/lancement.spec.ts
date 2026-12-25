// Le premier lancement, avec un banc joué.
import { expect, test, type Page } from '@playwright/test';
import { bancJoue, demarrage } from './bancJoue.ts';
import { annonces, atelier, lot, proposition } from './donneesEcrans.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const BILAN = { ajoutees: 12, retrouvees: 0, introuvables: 0, sources_absentes: 0 };
const titre = (page: Page) => page.getByRole('heading', { level: 1 });

async function banc(page: Page, { proposee = proposition(12) as unknown, refus = {} } = {}) {
	let cree = false;
	const demandes = await bancJoue(page, {
		demarrage: () => ({ ...demarrage(cree ? atelier() : null), propose: '/Documents/Régie' }),
		examiner_source: (action: { decoupe: string | null }) => ({ ...(proposee as object), decoupe: action.decoupe ?? 'dossier' }),
		choisir_atelier: () => { cree = true; return atelier(); },
		ajouter_source: BILAN, videos: lot(12, { etape: { type: 'a_trier' } }), travaux: [],
	}, refus);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Films/Mes vidéos' }));
	await annonces(page, () => (cree ? [{ nom: 'message', donnees: { type: 'atelier' } }] : []));
	return demandes;
}

/** Tabulation jusqu'au bouton, puis Entrée. */
async function auClavier(page: Page, nom: string) {
	const voulu = page.getByRole('button', { name: nom, exact: true });
	await expect(voulu).toBeVisible();
	for (let essai = 0; essai < 20 && !(await voulu.evaluate((element) => element === document.activeElement)); essai += 1) await page.keyboard.press('Tab');
	await expect(voulu).toBeFocused();
	await page.keyboard.press('Enter');
}

test('les quatre pas au clavier seul, avec retour à chaque pas', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await banc(page);
	await page.goto('/');
	await expect(titre(page)).toHaveText('Bienvenue dans Régie');
	await capture(page, 'lancement-1');
	await sansFauteGrave(page);
	await auClavier(page, 'Choisir mon dossier de vidéos');
	await expect(titre(page)).toBeFocused();
	await expect(page.getByRole('heading', { name: '12 vidéos trouvées' })).toBeVisible();
	await expect(page.getByRole('main')).toContainText('Vidéo à regarder : montage.mp4');
	await capture(page, 'lancement-2');
	await sansFauteGrave(page);
	await auClavier(page, 'Retour');
	await expect(titre(page)).toHaveText('Bienvenue dans Régie');
	await auClavier(page, 'Choisir mon dossier de vidéos');
	await page.getByRole('radio', { name: 'Un dossier par vidéo' }).focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => demandes.filter((demande) => demande.type === 'examiner_source').at(-1)).toMatchObject({ decoupe: 'fichier' });
	await auClavier(page, 'Continuer');
	await expect(titre(page)).toHaveText('Choisis tes étapes');
	await auClavier(page, 'Retour');
	await auClavier(page, 'Continuer');
	await page.getByRole('radio', { name: /Vidéo courte/ }).focus();
	await page.keyboard.press('ArrowRight');
	await expect(page.getByRole('radio', { name: /Vidéo longue/ })).toHaveAttribute('aria-checked', 'true');
	await expect(page.getByText('/Documents/Régie')).toBeVisible();
	await capture(page, 'lancement-3');
	await sansFauteGrave(page);
	await auClavier(page, 'Commencer');
	await expect(page.getByRole('heading', { name: 'À trier' })).toBeVisible();
	const faites = demandes.filter(({ type }) => type === 'choisir_atelier' || type === 'ajouter_source');
	expect(faites).toEqual([
		{ type: 'choisir_atelier', lieu: '/Documents/Régie', modele: 'video_longue' },
		{ type: 'ajouter_source', lieu: '/Films/Mes vidéos', nom: 'Mes vidéos', decoupe: 'dossier' },
	]);
	expect(erreurs).toEqual([]);
});

test('à 640 de large, les pas tiennent et passent le contrôle', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 700 });
	await banc(page);
	await page.goto('/');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await expect(page.getByRole('heading', { name: '12 vidéos trouvées' })).toBeVisible();
	await capture(page, 'lancement-2-640');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Continuer' }).click();
	await capture(page, 'lancement-3-640');
	await sansFauteGrave(page);
});

test('un dossier vide : le dire, et rien pour continuer', async ({ page }) => {
	await banc(page, { proposee: proposition(0, { laisses: 3 }) });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await expect(page.getByText('Aucune vidéo dans ce dossier.')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Continuer' })).toHaveCount(0);
	await capture(page, 'lancement-vide');
	await sansFauteGrave(page);
});

test('un examen refusé se dit et se réessaie', async ({ page }) => {
	await banc(page, { refus: { examiner_source: { code: 'refuse', message: 'Régie ne peut pas ouvrir ce dossier. Choisis-en un autre.', reessayable: false } } });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await expect(page.getByText('Régie ne peut pas ouvrir ce dossier.')).toBeVisible({ timeout: 15_000 });
	await capture(page, 'lancement-erreur');
	await sansFauteGrave(page);
});

test('si l’ajout échoue après la création, on est dans l’appli, avec de quoi réessayer', async ({ page }) => {
	const demandes = await banc(page, { refus: { ajouter_source: { code: 'refuse', message: 'Le dossier a disparu. Branche le disque puis réessaie.', reessayable: true } } });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await page.getByRole('button', { name: 'Continuer' }).click();
	await page.getByRole('button', { name: 'Commencer' }).click();
	const feuille = page.getByRole('dialog', { name: "Ton dossier de vidéos n'a pas pu être ajouté" });
	await expect(feuille).toContainText('Le dossier a disparu.');
	await expect(page.getByRole('navigation', { name: 'Rubriques' })).toBeAttached();
	await capture(page, 'lancement-ajout-rate');
	await sansFauteGrave(page);
	await feuille.getByRole('button', { name: 'Réessayer' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'ajouter_source').length).toBe(2);
});

test('dossier de Régie perdu : on le montre, et aucun premier lancement', async ({ page }) => {
	const demandes = await bancJoue(page, { demarrage: { ...demarrage(null), atelier_perdu: '/Disque/Régie' }, retrouver_atelier: atelier() });
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Autre/Régie' }));
	await page.goto('/');
	await expect(titre(page)).toHaveText("Le dossier de Régie n'est plus à sa place");
	await expect(page.getByText('/Disque/Régie')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Choisir mon dossier de vidéos' })).toHaveCount(0);
	await capture(page, 'lancement-perdu');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Le désigner' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'retrouver_atelier', lieu: '/Autre/Régie' });
	await page.getByRole('button', { name: 'Réessayer' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'demarrage').length).toBeGreaterThan(1);
});

test('l’exemple se lance d’un bouton', async ({ page }) => {
	const demandes = await bancJoue(page, { demarrage: demarrage(null), essayer_exemple: atelier({ exemple: true }) });
	await page.goto('/');
	await page.getByRole('button', { name: 'Essayer avec un exemple' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'essayer_exemple' });
});
