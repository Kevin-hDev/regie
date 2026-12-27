// Les comptes, dans Réglages : où sortent les vidéos, et ce que le contrôle attend.
import { expect, test, type Page } from './page.ts';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Compte } from '../ecrans/plateforme/contrat/Compte.ts';
import type { Reseau } from '../ecrans/plateforme/contrat/Reseau.ts';
import { COMPTES_TYPES } from '../ecrans/plateforme/contrat/reseaux.ts';
import { demarrage } from './bancJoue.ts';
import { compte } from './controleDonnees.ts';
import { atelier } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc, bouton } from './videoDonnees.ts';

const COURTE = COMPTES_TYPES[0];
const CUISINE = compte('c', 'Cuisine du soir');
const PARTOUT: Reseau[] = ['tiktok', 'instagram', 'youtube', 'facebook', 'linkedin', 'x', 'autre'];
const DIMANCHE = compte('d', 'Les recettes du dimanche matin racontées à toute la famille !');

/** Les réglages, avec un moteur qui garde les comptes et l'annonce. */
async function reglages(page: Page, depart: Compte[], refus: Parameters<typeof banc>[2] = {}) {
	const garde = { comptes: structuredClone(depart) };
	let joue: Awaited<ReturnType<typeof banc>>;
	joue = await banc(page, {
		demarrage: () => demarrage(atelier({ fiche: { ...atelier().fiche, comptes: garde.comptes } })), videos: [], historique: [], travaux: [],
		changer_comptes: ({ comptes }: { comptes: Compte[] }) => { garde.comptes = comptes; void joue.annoncer({ type: 'atelier' }); return { action: 'c1' }; },
		annuler: { id: 'c1', le: '2026-05-31T10:00:00Z', quoi: 'Compte retiré', video: null, par: 'utilisateur', annulable: false, annulee: true },
	}, refus);
	await page.goto('/#/reglages/comptes');
	await expect(section(page)).toBeVisible();
	return { ...joue, garde };
}
const section = (page: Page) => page.getByRole('region', { name: 'Comptes' });
const groupe = (page: Page, nom: string) => section(page).getByRole('group', { name: nom, exact: true });
/** Un compte arrive replié : son nom l'ouvre. */
const deplier = (page: Page, nom: string) => groupe(page, nom).getByRole('button', { expanded: false }).press('Enter');
const interrupteur = (page: Page, nom: string, reseau: string) => groupe(page, nom).getByRole('switch', { name: reseau, exact: true });
/** Ce qui dépasse de la ligne repliée d'un compte, ou s'y coupe. */
const coupes = (page: Page, nom: string) => groupe(page, nom).getByRole('button', { expanded: false }).evaluate((ligne) => [...ligne.querySelectorAll('b, .discret, .nom-reseau')]
	.filter((un) => un.scrollWidth > un.clientWidth || un.getBoundingClientRect().right > ligne.getBoundingClientRect().right).map(({ textContent }) => textContent));
const envois = (demandes: Action[]) => demandes.filter(({ type }) => type === 'changer_comptes');

test('sans compte, une phrase ; en ajouter un au clavier garde les seuls réseaux cochés, aux valeurs du modèle', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { garde } = await reglages(page, []);
	await expect(section(page)).toContainText('Aucun compte.');
	const ajouter = bouton(page, 'Ajouter un compte');
	await ajouter.press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Ajouter un compte' });
	await feuille.getByRole('button', { name: 'Ajouter', exact: true }).press('Enter');
	await expect(feuille).toContainText('Donne un nom à ce compte.');
	expect(garde.comptes).toEqual([]);
	await feuille.getByRole('textbox', { name: 'Nom du compte' }).fill('Jardin');
	await capture(page, 'comptes-ajouter');
	await sansFauteGrave(page);
	await feuille.getByRole('radio', { name: 'Vidéo longue' }).click();
	await feuille.getByRole('switch', { name: 'YouTube' }).press('Space');
	await feuille.getByRole('textbox', { name: 'Nom du compte' }).press('Enter');
	await expect(groupe(page, 'Jardin')).toContainText('YouTube');
	await expect(ajouter).toBeFocused();
	await deplier(page, 'Jardin');
	await expect(groupe(page, 'Jardin')).toContainText('1920 × 1080');
	expect(garde.comptes).toMatchObject([{ nom: 'Jardin', autre: '', son: COURTE.son, reseaux: { youtube: { taille: { largeur: 1920, hauteur: 1080 } } } }]);
	expect(Object.keys(garde.comptes[0].reseaux)).toEqual(['youtube']);
	expect(erreurs).toEqual([]);
});

test('un compte tient sur une ligne, avec ses réseaux ; son nom l’ouvre et le referme sans toucher aux autres', async ({ page }) => {
	const { demandes } = await reglages(page, [CUISINE, compte('j', 'Jardin', ['autre'], { autre: 'Le site du village' }), compte('v', 'Voile', []), compte('p', DIMANCHE.nom, PARTOUT)]);
	const nom = groupe(page, CUISINE.nom).getByRole('button', { name: new RegExp(`^${CUISINE.nom}`) });
	await expect(nom).toHaveAttribute('aria-expanded', 'false');
	await expect(nom).toHaveText(/TikTok, Instagram$/);
	await expect(groupe(page, 'Jardin')).toContainText('Le site du village');
	await expect(groupe(page, 'Voile')).toContainText('Aucun réseau');
	await expect(section(page).getByRole('switch')).toHaveCount(0);
	expect(await nom.evaluate((un) => un.closest('[role=group]')!.getBoundingClientRect().height)).toBeLessThan(48);
	await capture(page, 'comptes-replie');
	for (const largeur of [1280, 640]) {
		await page.setViewportSize({ width: largeur, height: 800 });
		for (const un of [CUISINE.nom, 'Jardin', 'Voile', DIMANCHE.nom]) await expect.poll(() => coupes(page, un)).toEqual([]);
	}
	await capture(page, 'comptes-640-partout');
	await page.setViewportSize({ width: 1280, height: 800 });
	await nom.click();
	await expect(nom).toHaveAttribute('aria-expanded', 'true');
	await expect(interrupteur(page, CUISINE.nom, 'TikTok')).toBeVisible();
	await expect(groupe(page, 'Jardin').getByRole('switch')).toHaveCount(0);
	await capture(page, 'comptes-ouvert');
	await sansFauteGrave(page);
	// Un nom en cours de frappe s'enregistre quand on referme.
	await groupe(page, CUISINE.nom).getByRole('textbox', { name: 'Nom du compte' }).fill('Cuisine du midi');
	await nom.click();
	await expect(groupe(page, 'Cuisine du midi').getByRole('button', { expanded: false })).toBeVisible();
	await expect(section(page).getByRole('switch')).toHaveCount(0);
	expect(envois(demandes)).toHaveLength(1);
});

test('renommer, et deux réseaux basculés coup sur coup : aucun ne défait l’autre', async ({ page }) => {
	const { garde, demandes } = await reglages(page, [CUISINE]);
	await deplier(page, CUISINE.nom);
	const nom = groupe(page, 'Cuisine du soir').getByRole('textbox', { name: 'Nom du compte' });
	await nom.fill('Cuisine du midi');
	await nom.press('Enter');
	await expect(groupe(page, 'Cuisine du midi')).toBeVisible();
	await expect(groupe(page, 'Cuisine du midi').getByRole('textbox', { name: 'Nom du compte' })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(groupe(page, 'Cuisine du midi').getByRole('textbox', { name: 'Heure de sortie habituelle' })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(interrupteur(page, 'Cuisine du midi', 'TikTok')).toBeFocused();
	const avant = envois(demandes).length;
	// Dans le même instant : l'écran n'a rien relu entre les deux.
	await groupe(page, 'Cuisine du midi').evaluate((ligne) => { for (const un of ['YouTube', 'Facebook']) [...ligne.querySelectorAll<HTMLElement>('[role=switch]')].find(({ textContent }) => textContent === un)!.click(); });
	await expect.poll(() => envois(demandes).length).toBe(avant + 2);
	expect(Object.keys(garde.comptes[0].reseaux).sort()).toEqual(['facebook', 'instagram', 'tiktok', 'youtube']);
	expect(garde.comptes[0].reseaux.youtube?.taille).toEqual({ largeur: 1080, hauteur: 1920 });
	await interrupteur(page, 'Cuisine du midi', 'TikTok').press('Space');
	await expect(interrupteur(page, 'Cuisine du midi', 'TikTok')).toHaveAttribute('aria-checked', 'false');
	await expect(interrupteur(page, 'Cuisine du midi', 'TikTok')).toBeFocused();
	await expect(groupe(page, 'Cuisine du midi').getByRole('button', { name: 'Régler TikTok' })).toHaveCount(0);
});

test('les valeurs d’un réseau : d’où elles viennent, une valeur fausse se dit sous son champ, vide veut dire pas contrôlé', async ({ page }) => {
	const ouverts: string[] = [];
	await page.route('**/ouvrir**', (route) => { ouverts.push(route.request().postData() ?? route.request().url()); return route.fulfill({ json: null }); });
	const { garde, demandes } = await reglages(page, [CUISINE]);
	await deplier(page, CUISINE.nom);
	const regler = groupe(page, 'Cuisine du soir').getByRole('button', { name: 'Régler Instagram' });
	await regler.press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Instagram' });
	await expect(feuille).toContainText(/lues le 25\sdéc\.( 2026)? sur/);
	await capture(page, 'comptes-reseau');
	await sansFauteGrave(page);
	await feuille.getByRole('textbox', { name: "Hauteur de l'image" }).fill('9000');
	await feuille.getByRole('button', { name: 'Enregistrer' }).click();
	await expect(feuille).toContainText(/Écris un nombre entier de 16 à 8\s?192/);
	expect(envois(demandes)).toEqual([]);
	await feuille.getByRole('textbox', { name: "Hauteur de l'image" }).fill('1350');
	await feuille.getByRole('textbox', { name: 'Durée au moins, en secondes' }).fill('2,5');
	await feuille.getByRole('textbox', { name: 'Durée au plus, en secondes' }).fill('');
	await feuille.getByRole('textbox', { name: 'Légende au plus, en caractères' }).press('Enter');
	await expect(feuille).toHaveCount(0);
	expect(garde.comptes[0].reseaux.instagram).toMatchObject({ taille: { largeur: 1080, hauteur: 1350 }, duree_min_s: 2.5, duree_max_s: null });
	await expect(regler).toBeFocused();
	await expect(groupe(page, 'Cuisine du soir')).toContainText(/1080 × 1350, 2,5\ss au moins/);
});

test('un autre réseau se nomme, et dit que ses valeurs viennent de toi', async ({ page }) => {
	const { garde } = await reglages(page, [CUISINE]);
	await deplier(page, CUISINE.nom);
	await interrupteur(page, 'Cuisine du soir', 'Autre réseau').press('Enter');
	await groupe(page, 'Cuisine du soir').getByRole('button', { name: 'Régler Autre réseau' }).press('Enter');
	const feuille = page.getByRole('dialog');
	await expect(feuille).toContainText("c'est toi qui donnes ses valeurs");
	await feuille.getByRole('textbox', { name: 'Nom de ce réseau' }).fill('Le site du village');
	await feuille.getByRole('button', { name: 'Enregistrer' }).press('Enter');
	await expect(interrupteur(page, 'Cuisine du soir', 'Le site du village')).toHaveAttribute('aria-checked', 'true');
	expect(garde.comptes[0].autre).toBe('Le site du village');
});

test('le son et les images arrêtées se règlent au clavier ; un refus garde les réglages dans la feuille', async ({ page }) => {
	const refus: NonNullable<Parameters<typeof banc>[2]> = { changer_comptes: REFUS.disquePlein };
	const { garde } = await reglages(page, [CUISINE], refus);
	await deplier(page, CUISINE.nom);
	await groupe(page, 'Cuisine du soir').getByRole('button', { name: 'Régler son et images arrêtées' }).press('Enter');
	const feuille = page.getByRole('dialog', { name: 'Son et images arrêtées' });
	await feuille.getByRole('slider', { name: 'Volume' }).press('ArrowRight');
	await feuille.getByRole('slider', { name: 'Crête' }).press('ArrowLeft');
	await expect(feuille).toContainText('−13,5 LUFS');
	await feuille.getByRole('slider', { name: 'À partir de' }).press('ArrowRight');
	await capture(page, 'comptes-son');
	await sansFauteGrave(page);
	await feuille.getByRole('button', { name: 'Enregistrer' }).press('Enter');
	await expect(feuille.getByRole('alert')).toContainText(REFUS.disquePlein.message);
	await expect(feuille).toContainText('−13,5 LUFS');
	delete refus.changer_comptes;
	await feuille.getByRole('switch', { name: 'Signaler les images arrêtées' }).press('Space');
	await expect(feuille.getByRole('slider', { name: 'À partir de' })).toHaveCount(0);
	await feuille.getByRole('button', { name: 'Enregistrer' }).press('Enter');
	await expect(groupe(page, 'Cuisine du soir')).toContainText('images arrêtées pas signalées');
	expect(garde.comptes[0]).toMatchObject({ son: { lufs: -13.5, ecart: 1, crete_max_db: -1.5 }, fige_s: null });
});

test('retirer s’annule, et le clavier passe au compte voisin puis au bouton d’ajout ; un refus se dit et rend le nom', async ({ page }) => {
	const refus: NonNullable<Parameters<typeof banc>[2]> = {};
	const { demandes } = await reglages(page, [CUISINE, DIMANCHE], refus);
	refus.changer_comptes = REFUS.disquePlein;
	await deplier(page, CUISINE.nom);
	const nom = groupe(page, CUISINE.nom).getByRole('textbox', { name: 'Nom du compte' });
	await nom.fill('Autre nom');
	await nom.press('Enter');
	await expect(page.locator('.avis')).toContainText(REFUS.disquePlein.message);
	await expect(nom).toHaveValue(CUISINE.nom);
	await expect(nom).toBeFocused();
	delete refus.changer_comptes;
	await bouton(page, `Retirer le compte ${CUISINE.nom}`).press('Enter');
	await expect(groupe(page, CUISINE.nom)).toHaveCount(0);
	await expect(groupe(page, DIMANCHE.nom).getByRole('button', { expanded: false })).toBeFocused();
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'annuler', action: 'c1' });
	await page.getByRole('button', { name: /^Retirer le compte Les recettes/ }).press('Enter');
	await expect(section(page)).toContainText('Aucun compte.');
	await expect(bouton(page, 'Ajouter un compte')).toBeFocused();
});

test('au plus vingt comptes, dit au moment d’en ajouter un ; rien de coupé à 640 px', async ({ page }) => {
	const tous = [DIMANCHE, ...Array.from({ length: 19 }, (_, rang) => compte(`n${rang}`, `Compte ${rang + 1}`))];
	await reglages(page, tous);
	await section(page).scrollIntoViewIfNeeded();
	await capture(page, 'comptes');
	await bouton(page, 'Ajouter un compte').press('Enter');
	await expect(page.locator('.avis')).toContainText(/20 comptes au plus\. Retires-en un/);
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await page.setViewportSize({ width: 640, height: 800 });
	await section(page).evaluate((partie) => partie.scrollIntoView());
	await capture(page, 'comptes-640');
	await sansFauteGrave(page);
	expect(await page.evaluate(() => document.querySelector('main')!.scrollWidth - document.querySelector('main')!.clientWidth)).toBe(0);
});

test('à 640 px, les feuilles d’un compte tiennent, avec un nom de réseau sans espace', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 800 });
	const autre = 'Lesitedenotrevillagequiparledecuisineetdejardinagetoutelannee';
	await reglages(page, [compte('d', DIMANCHE.nom, ['tiktok', 'autre'], { autre })]);
	await capture(page, 'comptes-640-replie');
	expect(await coupes(page, DIMANCHE.nom)).toEqual([]);
	await deplier(page, DIMANCHE.nom);
	const feuille = page.getByRole('dialog');
	for (const [nom, image] of [[`Régler ${autre}`, 'autre'], ['Régler TikTok', 'reseau'], ['Régler son et images arrêtées', 'son']]) {
		await section(page).getByRole('button', { name: nom }).press('Enter');
		await expect(feuille).toBeVisible();
		expect(await feuille.evaluate((une) => [...une.querySelectorAll('*')].filter((un) => !un.closest('svg') && un.getBoundingClientRect().right > une.getBoundingClientRect().right).length)).toBe(0);
		await capture(page, `comptes-640-${image}`);
		await page.keyboard.press('Escape');
		await expect(section(page).getByRole('button', { name: nom })).toBeFocused();
	}
	await capture(page, 'comptes-640-bas');
});
