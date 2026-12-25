// L'onglet Script : enregistrement, conflit dans les deux sens, versions, lecture seule, nouveau script.
import { expect, test, type Page } from '@playwright/test';
import { banc, detail } from './videoDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const SCRIPT = 'Bonjour à tous.\nAujourd’hui, on fait du pain <b>sans</b> machine.';
type Ecriture = { contenu: string; empreinte: string };

/** Un disque joué : il refuse d'écrire par-dessus un texte qui n'est pas celui qu'on a lu. */
function disque(contenu = SCRIPT) {
	const etat = { contenu, empreinte: 'e0', rang: 0 };
	return {
		etat,
		changer: (autre: string) => { etat.contenu = autre; etat.empreinte = `e${++etat.rang}`; },
		reponses: {
			lire_texte: () => ({ contenu: etat.contenu, empreinte: etat.empreinte, modifiable: true, versions: [{ id: 'ancienne', le: '2026-03-03T09:00:00Z', octets: 2100 }] }),
			ecrire_texte: (action: Ecriture) => {
				if (action.empreinte !== etat.empreinte) return { type: 'change_ailleurs', sur_le_disque: etat.contenu, empreinte: etat.empreinte };
				etat.contenu = action.contenu;
				etat.empreinte = `e${++etat.rang}`;
				return { type: 'ecrit', empreinte: etat.empreinte };
			},
		},
	};
}
const zone = (page: Page) => page.getByRole('textbox', { name: 'Contenu de script.txt' });
const etatDit = (page: Page) => page.locator('.barre-texte [role="status"]');
const bouton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

async function ouvrir(page: Page, joue = disque()) {
	const banque = await banc(page, { video: detail(), ...joue.reponses });
	await page.goto('/#/video/v1?onglet=script');
	await expect(zone(page)).toHaveValue(joue.etat.contenu);
	return { ...banque, ...joue };
}
const finir = async (page: Page) => { await zone(page).focus(); await page.keyboard.press('ControlOrMeta+ArrowDown'); await zone(page).evaluate((element: HTMLTextAreaElement) => element.setSelectionRange(element.value.length, element.value.length)); };

test('le script reconnu s’ouvre, ses mots se comptent, et s’enregistre une seconde après la frappe', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { etat, demandes, annoncer } = await ouvrir(page);
	await expect(page.getByText(/environ.*à voix haute/)).toBeVisible();
	await expect(etatDit(page)).toHaveText('Enregistré');
	await capture(page, 'script');
	await sansFauteGrave(page);
	await finir(page);
	await page.keyboard.type(' À vos tabliers');
	await expect(etatDit(page)).toHaveText('Pas encore enregistré');
	// Une annonce pendant la frappe : le texte se relit, la saisie ne bouge pas.
	const lectures = () => demandes.filter(({ type }) => type === 'lire_texte').length;
	const avant = lectures();
	await annoncer({ type: 'videos', videos: ['v1'] });
	await expect.poll(lectures).toBeGreaterThan(avant);
	await page.keyboard.type(' jr k.');
	await expect(zone(page)).toBeFocused();
	await expect(zone(page)).toHaveValue(`${SCRIPT} À vos tabliers jr k.`);
	await expect(etatDit(page)).toHaveText('Enregistré');
	expect(etat.contenu).toBe(`${SCRIPT} À vos tabliers jr k.`);
	expect(erreurs).toEqual([]);
});

test('quitter l’écran enregistre tout de suite', async ({ page }) => {
	const { etat } = await ouvrir(page);
	await finir(page);
	await page.keyboard.type(' Fin');
	await page.getByRole('button', { name: /^Autres volets/ }).click();
	await page.getByRole('menuitemradio', { name: 'Fichiers' }).click();
	await expect.poll(() => etat.contenu).toBe(`${SCRIPT} Fin`);
});

test('changé ailleurs : garder la mienne l’écrit', async ({ page }) => {
	const { etat, changer } = await ouvrir(page);
	changer('Version d’un autre ordinateur.');
	await finir(page);
	await page.keyboard.type(' La mienne.');
	await expect(page.getByRole('region', { name: 'Ta version' })).toContainText('La mienne.');
	await expect(page.getByRole('region', { name: 'La version du disque' })).toContainText('autre ordinateur');
	expect(etat.contenu).toBe('Version d’un autre ordinateur.');
	await capture(page, 'script-conflit');
	await sansFauteGrave(page);
	await page.setViewportSize({ width: 640, height: 480 });
	await capture(page, 'script-conflit-640');
	await sansFauteGrave(page);
	await bouton(page, 'Garder la mienne').click();
	await expect.poll(() => etat.contenu).toBe(`${SCRIPT} La mienne.`);
	await expect(etatDit(page)).toHaveText('Enregistré');
});

test('changé ailleurs : prendre celle du disque met la mienne de côté, et elle se reprend', async ({ page }) => {
	const { etat, changer } = await ouvrir(page);
	changer('Version d’un autre ordinateur.');
	await finir(page);
	await page.keyboard.type(' La mienne.');
	await bouton(page, 'Prendre celle du disque').click();
	await expect(zone(page)).toHaveValue('Version d’un autre ordinateur.');
	await page.reload();
	await expect(zone(page)).toHaveValue('Version d’un autre ordinateur.');
	await capture(page, 'script-de-cote');
	await bouton(page, 'La jeter').click();
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect(zone(page)).toHaveValue('Version d’un autre ordinateur.');
	await bouton(page, 'La reprendre').click();
	await expect.poll(() => etat.contenu).toBe(`${SCRIPT} La mienne.`);
});

test('une version gardée se montre et se reprend, avec une annulation', async ({ page }) => {
	const joue = disque();
	await banc(page, { video: detail(), ...joue.reponses, lire_version: 'Le tout premier jet.' });
	await page.goto('/#/video/v1?onglet=script');
	await page.getByRole('button', { name: 'Versions gardées' }).click();
	await page.getByRole('menuitem', { name: /Version du/ }).click();
	await expect(page.getByText('Le tout premier jet.')).toBeVisible();
	await capture(page, 'script-version');
	await sansFauteGrave(page);
	await bouton(page, 'Reprendre cette version').click();
	await expect.poll(() => joue.etat.contenu).toBe('Le tout premier jet.');
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => joue.etat.contenu).toBe(SCRIPT);
});

test('un refus garde le texte et dit pourquoi', async ({ page }) => {
	const joue = disque();
	await banc(page, { video: detail(), ...joue.reponses }, { ecrire_texte: { code: 'interne', message: 'Le disque est plein.', reessayable: true } });
	await page.goto('/#/video/v1?onglet=script');
	await finir(page);
	await page.keyboard.type(' Gardé');
	await expect(page.getByText('Le disque est plein.')).toBeVisible();
	await expect(etatDit(page)).toHaveText('Pas encore enregistré');
	await capture(page, 'script-refus');
	await page.reload();
	await expect(zone(page)).toHaveValue(`${SCRIPT} Gardé`);
});

test('une relecture ratée le dit sur une ligne, sans prendre la place du texte', async ({ page }) => {
	const refus: Parameters<typeof banc>[2] = {};
	const joue = await banc(page, { video: detail(), ...disque().reponses }, refus);
	await page.goto('/#/video/v1?onglet=script');
	await expect(zone(page)).toHaveValue(SCRIPT);
	const hauteur = async () => (await zone(page).boundingBox())!.height;
	const avant = await hauteur();
	refus.lire_texte = { code: 'interne', message: 'Régie n’a pas pu lire ce texte.', reessayable: false };
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	const bandeau = page.locator('.volet-script .bandeau');
	await expect(bandeau).toContainText('Régie n’a pas pu lire ce texte.');
	await capture(page, 'script-relecture-ratee');
	await sansFauteGrave(page);
	const { height } = (await bandeau.boundingBox())!;
	expect(height).toBeLessThan(90);
	expect(avant - (await hauteur())).toBeLessThan(height + 20);
});

test('un script qu’on vient de créer reste ouvert avant même d’être dans la liste', async ({ page }) => {
	const cree = { chemin: 'suite.txt', nom: 'suite.txt', genre: 'texte', octets: 0, modifie_le: '2026-03-04T10:20:00Z', role: null, adresse: null };
	const joue = await banc(page, { video: detail(), creer_texte: cree, lire_texte: ({ chemin }: { chemin: string }) => ({ contenu: `Dans ${chemin}`, empreinte: chemin, modifiable: true, versions: [] }) });
	await page.goto('/#/video/v1?onglet=script');
	await expect(zone(page)).toHaveValue('Dans script.txt');
	await bouton(page, 'Nouveau script').click();
	await bouton(page, 'Créer').click();
	const suite = page.getByRole('textbox', { name: 'Contenu de suite.txt' });
	await expect(suite).toHaveValue('Dans suite.txt');
	const relues = () => joue.demandes.filter(({ type }) => type === 'video').length;
	const avant = relues();
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	await expect.poll(relues).toBeGreaterThan(avant);
	await expect(suite).toHaveValue('Dans suite.txt');
});

/** Un script et des notes, puis le script disparaît du dossier ; chaque écriture d'un texte de `refuses` échoue. */
async function perdreLeScript(page: Page, preparer: () => Promise<void>, refuses: string[] = []) {
	const video = detail();
	const joue = await banc(page, {
		video: () => video, videos: [video.vue],
		lire_texte: ({ chemin }: { chemin: string }) => ({ contenu: `Dans ${chemin}`, empreinte: chemin, modifiable: true, versions: [] }),
		ecrire_texte: ({ chemin, empreinte }: Ecriture & { chemin: string }) => (chemin === empreinte ? { type: 'ecrit', empreinte } : { type: 'change_ailleurs', sur_le_disque: `Dans ${chemin}`, empreinte: chemin }),
	});
	await page.route('**/agir', (route) => {
		const { type, chemin } = route.request().postDataJSON() as { type: string; chemin?: string };
		return type === 'ecrire_texte' && refuses.includes(chemin!) ? route.fulfill({ status: 400, json: { code: 'interne', message: 'Le disque est plein.', reessayable: false } }) : route.fallback();
	});
	await page.goto('/#/video/v1?onglet=script');
	await expect(zone(page)).toHaveValue('Dans script.txt');
	await preparer();
	video.fichiers = video.fichiers.filter(({ chemin }) => chemin !== 'script.txt');
	delete video.fiche.pieces.script;
	await joue.annoncer({ type: 'videos', videos: ['v1'] });
	return joue;
}
const notes = (page: Page) => page.getByRole('textbox', { name: 'Contenu de notes.md' });

test('le script ouvert disparaît du dossier : l’écran passe au texte qui reste', async ({ page }) => {
	const joue = await perdreLeScript(page, async () => {});
	await expect(notes(page)).toHaveValue('Dans notes.md');
	expect(joue.demandes.filter(({ type }) => type === 'ecrire_texte')).toEqual([]);
});

test('le script disparaît avec une phrase pas encore enregistrée : elle reste à l’écran, et n’écrase pas l’autre texte', async ({ page }) => {
	await perdreLeScript(page, async () => {
		await zone(page).fill('Ma phrase.');
		await expect(page.getByText('Le disque est plein.')).toBeVisible();
	}, ['script.txt']);
	await expect(page.getByRole('region', { name: 'Ta version' })).toContainText('Ma phrase.');
	await expect(page.getByRole('region', { name: 'La version du disque' })).toContainText('Dans notes.md');
	await capture(page, 'script-disparu-conflit');
	await page.reload();
	await expect(page.getByRole('region', { name: 'Ta version' })).toContainText('Ma phrase.');
});

test('deux textes pas encore enregistrés : aucun n’efface l’autre, et le menu mène au second', async ({ page }) => {
	await perdreLeScript(page, async () => {
		const choix = page.getByRole('button', { name: /^Texte ouvert/ });
		await choix.click();
		await page.getByRole('menuitemradio', { name: 'notes.md' }).click();
		await notes(page).fill('Mes notes.');
		await expect(page.getByText('Le disque est plein.')).toBeVisible();
		await choix.click();
		await page.getByRole('menuitemradio', { name: 'script.txt' }).click();
		await zone(page).fill('Ma phrase.');
		await expect(page.getByText('Le disque est plein.')).toBeVisible();
	}, ['script.txt', 'notes.md']);
	await expect(page.getByRole('button', { name: 'Texte ouvert : script.txt' })).toBeVisible();
	await expect(zone(page)).toHaveValue('Ma phrase.');
	await page.getByRole('button', { name: /^Texte ouvert/ }).click();
	await page.getByRole('menuitemradio', { name: 'notes.md' }).click();
	await expect(notes(page)).toHaveValue('Mes notes.');
});

test('lecture seule, avec l’explication', async ({ page }) => {
	await banc(page, { video: detail(), lire_texte: { contenu: SCRIPT, empreinte: 'e', modifiable: false, versions: [] } });
	await page.goto('/#/video/v1?onglet=script');
	await expect(zone(page)).toHaveAttribute('readonly', '');
	await expect(page.getByText('codage ancien')).toBeVisible();
	await capture(page, 'script-lecture-seule');
	await sansFauteGrave(page);
});

test('aucun script : dire quoi faire, puis en créer un', async ({ page }) => {
	const video = detail('vertical', { fichiers: [] });
	const joue = await banc(page, { video, creer_texte: { chemin: 'script.txt', nom: 'script.txt', genre: 'texte', octets: 0, modifie_le: '2026-03-04T10:20:00Z', role: 'script', adresse: null }, lire_texte: { contenu: '', empreinte: 'e', modifiable: true, versions: [] } });
	await page.goto('/#/video/v1?onglet=script');
	await expect(page.getByText(/Aucun script dans ce dossier/)).toBeVisible();
	await capture(page, 'script-aucun');
	await sansFauteGrave(page);
	await bouton(page, 'Nouveau script').click();
	await expect(page.getByRole('dialog').getByRole('textbox')).toBeFocused();
	await capture(page, 'script-nouveau');
	await bouton(page, 'Créer').click();
	await expect(zone(page)).toHaveValue('');
	expect(joue.demandes).toContainEqual({ type: 'creer_texte', video: 'v1', nom: 'script', role: 'script' });
});
