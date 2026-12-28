// La page « Automations » : la liste et sa fiche, les deux façons de la remplir, et ce qui arrive quand Fewchat refuse.
import { expect, test, type Page } from './page.ts';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { AutomationVue } from '../ecrans/plateforme/contrat/AutomationVue.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { banc, CONNECTE, IL_Y_A, LUES, NOTEE } from './automationsDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

test.use({ timezoneId: 'Europe/Paris' });

const lignes = (page: Page) => page.getByRole('listbox', { name: 'Automations', exact: true }).getByRole('option');
const fiche = (page: Page) => page.getByRole('complementary', { name: "Fiche de l'automation" });
const bouton = (page: Page, nom: string) => page.getByRole('button', { name: nom, exact: true });
const saisie = (page: Page, nom: string) => page.getByRole('dialog').getByLabel(nom);
const combien = (demandes: Action[], type: Action['type']) => demandes.filter((une) => une.type === type).length;
const REFUS = { code: 'demande_invalide' as const, message: 'Fewchat a refusé ce mot de passe. Vérifie-le, puis recommence.', reessayable: false };

test('la liste dit le mot et l’état, la fiche dit ce qui part et mène à la publication', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await expect(lignes(page)).toHaveCount(3);
	await expect(lignes(page).first()).toContainText('« pain », « recette »');
	await expect(lignes(page).nth(2)).toContainText('Coupée');
	await expect(lignes(page).nth(2)).toContainText('Un premier contact');
	await expect(page.getByText(/^2 en service, Fewchat lu/)).toBeVisible();
	for (const mots of ['la.cuisine.simple', '1 284', 'Tu veux la recette du pain sans pétrir ?', 'Bouton : « Oui, envoie »', 'Message avec le lien', 'https://exemple.test/recettes/pain-sans-petrir']) await expect(fiche(page)).toContainText(new RegExp(mots.replace(/[.?/]/g, '\\$&').replace(/ /g, '\\s')));
	await expect(bouton(page, 'Ouvrir la publication')).toBeVisible();
	await expect(bouton(page, 'Retirer de la liste')).toHaveCount(0);
	await capture(page, 'automations');
	await sansFauteGrave(page);
	// Lue il y a vingt minutes : pas besoin de la relire.
	expect(combien(demandes, 'lire_fewchat')).toBe(0);
	expect(erreurs).toEqual([]);
});

test('ce qui n’est pas noté se dit, et une automation notée se retire avec une annulation', async ({ page }) => {
	await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await lignes(page).nth(1).click();
	await expect(fiche(page).locator('dt', { hasText: 'Envoyée' }).locator('+ dd')).toHaveText('0 fois');
	await lignes(page).nth(2).click();
	await expect(fiche(page).locator('dt', { hasText: 'Envoyée' }).locator('+ dd')).toHaveText('pas noté');
	await bouton(page, 'Retirer de la liste').click();
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.locator('.avis')).toContainText('Automation retirée de la liste');
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
});

test('vide, la page propose les deux façons ; connecter Fewchat remplit la liste', async ({ page }) => {
	const { demandes } = await banc(page);
	await expect(page.getByRole('heading', { name: 'Demander à ton IA' })).toBeVisible();
	await expect(bouton(page, 'Copier la demande')).toBeVisible();
	await capture(page, 'automations-vide');
	await sansFauteGrave(page);
	await bouton(page, 'Connecter').click();
	const connecter = page.getByRole('dialog').getByRole('button', { name: 'Connecter' });
	await connecter.click();
	await expect(page.getByRole('alert')).toHaveText("Écris d'abord l'adresse de ton Fewchat.");
	await saisie(page, 'Adresse de ton Fewchat').fill(' fewchat.exemple.test ');
	await connecter.click();
	await expect(page.getByRole('alert')).toHaveText('Écris le mot de passe, ou continue avec Instagram.');
	expect(combien(demandes, 'connecter_fewchat')).toBe(0);
	await saisie(page, 'Mot de passe').fill('un mot de passe');
	await expect(saisie(page, 'Mot de passe')).toHaveAttribute('type', 'password');
	await capture(page, 'automations-connecter');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.locator('.avis')).toContainText('Fewchat connecté : 2 automations lues');
	expect(demandes.filter(({ type }) => type === 'connecter_fewchat')).toEqual([{ type: 'connecter_fewchat', adresse: 'fewchat.exemple.test', cle: { type: 'mot_de_passe', secret: 'un mot de passe' } }]);
});

test('par Instagram, une fenêtre suffit ; la page dit jusqu’à quand la connexion vaut', async ({ page }) => {
	const { demandes } = await banc(page, { instagram: '2099-03-26T10:00:00Z' });
	const ouvertes: unknown[] = [];
	page.on('request', (demande) => { if (demande.url().endsWith('/instagram')) ouvertes.push(demande.postDataJSON()); });
	await bouton(page, 'Connecter').click();
	await bouton(page, 'Continuer avec Instagram').click();
	await expect(page.getByRole('alert')).toHaveText("Écris d'abord l'adresse de ton Fewchat.");
	await saisie(page, 'Adresse de ton Fewchat').fill('fewchat.exemple.test');
	await bouton(page, 'Continuer avec Instagram').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.locator('.avis')).toContainText('Fewchat connecté : 2 automations lues');
	expect(ouvertes).toEqual([{ adresse: 'fewchat.exemple.test' }]);
	expect(combien(demandes, 'connecter_fewchat')).toBe(0);
	await bouton(page, 'Remplir la liste').click();
	await expect(page.getByRole('dialog')).toContainText("Connecté jusqu'au 26 mars 2099");
	await capture(page, 'automations-par-instagram');
});

test('la fenêtre d’Instagram ouverte, renoncer la ferme ; fermée à la main, rien n’est dit', async ({ page }) => {
	await banc(page);
	const gestes: unknown[] = [];
	await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
	let laFermer = () => {};
	await page.route('**/instagram', async (route) => { await new Promise<void>((suite) => { laFermer = suite; }); await route.fulfill({ json: null }); });
	await bouton(page, 'Connecter').click();
	await saisie(page, 'Adresse de ton Fewchat').fill('fewchat.exemple.test');
	await bouton(page, 'Continuer avec Instagram').click();
	await expect(page.getByRole('dialog')).toContainText("Connecte-toi dans la fenêtre qui s'ouvre.");
	await capture(page, 'automations-fenetre-ouverte');
	// Un clic à côté de la feuille, ou Entrée dans le mot de passe, ne touche pas à la connexion en cours.
	await page.mouse.click(5, 400);
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(page.getByRole('dialog')).toContainText("Connecte-toi dans la fenêtre qui s'ouvre.");
	await expect(page.getByRole('alert')).toHaveCount(0);
	expect(gestes).toEqual([]);
	laFermer();
	await expect(page.getByRole('dialog')).toContainText('trousseau');
	await expect(page.getByRole('alert')).toHaveCount(0);
	await expect(saisie(page, 'Adresse de ton Fewchat')).toHaveValue('fewchat.exemple.test');
	await bouton(page, 'Continuer avec Instagram').click();
	await bouton(page, 'Renoncer').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect.poll(() => gestes).toEqual([{ geste: 'fermer_connexion' }]);
	laFermer();
});

/** La connexion faite, Régie lit : la réponse n'arrive qu'à l'appel de la fonction rendue. */
async function lectureEnRoute(page: Page, { liste = [], refus }: { liste?: AutomationVue[]; refus?: Erreur } = {}) {
	const { annoncer, demandes } = await banc(page, { instagram: '2099-03-26T10:00:00Z', liste });
	let finir = () => {};
	const attendue = new Promise<void>((suite) => { finir = suite; });
	await page.route('**/instagram', async (route) => { await attendue; await (refus ? route.fulfill({ status: 400, json: refus }) : route.fallback()); });
	if (liste.length > 0) await bouton(page, 'Remplir la liste').click();
	await bouton(page, 'Connecter').click();
	await saisie(page, 'Adresse de ton Fewchat').fill('fewchat.exemple.test');
	await bouton(page, 'Continuer avec Instagram').click();
	const travail: Travail = { id: 't1', genre: 'automations', video: null, etat: { type: 'en_cours', part: 0.2 } };
	await annoncer({ type: 'travail', travail });
	await expect(page.getByRole('dialog')).toContainText('Tu peux fermer cette fenêtre, la connexion continue.');
	return { demandes, finir: async () => { await annoncer({ type: 'travail', travail: { ...travail, etat: { type: 'fini', adresse: null } } }); finir(); } };
}

for (const [geste, fermer] of [
	['un clic à côté', (page: Page) => page.mouse.click(5, 400)],
	['Échap', (page: Page) => page.keyboard.press('Escape')],
	['la croix', (page: Page) => bouton(page, 'Fermer').click()],
] as const) {
	test(`pendant la lecture, ${geste} ferme la feuille sans couper la connexion`, async ({ page }) => {
		const gestes: unknown[] = [];
		await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
		const { demandes, finir } = await lectureEnRoute(page);
		if (geste === 'Échap') await capture(page, 'automations-lecture');
		await fermer(page);
		await expect(page.getByRole('dialog')).toHaveCount(0);
		await expect(page.getByRole('main')).toContainText('Régie lit tes automations une par une');
		if (geste === 'Échap') await capture(page, 'automations-lecture-fermee');
		await finir();
		await expect(lignes(page)).toHaveCount(2);
		await expect(page.locator('.avis')).toContainText('Fewchat connecté : 2 automations lues');
		expect(combien(demandes, 'arreter_travail')).toBe(0);
		expect(gestes).toEqual([]);
	});
}

test('pendant la lecture, Renoncer arrête bien la connexion', async ({ page }) => {
	await page.route('**/geste', (route) => route.fulfill({ json: null }));
	const { demandes } = await lectureEnRoute(page);
	await bouton(page, 'Renoncer').click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect.poll(() => combien(demandes, 'arreter_travail')).toBe(1);
});

test('la feuille fermée, la fin de la connexion ne ferme pas ce qui s’est ouvert depuis', async ({ page }) => {
	const { finir } = await lectureEnRoute(page, { liste: [NOTEE] });
	await page.keyboard.press('Escape');
	await bouton(page, 'Remplir la liste').click();
	await finir();
	await expect(page.locator('.avis')).toContainText('Fewchat connecté : 2 automations lues');
	await expect(page.getByRole('dialog')).toContainText('Fewchat est connecté');
});

test('la feuille fermée, un refus se dit quand même', async ({ page }) => {
	const { finir } = await lectureEnRoute(page, { refus: REFUS });
	await page.keyboard.press('Escape');
	await finir();
	await expect(page.locator('.avis')).toContainText(REFUS.message);
});

test('la lecture du jour en route ne se mêle pas de la connexion', async ({ page }) => {
	const lecture: Travail = { id: 't1', genre: 'automations', video: null, etat: { type: 'en_cours', part: 0.2 } };
	const { demandes } = await banc(page, { liste: LUES, fewchat: CONNECTE, travaux: [lecture] });
	const gestes: unknown[] = [];
	await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ json: null }); });
	await page.route('**/instagram', () => {});
	await bouton(page, 'Remplir la liste').click();
	await bouton(page, 'Changer la connexion').click();
	await bouton(page, 'Continuer avec Instagram').click();
	await expect(page.getByRole('dialog')).toContainText("Connecte-toi dans la fenêtre qui s'ouvre.");
	await bouton(page, 'Renoncer').click();
	await expect.poll(() => gestes).toEqual([{ geste: 'fermer_connexion' }]);
	expect(combien(demandes, 'arreter_travail')).toBe(0);
});

test('la connexion finie se dit, et le bandeau mène à la suivante', async ({ page }) => {
	await banc(page, { liste: LUES, fewchat: { ...CONNECTE, connexion: { type: 'instagram', jusqu_au: '2026-03-26T10:00:00Z' }, lu_le: IL_Y_A(60 * 30) },
		refus: { lire_fewchat: { code: 'demande_invalide', message: 'Ta connexion à Fewchat est terminée. Connecte Fewchat à nouveau.', reessayable: false } } });
	await expect(page.getByText('Ta connexion à Fewchat est terminée.')).toBeVisible();
	await expect(bouton(page, 'Réessayer')).toHaveCount(0);
	await bouton(page, 'Remplir la liste').click();
	await expect(page.getByRole('dialog')).toContainText("Fewchat n'est plus connecté");
	await expect(page.getByRole('dialog')).toContainText('Connexion terminée le 26 mars');
	await expect(bouton(page, 'Lire maintenant')).toHaveCount(0);
	await capture(page, 'automations-connexion-finie');
	await page.keyboard.press('Escape');
	await bouton(page, 'Connecter à nouveau').click();
	await expect(saisie(page, 'Adresse de ton Fewchat')).toHaveValue('https://fewchat.exemple.test');
});

test('un mot de passe refusé se dit dans la feuille, sans perdre l’adresse', async ({ page }) => {
	await banc(page, { refus: { connecter_fewchat: REFUS } });
	await bouton(page, 'Connecter').click();
	await saisie(page, 'Adresse de ton Fewchat').fill('fewchat.exemple.test');
	await saisie(page, 'Mot de passe').fill('faux');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(page.getByRole('alert')).toHaveText(REFUS.message);
	await expect(saisie(page, 'Adresse de ton Fewchat')).toHaveValue('fewchat.exemple.test');
});

test('une lecture ancienne se refait une seule fois ; en panne, la liste reste', async ({ page }) => {
	const { demandes } = await banc(page, { liste: LUES, fewchat: { ...CONNECTE, lu_le: IL_Y_A(60 * 30) }, refus: { lire_fewchat: { code: 'occupe', message: 'Fewchat ne répond pas. Réessaie dans quelques minutes.', reessayable: true } } });
	await expect(page.getByText('Fewchat ne répond pas.')).toBeVisible();
	await expect(lignes(page)).toHaveCount(2);
	await page.waitForTimeout(500);
	expect(combien(demandes, 'lire_fewchat')).toBe(1);
	await bouton(page, 'Réessayer').click();
	await expect.poll(() => combien(demandes, 'lire_fewchat')).toBe(2);
});

test('une nouvelle connexion efface le refus de l’ancienne', async ({ page }) => {
	await banc(page, { fewchat: { ...CONNECTE, lu_le: IL_Y_A(60 * 30) }, refus: { lire_fewchat: { code: 'demande_invalide', message: 'Fewchat refuse ce mot de passe.', reessayable: false } } });
	await expect(page.getByText('Fewchat refuse ce mot de passe.')).toBeVisible();
	await bouton(page, 'Changer la connexion').click();
	await saisie(page, 'Mot de passe').fill('le nouveau');
	await saisie(page, 'Mot de passe').press('Enter');
	await expect(lignes(page)).toHaveCount(2);
	await expect(page.getByText('Fewchat refuse ce mot de passe.')).toHaveCount(0);
});

test('notée puis disparue de Fewchat, elle le dit et ne compte plus en service', async ({ page }) => {
	const perdue = { ...NOTEE, origine: { ...NOTEE.origine, disparue: true }, contenu: { ...NOTEE.contenu, outil: 'Fewchat', etat: 'en_service' } } as typeof NOTEE;
	await banc(page, { liste: [perdue], fewchat: CONNECTE });
	await expect(lignes(page)).toContainText('Pas dans Fewchat');
	await expect(page.getByText('Aucune en service')).toBeVisible();
	await expect(bouton(page, 'Retirer de la liste')).toBeVisible();
	await capture(page, 'automations-disparue');
});

test('déconnecter Fewchat garde ce que l’IA a noté', async ({ page }) => {
	const { demandes } = await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await bouton(page, 'Remplir la liste').click();
	await expect(page.getByRole('dialog')).toContainText('Fewchat est connecté');
	await capture(page, 'automations-remplir');
	await bouton(page, 'Déconnecter').click();
	await expect(page.locator('.avis')).toContainText('Fewchat déconnecté');
	expect(combien(demandes, 'oublier_fewchat')).toBe(1);
	await expect(page.getByRole('dialog').getByRole('heading', { name: 'Connecter Fewchat' })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(lignes(page)).toHaveCount(1);
});

test('sans trousseau sur l’ordinateur, seule l’IA est proposée', async ({ page }) => {
	await banc(page, { fewchat: { possible: false, adresse: null, connexion: null, lu_le: null } });
	await expect(page.getByRole('heading', { name: 'Demander à ton IA' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Connecter Fewchat' })).toHaveCount(0);
});

test('en fenêtre étroite, la fiche s’ouvre dans une feuille', async ({ page }) => {
	await page.setViewportSize({ width: 700, height: 600 });
	await banc(page, { liste: [...LUES, NOTEE], fewchat: CONNECTE });
	await expect(fiche(page)).toHaveCount(0);
	await capture(page, 'automations-etroit');
	await lignes(page).first().click();
	await expect(page.getByRole('dialog', { name: 'Recette du pain' })).toContainText('la.cuisine.simple');
	await capture(page, 'automations-etroit-fiche');
	await sansFauteGrave(page);
});
