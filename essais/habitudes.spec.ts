// Les habitudes, dans les Réglages : démarrage, notifications, semaine et heure, sauvegardes, place, paroles, Metricool et Fewchat.
import { expect, test, type Locator, type Page } from './page.ts';
import type { PreferencesVues } from '../ecrans/plateforme/contrat/PreferencesVues.ts';
import type { Preference } from '../ecrans/plateforme/contrat/Preference.ts';
import { PREFERENCES, VUES, bancJoue, demarrage, retenir } from './bancJoue.ts';
import { atelier } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

type Jeu = { vues?: PreferencesVues; exemple?: boolean; reponses?: Parameters<typeof bancJoue>[1]; refus?: Parameters<typeof bancJoue>[2] };

/** Un moteur qui garde les habitudes qu'on lui change. */
async function ouvrir(page: Page, categorie: string, { vues = VUES, exemple = false, reponses = {}, refus = {} }: Jeu = {}) {
	const garde = structuredClone(vues);
	const demandes = await bancJoue(page, {
		demarrage: demarrage(atelier({ exemple })), videos: [], historique: [], travaux: [],
		preferences: () => garde,
		changer_preference: ({ preference: { nom, valeur } }: { preference: Preference }) => { Object.assign(garde.preferences, { [nom]: valeur }); return garde; },
		ouvrir_au_demarrage: ({ oui }: { oui: boolean }) => { garde.ordinateur!.au_demarrage = oui; return garde; },
		demander_notifications: () => { garde.ordinateur!.notifications = 'permises'; return garde; },
		...reponses,
	}, refus);
	await page.goto(`/#/reglages/${categorie}`);
	return demandes;
}
const region = (page: Page, name: string) => page.getByRole('region', { name, exact: true });
const choisir = async (page: Page, zone: Locator, nom: string, valeur: string) => {
	await zone.getByRole('button', { name: new RegExp(`^${nom}`) }).click();
	await page.getByRole('menuitemradio', { name: valeur, exact: true }).click();
};
/** À 1280, 900 et 640 de large : rien ne dépasse, et la capture se regarde. */
async function largeurs(page: Page, nom: string) {
	for (const width of [1280, 900, 640]) {
		await page.setViewportSize({ width, height: 800 });
		const depasse = await page.locator('main').evaluate((main) => [main, ...main.querySelectorAll('.reglages')].filter((un) => un.scrollWidth > un.clientWidth + 1).length);
		expect(depasse, `${nom} à ${width}`).toBe(0);
		const haut = await page.locator('main').evaluate((main) => main.scrollHeight);
		await page.setViewportSize({ width, height: Math.min(haut + 80, 3000) });
		await capture(page, `habitudes-${nom}-${width}`);
	}
	await page.setViewportSize({ width: 1280, height: 800 });
}

test('général : démarrage, notifications, semaine et heure s’envoient un par un', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await ouvrir(page, 'general');
	const demarrer = region(page, 'Démarrage et fermeture');
	await expect(demarrer).toContainText('Pour la quitter vraiment : Cmd+Q sur Mac');
	await demarrer.getByRole('switch', { name: 'Ouvrir Régie avec l\'ordinateur' }).click();
	await expect(demarrer.getByRole('switch', { name: 'Ouvrir Régie avec l\'ordinateur' })).toBeChecked();
	await demarrer.getByRole('switch', { name: 'Laisser Régie tourner, fenêtre fermée' }).click();
	const notes = region(page, 'Notifications');
	await expect(notes).toContainText('Régie te prévient seulement quand sa fenêtre');
	for (const nom of ['Une IA te pose une question', 'Un travail long se termine', "L'heure de sortie d'une vidéo arrive", 'Une nouvelle version de Régie existe']) await notes.getByRole('switch', { name: nom }).click();
	const semaine = region(page, 'Semaine et heure');
	await choisir(page, semaine, 'Premier jour de la semaine', 'Samedi');
	await choisir(page, semaine, "Format de l'heure", '12 heures (6:30 PM)');
	await expect(semaine.getByRole('button', { name: /^Format de l'heure/ })).toContainText('12 heures');
	await expect.poll(() => demandes.filter(({ type }) => type === 'changer_preference').map((une) => (une as unknown as { preference: unknown }).preference)).toEqual([
		{ nom: 'rester_ouverte', valeur: true }, { nom: 'notifier_questions', valeur: false }, { nom: 'notifier_travaux', valeur: false }, { nom: 'notifier_sorties', valeur: false }, { nom: 'notifier_version', valeur: false },
		{ nom: 'premier_jour', valeur: 'samedi' }, { nom: 'format_heure', valeur: 'h12' },
	]);
	expect(demandes.filter(({ type }) => type === 'ouvrir_au_demarrage')).toEqual([{ type: 'ouvrir_au_demarrage', oui: true }]);
	await sansFauteGrave(page);
	await largeurs(page, 'general');
	expect(erreurs).toEqual([]);
});

test('apparence : le thème part au moteur, et se relit dans son bouton', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await ouvrir(page, 'apparence');
	const theme = region(page, 'Thème');
	await expect(theme.getByRole('button')).toHaveText('Sombre');
	await choisir(page, theme, 'Thème', 'Sombre');
	await choisir(page, theme, 'Thème', 'Clair');
	await expect(theme.getByRole('button')).toHaveText('Clair');
	await choisir(page, theme, 'Thème', "Comme l'ordinateur");
	await expect(theme.getByRole('button')).toHaveText("Comme l'ordinateur");
	expect(demandes.filter(({ type }) => type === 'changer_preference').map((une) => (une as unknown as { preference: unknown }).preference)).toEqual([{ nom: 'theme', valeur: 'clair' }, { nom: 'theme', valeur: 'comme_l_ordinateur' }]);
	await sansFauteGrave(page);
	await largeurs(page, 'apparence');
	expect(erreurs).toEqual([]);
});

test('notifications à demander, puis bloquées ; sans ordinateur, ni section ni ouverture', async ({ page }) => {
	const demandes = await ouvrir(page, 'general', { vues: { ...VUES, ordinateur: { au_demarrage: false, notifications: 'a_demander' } } });
	const notes = region(page, 'Notifications');
	await expect(notes).toContainText("Ton ordinateur ne t'a pas encore demandé");
	await capture(page, 'habitudes-a-demander');
	await notes.getByRole('button', { name: 'Autoriser les notifications' }).click();
	await expect(notes.locator('.bandeau')).toHaveCount(0);
	expect(demandes.filter(({ type }) => type === 'demander_notifications')).toHaveLength(1);
	await ouvrir(page, 'general', { vues: { ...VUES, ordinateur: { au_demarrage: false, notifications: 'refusees' } } });
	await page.reload();
	await expect(notes).toContainText('Ton ordinateur bloque les notifications de Régie.');
	await expect(notes.getByRole('switch')).toHaveCount(4);
	await capture(page, 'habitudes-refusees');
	await ouvrir(page, 'general', { vues: { ...VUES, ordinateur: null } });
	await page.reload();
	await expect(region(page, 'Démarrage et fermeture').getByRole('switch')).toHaveCount(1);
	await expect(notes).toHaveCount(0);
});

test('une lecture qui tarde ou rate le dit ; un refus garde la vraie valeur ; deux clics n’envoient qu’une fois', async ({ page }) => {
	await ouvrir(page, 'general', { refus: { preferences: REFUS.rate } });
	const demarrer = region(page, 'Démarrage et fermeture');
	await expect(demarrer.getByRole('button', { name: 'Réessayer' })).toBeVisible();
	await page.unrouteAll();
	const demandes = await ouvrir(page, 'general', { refus: { changer_preference: REFUS.rate } });
	await page.reload();
	const lacher = await retenir(page, 'changer_preference');
	const rester = demarrer.getByRole('switch', { name: 'Laisser Régie tourner, fenêtre fermée' });
	await rester.dblclick();
	lacher();
	await expect(page.locator('.avis')).toContainText(REFUS.rate.message);
	await expect(rester).not.toBeChecked();
	expect(demandes.filter(({ type }) => type === 'changer_preference')).toHaveLength(1);
});

test('au clavier, du haut en bas de Général', async ({ page }) => {
	const demandes = await ouvrir(page, 'general');
	const noms = ['Ouvrir Régie avec l\'ordinateur', 'Laisser Régie tourner, fenêtre fermée', 'Une IA te pose une question', 'Une nouvelle version de Régie existe'];
	for (const name of noms) {
		const cible = page.getByRole('switch', { name });
		for (let pas = 0; pas < 40 && !(await cible.evaluate((un) => un === document.activeElement)); pas += 1) await page.keyboard.press('Tab');
		await expect(cible).toBeFocused();
		await page.keyboard.press('Space');
	}
	const jour = page.getByRole('button', { name: /^Premier jour de la semaine/ });
	for (let pas = 0; pas < 10 && !(await jour.evaluate((un) => un === document.activeElement)); pas += 1) await page.keyboard.press('Tab');
	await page.keyboard.press('Enter');
	await expect(page.getByRole('menuitemradio', { name: 'Selon la langue' })).toBeFocused();
	await page.keyboard.press('ArrowDown');
	await page.keyboard.press('Enter');
	await expect(jour).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.getByRole('button', { name: /^Format de l'heure/ })).toBeFocused();
	await expect.poll(() => demandes.filter(({ type }) => type === 'changer_preference' || type === 'ouvrir_au_demarrage')).toHaveLength(5);
});

const COPIES = [
	{ nom: 'b', faite_le: '2026-03-05T17:30:00Z', motif: 'main', octets: 2_400_000 },
	{ nom: 'a', faite_le: '2026-03-04T08:00:00Z', motif: 'jour', octets: 1_200_000 },
	{ nom: 'c', faite_le: '2026-03-02T10:00:00Z', motif: 'retour_ia', octets: 1_100_000 },
];

test('sauvegardes et place : aucune, puis une de plus, la liste, les nombres, au clavier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	let copies = [] as typeof COPIES;
	const demandes = await ouvrir(page, 'dossiers', { vues: { ...VUES, preferences: { ...PREFERENCES, cache_go: 12 } }, reponses: {
		sauvegardes: () => ({ sauvegardes: copies, a_lieu: '/Documents/Sauvegardes' }),
		sauvegarder: () => ({ sauvegardes: (copies = COPIES), a_lieu: '/Documents/Sauvegardes' }),
	} });
	const zone = region(page, 'Sauvegardes');
	await expect(zone).toContainText('Tes vidéos et tes musiques ne sont pas copiées.');
	await expect(zone).toContainText("Aucune sauvegarde pour l'instant.");
	await expect(region(page, 'Place sur le disque').getByRole('button', { name: /^Place maximale/ })).toContainText('12 Go');
	await zone.getByRole('button', { name: 'Sauvegarder maintenant' }).press('Enter');
	await expect(page.locator('.avis')).toContainText('Sauvegarde faite.');
	await expect(zone).toContainText(/Dernière\s+sauvegarde\s*:\s*5\s+mars\s+à\s+\d+\sh\s30/);
	await expect(zone).toContainText('/Documents/Sauvegardes');
	await expect(zone).toContainText('Régie en garde autant de chaque sorte');
	await page.keyboard.press('Tab');
	await expect(zone.getByRole('button', { name: /^Sauvegardes gardées/ })).toBeFocused();
	await choisir(page, zone, 'Sauvegardes gardées', '14');
	await zone.getByRole('button', { name: /^Sauvegardes gardées/ }).focus();
	await page.keyboard.press('Tab');
	await expect(zone.getByRole('button', { name: 'Toutes les sauvegardes (3)' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(zone.getByRole('listitem')).toContainText(['À ta demande', 'Du jour', 'Avant un retour de ton IA']);
	await expect(zone.getByRole('listitem').first()).toContainText('2,4 Mo');
	await page.keyboard.press('Tab');
	await expect(zone.getByRole('button', { name: /^Revenir à celle-ci : 5 mars/ })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(zone.getByRole('button', { name: /^Revenir à celle-ci : 4 mars/ })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(zone.getByRole('button', { name: /^Revenir à celle-ci : 2 mars/ })).toBeFocused();
	await page.keyboard.press('Tab');
	const place = region(page, 'Place sur le disque').getByRole('button', { name: /^Place maximale/ });
	await expect(place).toBeFocused();
	await choisir(page, region(page, 'Place sur le disque'), 'Place maximale', '50 Go');
	await expect.poll(() => demandes.filter(({ type }) => type === 'changer_preference')).toEqual([
		{ type: 'changer_preference', preference: { nom: 'sauvegardes_gardees', valeur: 14 } }, { type: 'changer_preference', preference: { nom: 'cache_go', valeur: 50 } },
	]);
	await sansFauteGrave(page);
	await largeurs(page, 'dossiers');
	expect(erreurs).toEqual([]);
});

test('dans l’exemple, pas de sauvegarde ; une lecture ratée se relance', async ({ page }) => {
	const demandes = await ouvrir(page, 'dossiers', { exemple: true });
	const zone = region(page, 'Sauvegardes');
	await expect(zone).toContainText("Pas de sauvegarde dans l'exemple : il se refait tout seul.");
	await expect(zone.getByRole('button')).toHaveCount(0);
	expect(demandes.filter(({ type }) => type === 'sauvegardes')).toEqual([]);
	await page.unrouteAll();
	await ouvrir(page, 'dossiers', { refus: { sauvegardes: REFUS.rate } });
	await page.reload();
	await expect(zone.getByRole('button', { name: 'Réessayer' })).toBeVisible();
});

test('sauvegarde du jour ratée : la page dit pourquoi, et le bouton reste là', async ({ page }) => {
	const cause = 'Il ne reste plus assez de place sur le disque. Libère de la place, puis recommence.';
	await ouvrir(page, 'dossiers', { reponses: { demarrage: { ...demarrage(atelier()), sauvegarde_ratee: cause } } });
	const zone = region(page, 'Sauvegardes');
	await expect(zone.getByRole('alert')).toContainText("La sauvegarde du jour n'a pas pu se faire.");
	await expect(zone.getByRole('alert')).toContainText('Libère de la place, puis recommence.');
	await expect(zone.getByRole('button', { name: 'Sauvegarder maintenant' })).toBeVisible();
	await capture(page, 'sauvegarde-ratee');
	await sansFauteGrave(page);
});

test('vidéos : la langue parlée et la longueur des lignes', async ({ page }) => {
	const demandes = await ouvrir(page, 'videos');
	const zone = region(page, 'Paroles et sous-titres');
	await expect(zone).toContainText('Les fichiers de sous-titres déjà enregistrés ne changent pas.');
	await choisir(page, zone, 'Langue parlée le plus souvent', 'Italien');
	await choisir(page, zone, 'Longueur des lignes de sous-titres', '20 caractères (vidéo verticale)');
	await expect(zone.getByRole('button', { name: /^Longueur/ })).toContainText('20 caractères');
	await expect.poll(() => demandes.filter(({ type }) => type === 'changer_preference')).toEqual([
		{ type: 'changer_preference', preference: { nom: 'langue_parlee', valeur: 'it' } }, { type: 'changer_preference', preference: { nom: 'sous_titres_caracteres', valeur: 20 } },
	]);
	await sansFauteGrave(page);
	await largeurs(page, 'videos');
});

const METRICOOL = { possible: true, connecte: false, lu_le: null, a_relier: [], pas_parties: [], ecartees: 0 };
const FEWCHAT = { possible: true, adresse: null, connexion: null, lu_le: null };

test('connexions : rien de connecté, et les boutons des pages', async ({ page }) => {
	const demandes = await ouvrir(page, 'connexions', { reponses: { metricool: METRICOOL, automations: { liste: [], fewchat: FEWCHAT }, connecter_metricool: METRICOOL, lire_metricool: { videos: 0, action: null } } });
	const metricool = region(page, 'Metricool');
	await metricool.getByRole('button', { name: 'Connecter' }).click();
	await expect.poll(() => demandes.some(({ type }) => type === 'connecter_metricool')).toBe(true);
	const fewchat = region(page, 'Fewchat');
	await fewchat.getByRole('button', { name: 'Connecter' }).click();
	await expect(page.getByRole('dialog', { name: 'Connecter Fewchat' })).toBeVisible();
});

test('connexions : connectés, leur dernière lecture, relire et déconnecter', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const lu = new Date().toISOString();
	const demandes = await ouvrir(page, 'connexions', { reponses: {
		metricool: { ...METRICOOL, connecte: true, lu_le: lu }, lire_metricool: { videos: 0, action: null }, oublier_metricool: { action: null },
		automations: { liste: [], fewchat: { ...FEWCHAT, adresse: 'https://fewchat.exemple.test', lu_le: lu } }, lire_fewchat: null, oublier_fewchat: null,
	} });
	for (const [nom, lire, oublier] of [['Metricool', 'lire_metricool', 'oublier_metricool'], ['Fewchat', 'lire_fewchat', 'oublier_fewchat']]) {
		const zone = region(page, nom);
		await expect(zone).toContainText(`${nom} est connecté`);
		await expect(zone).toContainText("Lu aujourd'hui");
		await zone.getByRole('button', { name: 'Lire maintenant' }).click();
		await zone.getByRole('button', { name: 'Déconnecter' }).click();
		await expect.poll(() => [lire, oublier].every((type) => demandes.some((une) => une.type === type))).toBe(true);
	}
	await sansFauteGrave(page);
	await largeurs(page, 'connexions');
	expect(erreurs).toEqual([]);
});

test('comptes : l’heure habituelle se garde sur 24 heures, se vide, et se refuse si elle est mal écrite', async ({ page }) => {
	let comptes = [{ id: 'c', nom: 'Cuisine du soir', reseaux: {}, autre: '', son: { lufs: -14, ecart: 1, crete_max_db: -1 }, fige_s: null, heure: null as string | null }];
	await ouvrir(page, 'comptes', { reponses: {
		demarrage: () => demarrage(atelier({ fiche: { ...atelier().fiche, comptes } })),
		changer_comptes: (action: { comptes: typeof comptes }) => { comptes = action.comptes; return { action: 'c1' }; },
	} });
	await region(page, 'Comptes').getByRole('button', { expanded: false }).click();
	const champ = page.getByRole('textbox', { name: 'Heure de sortie habituelle' });
	await champ.fill('6:30 PM');
	await champ.press('Enter');
	await expect.poll(() => comptes[0].heure).toBe('18:30');
	await page.reload();
	await region(page, 'Comptes').getByRole('button', { expanded: false }).click();
	await expect(champ).toHaveValue(/^18\sh\s30$/);
	await capture(page, 'habitudes-comptes-1280');
	await champ.fill('plus tard');
	await champ.press('Enter');
	await expect(page.locator('.avis')).toContainText('Écris une heure de 0:00 à 23:59');
	await expect(champ).toHaveValue(/^18\sh\s30$/);
	await champ.fill('18h30');
	await champ.press('Enter');
	await expect(champ).toHaveValue(/^18\sh\s30$/);
	for (const width of [900, 640]) {
		await page.setViewportSize({ width, height: 900 });
		expect(await page.locator('main').evaluate((main) => main.scrollWidth - main.clientWidth), `à ${width}`).toBeLessThanOrEqual(1);
	}
	await capture(page, 'habitudes-comptes-640');
	await champ.fill('');
	await champ.press('Enter');
	await expect.poll(() => comptes[0].heure).toBeNull();
});
