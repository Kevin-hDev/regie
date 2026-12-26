// Le volet Légende : la commune est un fichier, un réseau peut avoir la sienne, et rien ne se perd pendant une relecture.
import { expect, test, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { montage, partie, piste } from './montageDonnees.ts';
import { REFUS, credit } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const CREDITS = [credit('Matin clair', 'Alba Fictive', 'https://exemple.test/matin'), credit('Pluie fine', 'Noé Inventé', 'https://exemple.test/pluie', { code: 'by-nc' })];
const avis = (page: Page) => page.locator('.avis');
const zone = (page: Page, nom = 'Contenu de legende.txt') => page.getByRole('textbox', { name: nom });
const etatDit = (page: Page) => page.locator('.barre-texte [role="status"]');

/** Une vidéo dont la légende commune est un fichier joué, et qui a deux crédits à recopier. */
async function ouvrir(page: Page, { avecFichier = true, legendes = {} } = {}) {
	const fichier = { contenu: 'Du pain sans machine.', rang: 0 };
	const texte = { chemin: 'legende.txt', nom: 'legende.txt', genre: 'texte', octets: 20, modifie_le: '2026-03-04T10:20:00Z', role: 'legende', adresse: null } as const;
	const joue = await montage(page, {
		onglet: 'legende', pistes: [piste('p1', partie('a', 'matin', 0))],
		regler: (etat) => { etat.musique.credits = CREDITS; etat.fiche.legendes = legendes; if (avecFichier) etat.fichiers.push(texte); },
		reponses: {
			lire_texte: () => ({ contenu: fichier.contenu, empreinte: `e${fichier.rang}`, modifiable: true, versions: [] }),
			ecrire_texte: ({ contenu }: { contenu: string }) => { fichier.contenu = contenu; fichier.rang += 1; return { type: 'ecrit', empreinte: `e${fichier.rang}` }; },
			creer_texte: () => { joue.etat.fichiers.push(texte); fichier.contenu = ''; return { chemin: 'legende.txt' }; },
		},
	});
	return { ...joue, fichier };
}
const choisir = async (page: Page, reseau: string) => { await page.getByRole('button', { name: /^Légende ouverte/ }).click(); await page.getByRole('menuitemradio', { name: reseau }).click(); };

test('la commune : écrite pendant une relecture sans rien perdre, crédits ajoutés une seule fois', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { fichier, dire, demandes } = await ouvrir(page);
	await expect(zone(page)).toHaveValue('Du pain sans machine.');
	await zone(page).focus();
	await page.keyboard.press('ControlOrMeta+a');
	await page.keyboard.type('Le pain, ');
	const lectures = () => demandes.filter(({ type }) => type === 'lire_texte').length;
	const avant = lectures();
	await dire();
	await expect.poll(lectures).toBeGreaterThan(avant);
	await page.keyboard.type('sans machine.');
	await expect(zone(page)).toHaveValue('Le pain, sans machine.');
	await expect(zone(page)).toBeFocused();
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(fichier.contenu).toBe('Le pain, sans machine.');
	await expect(page.locator('.pied-legende')).toContainText('22 caractères');

	await bouton(page, 'Ajouter les crédits').click();
	await expect(avis(page)).toContainText('Crédits ajoutés');
	const avec = await zone(page).inputValue();
	for (const credit of CREDITS) expect(avec.split(credit)).toHaveLength(2);
	await bouton(page, 'Ajouter les crédits').click();
	await expect(avis(page)).toContainText('Les crédits de la musique y sont.');
	await expect(zone(page)).toHaveValue(avec);
	await expect(bouton(page, 'Copier la légende')).toBeVisible();
	await capture(page, 'montage-legende-ecrite');
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('pas encore de légende : l’écran l’explique et la crée', async ({ page }) => {
	const { demandes } = await ouvrir(page, { avecFichier: false });
	await expect(page.locator('.volet')).toContainText("Cette vidéo n'a pas encore de légende.");
	await bouton(page, 'Écrire la légende').click();
	await expect(zone(page)).toBeVisible();
	expect(demandes.filter(({ type }) => type === 'creer_texte')).toEqual([{ type: 'creer_texte', video: 'v1', nom: 'legende', role: 'legende' }]);
});

test('un réseau : la sienne, puis retour à la commune, et « Annuler » la rend', async ({ page }) => {
	const { envois, etat, dire } = await ouvrir(page);
	const sienne = zone(page, 'Légende de TikTok');
	await page.getByRole('button', { name: /^Légende ouverte/ }).click();
	for (const logo of await page.getByRole('menuitemradio').locator('.logo').all()) await expect(logo).toHaveCSS('opacity', '1');
	await expect(page.getByRole('menuitemradio').locator('.logo')).toHaveCount(7);
	await capture(page, 'legende-logos');
	await page.keyboard.press('Escape');
	await choisir(page, 'TikTok');
	await expect(page.locator('.volet')).toContainText('TikTok reprend la légende commune.');
	const lacher = await retenir(page, 'ecrire_legende');
	await sienne.fill('Du pain en 12 secondes');
	await expect(etatDit(page)).toHaveText('Enregistrement…');
	// La réponse tarde, la vidéo se relit : ce qui est écrit reste.
	await sienne.press('End');
	await page.keyboard.type(' !');
	await dire();
	lacher();
	await expect(etatDit(page)).toHaveText('Enregistré');
	await expect(sienne).toHaveValue('Du pain en 12 secondes !');
	await expect.poll(() => etat.fiche.legendes.tiktok).toBe('Du pain en 12 secondes !');
	expect(envois('ecrire_legende')[0]).toEqual({ type: 'ecrire_legende', video: 'v1', reseau: 'tiktok', texte: 'Du pain en 12 secondes' });

	await bouton(page, 'Reprendre la commune').click();
	await expect(sienne).toHaveValue('');
	await expect.poll(() => etat.fiche.legendes.tiktok).toBeUndefined();
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect(sienne).toHaveValue('Du pain en 12 secondes !');
	await expect.poll(() => etat.fiche.legendes.tiktok).toBe('Du pain en 12 secondes !');
	await page.getByRole('button', { name: /^Légende ouverte/ }).click();
	await expect(page.getByRole('menuitemradio', { name: 'TikTok, la sienne' })).toBeVisible();
	await page.keyboard.press('Escape');

	await sienne.fill('a'.repeat(5001));
	await expect(page.locator('.pied-legende .souci')).toContainText('5 001 caractères, 5 000 au plus');
});

test('une relecture partie avant la dernière écriture et arrivée après ne ramène pas le texte d’avant', async ({ page }) => {
	// Le moteur joué n'annonce rien de lui-même : l'essai choisit quand la vidéo se relit.
	const legendes: Record<string, string> = {};
	const joue = await montage(page, {
		onglet: 'legende', regler: (etat) => { etat.fiche.legendes = legendes; },
		reponses: { ecrire_legende: ({ reseau, texte }: { reseau: string; texte: string }) => { legendes[reseau] = texte; joue.etat.fiche.revision += 1; return { action: 'e' }; } },
	});
	await choisir(page, 'TikTok');
	const sienne = zone(page, 'Légende de TikTok');
	await sienne.fill('Du pain');
	await expect(etatDit(page)).toHaveText('Enregistré');
	let partie = false;
	let lacher = () => {};
	const attente = new Promise<void>((suite) => { lacher = suite; });
	await page.route('**/agir', async (route) => {
		if (partie || route.request().postDataJSON().type !== 'video') return route.fallback();
		partie = true;
		const donnees = structuredClone(joue.etat);
		await attente;
		return route.fulfill({ json: { type: 'video', donnees } });
	});
	await joue.dire();
	await expect.poll(() => partie).toBe(true);
	await sienne.fill('Du pain en 12 secondes');
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(legendes.tiktok).toBe('Du pain en 12 secondes');
	const relue = () => page.waitForResponse((reponse) => reponse.url().endsWith('/agir') && reponse.request().postDataJSON().type === 'video');
	const enRetard = relue();
	lacher();
	await (await enRetard).finished();
	await page.waitForTimeout(300);
	await expect(sienne).toHaveValue('Du pain en 12 secondes', { timeout: 1 });
	const suivante = relue();
	await joue.dire();
	await (await suivante).finished();
	// Écrite, puis annulée avant d'être relue : le texte rendu est celui de la dernière lecture, et il revient quand même.
	await sienne.fill('Du pain, vite');
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(legendes.tiktok).toBe('Du pain, vite');
	legendes.tiktok = 'Du pain en 12 secondes';
	joue.etat.fiche.revision += 1;
	await joue.dire();
	await expect(sienne).toHaveValue('Du pain en 12 secondes');
});

test('refusée : le texte reste, l’écran dit pourquoi, et « Réessayer » l’enregistre', async ({ page }) => {
	const refus = { ecrire_legende: REFUS.disqueMuet };
	const garde: { ecrire_legende?: (typeof refus)['ecrire_legende'] } = refus;
	const { etat } = await montage(page, { onglet: 'legende', refus: garde });
	await choisir(page, 'Instagram');
	const sienne = zone(page, 'Légende de Instagram');
	await sienne.fill('Bonjour');
	await expect(page.locator('.volet')).toContainText(REFUS.disqueMuet.message);
	await expect(sienne).toHaveValue('Bonjour');
	delete garde.ecrire_legende;
	await bouton(page, 'Réessayer').click();
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(etat.fiche.legendes.instagram).toBe('Bonjour');
});
