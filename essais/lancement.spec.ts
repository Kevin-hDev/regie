// Le premier lancement, avec un banc joué.
import { expect, test, type Page } from './page.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { annonces, atelier, lot, proposition } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import type { Proposition } from '../ecrans/plateforme/contrat/Proposition.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const BILAN = { ajoutees: 12, retrouvees: 0, introuvables: 0, sources_absentes: 0 };
const titre = (page: Page) => page.getByRole('heading', { level: 1 });

async function banc(page: Page, { proposee = proposition(12) as unknown, refus = {}, videos = lot(12, { etape: { type: 'a_trier' } }) } = {}) {
	let cree = false;
	const demandes = await bancJoue(page, {
		demarrage: () => ({ ...demarrage(cree ? atelier() : null), propose: '/Documents/Régie' }),
		examiner_source: (action: { decoupe: string | null }) => (action.decoupe === 'fichier'
			// Le moteur donne alors le chemin entier du fichier.
			? { ...(proposee as Proposition), decoupe: 'fichier', videos: (proposee as Proposition).videos.map((v) => ({ ...v, pieces: { regarder: `${v.dossier}/montage.mp4` } })) }
			: proposee),
		choisir_atelier: () => { cree = true; return atelier(); },
		ajouter_source: BILAN, videos, travaux: [],
	}, refus);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Films/Mes vidéos' }));
	await annonces(page, () => (cree ? [{ nom: 'message', donnees: { type: 'atelier' } }] : []));
	return demandes;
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
	await expect(page.getByRole('radio', { name: 'Un fichier par vidéo' })).toHaveAttribute('aria-checked', 'true');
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
		{ type: 'ajouter_source', lieu: '/Films/Mes vidéos', nom: 'Mes vidéos', decoupe: 'fichier', ignores: [], usage: 'videos' },
	]);
	expect(erreurs).toEqual([]);
});

test('partir de zéro, au clavier : ni dossier à choisir ni vidéo à trier', async ({ page }) => {
	const demandes = await banc(page, { videos: [] });
	await page.goto('/');
	await auClavier(page, 'Je pars de zéro');
	await expect(titre(page)).toHaveText('Choisis tes étapes');
	await expect(page.getByRole('main')).toContainText('avec un dossier par vidéo');
	await capture(page, 'lancement-zero');
	await sansFauteGrave(page);
	await auClavier(page, 'Retour');
	await expect(titre(page)).toHaveText('Bienvenue dans Régie');
	await auClavier(page, 'Je pars de zéro');
	await auClavier(page, 'Commencer');
	await expect(titre(page)).toHaveText('Accueil');
	await auClavier(page, 'Nouvelle vidéo');
	await expect(page.getByRole('dialog', { name: 'Nouvelle vidéo' }).getByRole('textbox', { name: 'Titre de la vidéo' })).toBeFocused();
	expect(demandes.filter(({ type }) => type === 'ajouter_source' || type === 'examiner_source')).toEqual([]);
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
	await banc(page, { refus: { examiner_source: REFUS.horsDAcces } });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await expect(page.getByText(REFUS.horsDAcces.message)).toBeVisible({ timeout: 15_000 });
	await capture(page, 'lancement-erreur');
	await sansFauteGrave(page);
});

test('on laisse dehors un dossier entier ou une seule vidéo, et ce choix tient jusqu’à l’ajout', async ({ page }) => {
	const dossiers = ['productions/cuisine/un', 'productions/cuisine/deux', 'productions/trois', 'brouillons/a', 'brouillons/b'];
	const demandes = await banc(page, { proposee: proposition(0, { videos: dossiers.map((dossier) => ({ titre: dossier.split('/').at(-1)!, dossier, fichiers: 2, pieces: { regarder: 'video.mp4' } })) }) });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	const toutes = page.getByRole('checkbox', { name: 'Toutes les vidéos trouvées' });
	await expect(toutes).toHaveAttribute('aria-checked', 'true');
	await toutes.click();
	await expect(page.getByRole('heading', { name: 'Aucune vidéo choisie sur 5' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'Continuer' })).toHaveCount(0);
	await toutes.click();
	await page.getByRole('checkbox', { name: 'Dossier brouillons' }).focus();
	await page.keyboard.press('Space');
	await page.getByRole('button', { name: /^productions/ }).focus();
	await page.keyboard.press('Enter');
	await page.getByRole('button', { name: /^cuisine/ }).click();
	await page.getByRole('checkbox', { name: 'deux', exact: true }).click();
	await expect(page.getByRole('checkbox', { name: 'Dossier productions' })).toHaveAttribute('aria-checked', 'mixed');
	const compte = page.getByRole('heading', { name: '2 vidéos à ajouter sur 5' });
	await expect(compte).toBeVisible();
	await capture(page, 'lancement-dossiers');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Continuer' }).click();
	await page.getByRole('button', { name: 'Retour' }).click();
	await expect(compte).toBeVisible();
	await page.getByRole('button', { name: 'Continuer' }).click();
	await page.getByRole('button', { name: 'Commencer' }).click();
	await expect.poll(() => demandes.find(({ type }) => type === 'ajouter_source')).toMatchObject({ ignores: ['brouillons', 'productions/cuisine/deux'] });
});

test('si l’ajout échoue après la création, on est dans l’appli, avec de quoi réessayer', async ({ page }) => {
	const demandes = await banc(page, { refus: { ajouter_source: REFUS.dossierParti } });
	await page.goto('/');
	await page.getByRole('button', { name: 'Choisir mon dossier de vidéos' }).click();
	await page.getByRole('button', { name: 'Continuer' }).click();
	await page.getByRole('button', { name: 'Commencer' }).click();
	const feuille = page.getByRole('dialog', { name: "Ton dossier de vidéos n'a pas pu être ajouté" });
	await expect(feuille).toContainText(REFUS.dossierParti.message);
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
