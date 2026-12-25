// Les erreurs à ne plus refaire : depuis un retour, puis dans leur rubrique.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Compte } from '../ecrans/plateforme/contrat/Compte.ts';
import type { Lecon } from '../ecrans/plateforme/contrat/Lecon.ts';
import type { LeconVue } from '../ecrans/plateforme/contrat/LeconVue.ts';
import { demarrage } from './bancJoue.ts';
import { CUISINE, compte, controlee, lecon } from './controleDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { ATELIER, FAIT, banc, bouton, detail, jouer, lecture, retour } from './videoDonnees.ts';

const NOTE = { phrase: 'Raccourcir la fin.', exemple: { video: 'v1', instant_s: 7 }, verification: { type: 'a_regarder' }, compte: null, au_repos: false };
const LONGUE = "Le texte à l'écran passe beaucoup trop vite pour être lu jusqu'au bout, surtout quand deux phrases s'enchaînent sans laisser le temps de respirer.";
const JARDIN = compte('d', 'Les recettes du dimanche matin racontées à toute la famille');
const ligne = (page: Page, texte: string) => page.locator('.erreurs-notees > li').filter({ hasText: texte });
const actions = (page: Page, texte: string) => ligne(page, texte).getByRole('button', { name: 'Actions sur cette erreur' });
const envois = (demandes: Action[], type: Action['type']) => demandes.filter((une) => une.type === type);

/** La rubrique, avec un moteur qui retient ce qu'on écrit. */
async function rubrique(page: Page, depart: LeconVue[], comptes: Compte[] = [CUISINE, JARDIN]) {
	const vues = structuredClone(depart);
	let joue: Awaited<ReturnType<typeof banc>>;
	const annoncer = () => { void joue.annoncer({ type: 'atelier' }); return { action: 'a' }; };
	joue = await banc(page, {
		demarrage: demarrage({ ...ATELIER, fiche: { ...ATELIER.fiche, comptes } }), videos: [detail().vue], video: detail(), lecons: () => vues,
		ecrire_lecon: ({ lecon: id, consigne }: { lecon: string | null; consigne: Lecon['consigne'] }) => {
			const vue = vues.find((une) => une.lecon.id === id);
			if (vue) vue.lecon.consigne = consigne;
			else vues.push({ lecon: { id: `n${vues.length}`, consigne, creee_le: '2026-03-05T10:20:00Z' }, exemple: null, revenue_dans: [] });
			return annoncer();
		},
		retirer_lecon: ({ lecon: id }: { lecon: string }) => { vues.splice(vues.findIndex((une) => une.lecon.id === id), 1); return annoncer(); },
	});
	await page.goto('/#/erreurs');
	return { ...joue, vues };
}
const vue = (une: Lecon, exemple: string | null, revenue_dans: string[] = []): LeconVue => ({ lecon: une, exemple, revenue_dans });
const TROIS = [
	vue(lecon('p', LONGUE, { exemple: { video: 'v1', instant_s: 7.5 }, compte: 'd' }), 'Recette du pain', ['v1', 'v2']),
	vue(lecon('q', "L'image reste figée à la fin", { verification: { type: 'fige', max_s: 2.5 }, exemple: { video: 'partie', instant_s: 2 } }), null),
	vue(lecon('r', 'Musique trop forte', { verification: { type: 'volume' }, au_repos: true }), null),
];

test('depuis un retour de la vidéo : la feuille reprend sa phrase et sa seconde, la mesure et le compte se choisissent', async ({ page }) => {
	const joue = await controlee(page, { onglet: 'retours', comptes: [CUISINE, JARDIN], regler: (etat) => { etat.fiche.retours = [retour('r', 7, 'Raccourcir la fin.')]; }, reponses: { ecrire_lecon: FAIT } });
	await bouton(page, 'Actions sur ce retour').click();
	await page.getByRole('menuitem', { name: 'Ne plus refaire' }).click();
	const feuille = page.getByRole('dialog', { name: 'Ne plus refaire' });
	await expect(feuille.getByRole('textbox')).toHaveValue('Raccourcir la fin.');
	await expect(feuille).toContainText('Exemple : « Recette du pain », à 0:07');
	await capture(page, 'erreurs-depuis-un-retour');
	await sansFauteGrave(page);
	await feuille.getByRole('button', { name: /^Comment la vérifier/ }).click();
	await page.getByRole('menuitemradio', { name: 'Durée' }).click();
	await feuille.getByRole('button', { name: /^Pour qui/ }).press('Enter');
	await page.getByRole('menuitemradio', { name: JARDIN.nom }).press('Enter');
	await expect(feuille).toContainText('Régie mesure déjà la durée');
	await feuille.getByRole('button', { name: 'Noter' }).click();
	await expect.poll(() => joue.envois('ecrire_lecon')).toEqual([{ type: 'ecrire_lecon', lecon: null, consigne: { ...NOTE, verification: { type: 'duree' }, compte: 'd' } }]);
	await expect(page.locator('.avis')).toContainText('Erreur notée');
	await expect(bouton(page, 'Actions sur ce retour')).toBeFocused();
});

test('depuis l’écran Retours, au clavier ; un refus garde la feuille et sa phrase, une phrase vide ne part pas', async ({ page }) => {
	const refus: Parameters<typeof banc>[2] = { ecrire_lecon: REFUS.disquePlein };
	const { demandes } = await banc(page, { videos: [detail('vertical', { retours: [retour('r', 7, 'Raccourcir la fin.')] }).vue], video: detail('vertical', { retours: [retour('r', 7, 'Raccourcir la fin.')] }) }, refus);
	await page.goto('/#/retours');
	await bouton(page, 'Ne plus refaire').press('Enter');
	const feuille = page.getByRole('dialog');
	const phrase = feuille.getByRole('textbox');
	await expect(phrase).toBeFocused();
	await page.setViewportSize({ width: 640, height: 800 });
	await capture(page, 'erreurs-feuille-640');
	await phrase.fill('  ');
	await feuille.getByRole('button', { name: 'Noter' }).press('Enter');
	await expect(feuille).toContainText("Écris l'erreur en une phrase.");
	expect(envois(demandes, 'ecrire_lecon')).toEqual([]);
	await phrase.fill('Raccourcir la fin.');
	await feuille.getByRole('button', { name: 'Noter' }).press('Enter');
	await expect(feuille).toContainText(REFUS.disquePlein.message);
	await expect(phrase).toHaveValue('Raccourcir la fin.');
	await page.keyboard.press('Escape');
	await expect(bouton(page, 'Ne plus refaire')).toBeFocused();
	await capture(page, 'erreurs-ecran-retours-640');
	await page.setViewportSize({ width: 1280, height: 800 });
	await capture(page, 'erreurs-ecran-retours');
});

test('la rubrique dit la phrase, l’exemple, la vérification, le compte et les retours ; l’exemple ouvre la vidéo à sa seconde', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await rubrique(page, TROIS);
	await expect(page.getByRole('navigation').getByRole('link', { name: 'Erreurs à ne plus refaire' })).toHaveAttribute('aria-current', 'page');
	await expect(ligne(page, LONGUE)).toContainText(`À regarder. ${JARDIN.nom}.`);
	await expect(ligne(page, LONGUE)).toContainText('Revenue dans 2 vidéos');
	await expect(ligne(page, 'figée')).toContainText(/Image arrêtée plus de 2,5\ss\. Toutes les vidéos\./);
	await expect(ligne(page, 'figée')).toContainText("La vidéo de l'exemple n'est plus dans Régie.");
	await expect(ligne(page, 'figée')).toContainText('Jamais revenue');
	await expect(ligne(page, 'Musique')).toContainText('Au repos');
	await capture(page, 'erreurs');
	await sansFauteGrave(page);
	await page.setViewportSize({ width: 640, height: 800 });
	await capture(page, 'erreurs-640');
	await page.getByRole('link', { name: 'Exemple : « Recette du pain », à 0:07' }).press('Enter');
	await jouer(page);
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(7.5, 1);
	expect(erreurs).toEqual([]);
});

test('ajouter, modifier, mettre au repos et reprendre, au clavier', async ({ page }) => {
	const { demandes } = await rubrique(page, []);
	await expect(page.getByRole('main')).toContainText('La liste se remplit avec « Ne plus refaire »');
	await capture(page, 'erreurs-vide');
	await bouton(page, 'Ajouter une erreur').press('Enter');
	await page.keyboard.type('Le logo est coupé');
	await page.getByRole('dialog').getByRole('button', { name: 'Noter' }).press('Enter');
	await expect(ligne(page, 'Le logo est coupé')).toBeVisible();
	await expect(bouton(page, 'Ajouter une erreur')).toBeFocused();
	const menu = async (entree: string) => { await actions(page, 'Le logo').press('Enter'); await page.getByRole('menuitem', { name: entree, exact: true }).press('Enter'); };
	await menu('Modifier');
	const feuille = page.getByRole('dialog', { name: "Modifier l'erreur" });
	await feuille.getByRole('textbox').fill('Le logo est coupé en haut');
	await feuille.getByRole('button', { name: 'Enregistrer' }).press('Enter');
	await expect(ligne(page, 'Le logo est coupé en haut')).toBeVisible();
	await expect(actions(page, 'Le logo')).toBeFocused();
	await menu('Mettre au repos');
	await expect(ligne(page, 'Le logo')).toContainText('Au repos');
	await menu('Contrôler de nouveau');
	await expect(ligne(page, 'Le logo')).toContainText('Jamais revenue');
	await expect(actions(page, 'Le logo')).toBeFocused();
	expect(envois(demandes, 'ecrire_lecon').map((une) => 'consigne' in une && [une.consigne.phrase, une.consigne.au_repos])).toEqual([['Le logo est coupé', false], ['Le logo est coupé en haut', false], ['Le logo est coupé en haut', true], ['Le logo est coupé en haut', false]]);
});

test('retirer s’annule, et le clavier passe à la voisine puis au bouton d’ajout', async ({ page }) => {
	const { demandes } = await rubrique(page, TROIS.slice(0, 2));
	const retirer = async (texte: string) => { await actions(page, texte).press('Enter'); await page.getByRole('menuitem', { name: 'Retirer' }).press('Enter'); await expect(ligne(page, texte)).toHaveCount(0); };
	await retirer(LONGUE);
	await expect(actions(page, 'figée')).toBeFocused();
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
	await retirer('figée');
	await expect(bouton(page, 'Ajouter une erreur')).toBeFocused();
	expect(envois(demandes, 'retirer_lecon')).toEqual([{ type: 'retirer_lecon', lecon: 'p' }, { type: 'retirer_lecon', lecon: 'q' }]);
});

test('mettre au repos après une annulation ne refait pas ce qu’elle a défait', async ({ page }) => {
	const { demandes, vues } = await rubrique(page, TROIS.slice(0, 1));
	await expect(ligne(page, LONGUE)).toBeVisible();
	// L'annulation est faite dans le moteur, et l'écran ne l'a pas encore relue.
	vues[0].lecon.consigne = { ...vues[0].lecon.consigne, phrase: 'La phrase rendue' };
	await actions(page, LONGUE).click();
	await page.getByRole('menuitem', { name: 'Mettre au repos' }).click();
	await expect.poll(() => envois(demandes, 'ecrire_lecon')).toMatchObject([{ consigne: { phrase: 'La phrase rendue', au_repos: true } }]);
});

test('la liste en panne se dit, et se réessaie', async ({ page }) => {
	await banc(page, {}, { lecons: REFUS.rate });
	await page.goto('/#/erreurs');
	await expect(page.getByRole('main')).toContainText(REFUS.rate.message);
	await expect(bouton(page, 'Réessayer')).toBeVisible();
});
