// Poser la musique : ce que l'écran dit pendant, après un arrêt, un échec, un changement, et ce qu'il sait dire avant.
import { expect, test, type Page } from '@playwright/test';
import type { EtatTravail } from '../ecrans/plateforme/contrat/EtatTravail.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { retenir } from './bancJoue.ts';
import { BIBLIOTHEQUE, montage, morceau, partie, piste } from './montageDonnees.ts';
import { REFUS, credit } from './motsDuMoteur.ts';
import { sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, jouer } from './videoDonnees.ts';

const pied = (page: Page) => page.locator('.pied-musique');
const poser = (page: Page) => pied(page).getByRole('button', { name: /^Poser/ });
const travail = (etat: EtatTravail, id = 't1'): Travail => ({ id, genre: 'poser_musique', video: 'v1', etat });
const MATIN = credit('Matin clair', 'Alba Fictive', 'https://exemple.test/matin');
const DEUX = () => [piste('p1', partie('a', 'matin', 0, { duree_s: 12 }))];

/** Une vidéo dont la pose se lance ; `suivre` joue ses nouvelles, comme le moteur. */
async function enPose(page: Page, pistes = DEUX()) {
	const joue = await montage(page, { pistes, reponses: { poser_musique: travail({ type: 'en_attente' }), arreter_travail: null } });
	await jouer(page);
	return { ...joue, suivre: (etat: EtatTravail, id?: string) => joue.annoncer({ type: 'travail', travail: travail(etat, id) }) };
}

test('la pose attend, avance, puis finit ; un double-clic n’en lance qu’une', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { suivre, envois, etat, dire } = await enPose(page);
	await expect(pied(page)).toContainText('Pas encore posée sur la vidéo.');
	await poser(page).dblclick();
	await expect(pied(page)).toContainText('La pose attend son tour…');
	await expect(poser(page)).toHaveCount(0);
	await suivre({ type: 'en_cours', part: 0.42 });
	await expect(pied(page)).toContainText('Pose de la musique : 42 %');
	await expect(page.getByRole('progressbar')).toHaveAttribute('value', '0.42');
	await sansFauteGrave(page);
	etat.musique.pose = 'a_jour';
	await suivre({ type: 'fini', adresse: null });
	await dire();
	await expect(page.locator('.avis')).toContainText('Musique posée');
	await expect(pied(page)).toContainText('La version finale a cette musique.');
	await expect(bouton(page, 'Poser à nouveau : la version finale a déjà cette musique')).toHaveAttribute('aria-disabled', 'true');
	expect(envois('poser_musique')).toEqual([{ type: 'poser_musique', video: 'v1' }]);

	// Un geste de plus, et la version finale n'a plus cette musique.
	await morceau(page, 'a').focus();
	await page.keyboard.press('Delete');
	await page.locator('.avis').getByRole('button', { name: 'Annuler' }).waitFor();
	etat.fiche.musique.pistes = DEUX();
	await dire();
	await expect(pied(page)).toContainText('La musique a changé depuis la version finale.');
	await expect(poser(page)).toBeEnabled();
	expect(erreurs).toEqual([]);
});

test('arrêtée ou ratée, elle le dit et se relance', async ({ page }) => {
	const { suivre, envois } = await enPose(page);
	await poser(page).click();
	await suivre({ type: 'en_cours', part: 0.1 });
	await bouton(page, 'Arrêter').click();
	await expect.poll(() => envois('arreter_travail')).toEqual([{ type: 'arreter_travail', travail: 't1' }]);
	await suivre({ type: 'arrete' });
	await expect(pied(page)).toContainText("La pose a été arrêtée. Rien n'a changé.");
	await poser(page).click();
	await suivre({ type: 'echec', message: REFUS.disquePlein.message });
	await expect(pied(page)).toContainText(REFUS.disquePlein.message);
	await expect(poser(page)).toBeEnabled();
	expect(envois('poser_musique')).toHaveLength(2);
});

test('refusée avant de partir : la raison du moteur, et de quoi recommencer', async ({ page }) => {
	const refus = { poser_musique: REFUS.dejaPosee };
	await montage(page, { pistes: DEUX(), refus });
	await jouer(page);
	await poser(page).click();
	await expect(pied(page)).toContainText(REFUS.dejaPosee.message);
	await expect(poser(page)).toBeEnabled();
});

test('elle part après les gestes en route, jamais avant', async ({ page }) => {
	const { demandes } = await enPose(page);
	const lacher = await retenir(page, 'changer_musique');
	await morceau(page, 'a').focus();
	await page.keyboard.press('Enter');
	await page.keyboard.press('ArrowRight');
	await poser(page).click();
	await page.waitForTimeout(300);
	expect(demandes.filter(({ type }) => type === 'poser_musique')).toHaveLength(0);
	lacher();
	await expect.poll(() => demandes.map(({ type }) => type).filter((type) => type.endsWith('_musique'))).toEqual(['changer_musique', 'poser_musique']);
});

test('pendant qu’un geste part, le volet ne dit plus que la version finale a cette musique', async ({ page }) => {
	const { envois } = await montage(page, { pistes: [...DEUX(), piste('p2', partie('b', 'pluie', 5))], regler: (vu) => { vu.musique.pose = 'a_jour'; } });
	await jouer(page);
	await expect(pied(page)).toContainText('La version finale a cette musique.');
	const lacher = await retenir(page, 'changer_musique');
	await morceau(page, 'b').focus();
	await page.keyboard.press('Delete');
	await expect(pied(page)).toContainText('La musique a changé depuis la version finale.');
	await expect(poser(page)).toBeEnabled();
	expect(envois('changer_musique')).toEqual([]);
	lacher();
	await expect.poll(() => envois('changer_musique').length).toBe(1);
	await page.waitForTimeout(300);
	await expect(pied(page)).toContainText('La musique a changé depuis la version finale.');
});

test('avant de poser : ce qu’il faut savoir, un morceau manquant nommé, un fichier perdu', async ({ page }) => {
	const pistes = [piste('p1', partie('a', 'matin', 0, { duree_s: 4 })), piste('p2', partie('b', 'perdu', 5, { duree_s: 5 }), partie('c', 'pluie', 20, { duree_s: 3 }))];
	let elements = BIBLIOTHEQUE;
	const { envois, etat } = await montage(page, { pistes, reponses: { bibliotheque: () => elements }, regler: (vu) => { vu.musique.pose = 'perdue'; vu.musique.credits = [MATIN]; } });
	await jouer(page);
	await expect(pied(page)).toContainText("Le fichier de la version finale n'est plus là. Pose la musique à nouveau.");
	const empeche = bouton(page, 'Poser à nouveau : un morceau manque');
	await expect(empeche).toHaveAttribute('aria-disabled', 'true');
	await empeche.click({ force: true });
	expect(envois('poser_musique')).toEqual([]);
	await pied(page).locator('.vers-savoir').click();
	const dit = page.locator('.alertes');
	await expect(dit).toContainText("« Vent du soir » : le fichier n'est plus dans le dossier de Régie.");
	await expect(dit).toContainText("« Pluie fine » : la licence notée interdit l'usage commercial.");
	await expect(dit).toContainText('Un morceau commence après la fin de la vidéo');
	await expect(page.locator('.volet')).toContainText(MATIN);
	await expect(page.locator('.volet')).not.toContainText('tu as le droit');
	await sansFauteGrave(page);
	await dit.locator('li', { hasText: 'Vent du soir' }).getByRole('button', { name: 'Le choisir' }).click();
	await expect(page.getByRole('heading', { name: 'Vent du soir' })).toBeVisible();

	// Retiré de la bibliothèque : il ne se nomme plus, et empêche toujours de poser.
	elements = BIBLIOTHEQUE.filter(({ id }) => id !== 'perdu');
	etat.musique.morceaux = etat.musique.morceaux.filter(({ id }) => id !== 'perdu');
	etat.musique.retires = ['perdu'];
	await page.reload();
	await jouer(page);
	await expect(empeche).toHaveAttribute('aria-disabled', 'true');
	await expect(pied(page)).toContainText("Un morceau n'est plus dans la bibliothèque. Remplace-le, ou retire-le.");
	await morceau(page, 'b').click();
	await expect(page.getByRole('heading', { name: 'Morceau introuvable' })).toBeVisible();
});
