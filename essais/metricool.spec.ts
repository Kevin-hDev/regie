// Metricool : s'y connecter, le relire tout seul, dire à quelle vidéo correspond une publication, et ce qui arrive quand il refuse.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import { banc, BEAUCOUP, CONNECTE, IL_Y_A, INCONNUE, PREVUE, PROPOSEE, RATEE } from './metricoolDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

test.use({ timezoneId: 'Europe/Paris' });

const bouton = (page: Page, nom: string) => page.getByRole('button', { name: nom, exact: true });
const fenetre = (page: Page) => page.getByRole('dialog', { name: 'Metricool' });
const lignes = (page: Page) => fenetre(page).locator('.publications > li');
const bandeau = (page: Page) => page.locator('.bandeau');
const avis = (page: Page) => page.locator('.avis');
const combien = (demandes: Action[], type: Action['type']) => demandes.filter((une) => une.type === type).length;
const derniersChoix = (demandes: Action[]) => demandes.findLast((une) => une.type === 'relier_publications')?.choix;
const connexionEnCours: Travail = { id: 't1', genre: 'connexion_metricool', nom: '', video: null, etat: { type: 'en_cours', part: 0 } } as unknown as Travail;

test('dans l’exemple, ou sans endroit où garder la connexion, Metricool ne se montre pas', async ({ page }) => {
	await banc(page, { metricool: { ...CONNECTE, possible: false, connecte: false } });
	await expect(bouton(page, 'Aujourd’hui').or(bouton(page, "Aujourd'hui"))).toBeVisible();
	await expect(bouton(page, 'Metricool')).toHaveCount(0);
});

test('connecter depuis une page Chiffres vide, puis Régie lit et dit ce qui reste à relier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { demandes } = await banc(page, { page: 'chiffres', alire: [PROPOSEE, INCONNUE] });
	await bouton(page, 'Connecter Metricool').click();
	await expect(fenetre(page).getByText('Elle ne peut rien y publier ni y changer.')).toBeVisible();
	await expect(bouton(page, 'Copier la demande')).toBeVisible();
	await capture(page, 'metricool-connecter');
	await sansFauteGrave(page);
	await bouton(page, 'Connecter').click();
	await expect(fenetre(page).getByRole('heading', { name: 'Metricool est connecté' })).toBeVisible();
	await expect(lignes(page)).toHaveCount(1);
	await expect(avis(page)).toContainText('Metricool lu : 3 vidéos mises à jour');
	expect(combien(demandes, 'connecter_metricool')).toBe(1);
	// Lancée par la connexion : l'ouverture de la page ne la double pas.
	expect(combien(demandes, 'lire_metricool')).toBe(1);
	expect(erreurs).toEqual([]);
});

test('relier : accepter une proposition, choisir une autre vidéo, mettre le reste de côté', async ({ page }) => {
	const { demandes } = await banc(page, { metricool: { ...CONNECTE, a_relier: [INCONNUE, PROPOSEE, PREVUE], pas_parties: [RATEE], ecartees: 2 } });
	await expect(bandeau(page)).toContainText('Metricool : 1 publication à relier, 1 publication pas partie.');
	await capture(page, 'metricool-calendrier');
	await bandeau(page).getByRole('button', { name: 'Regarder' }).click();
	// Seule celle que Régie croit reconnaître demande une réponse.
	await expect(lignes(page)).toHaveCount(2);
	await expect(lignes(page).first()).toContainText('Peut-être « Trois nœuds à connaître »');
	await expect(fenetre(page).getByRole('heading', { name: '2 publications sans vidéo, dont 1 programmée' })).toBeVisible();
	await capture(page, 'metricool-repliee');
	await bouton(page, 'Voir la liste').click();
	await expect(lignes(page).nth(3)).toContainText('Publication sans texte');
	await expect(lignes(page).nth(3)).toContainText('Prévue');
	await capture(page, 'metricool-relier');
	await sansFauteGrave(page);
	await bouton(page, "C'est elle").click();
	await expect(avis(page)).toContainText('1 publication reliée');
	await expect(avis(page).getByRole('button', { name: 'Annuler' })).toBeVisible();
	expect(derniersChoix(demandes)).toEqual({ p1: 'v2' });
	await expect(lignes(page)).toHaveCount(3);
	await bouton(page, 'Choisir la vidéo').first().click();
	await page.getByRole('dialog', { name: 'Choisir la vidéo' }).getByRole('option', { name: /Une balade au lac/ }).click();
	await expect(fenetre(page)).toBeVisible();
	expect(derniersChoix(demandes)).toEqual({ p2: 'v4' });
	await expect(lignes(page)).toHaveCount(2);
	await lignes(page).filter({ hasText: 'Publication sans texte' }).getByRole('button', { name: 'Mettre de côté' }).click();
	expect(derniersChoix(demandes)).toEqual({ p3: null });
	await expect(fenetre(page).getByText('Chaque publication est reliée à sa vidéo.')).toBeVisible();
	await expect(fenetre(page).getByText('3 publications mises de côté')).toBeVisible();
	await bouton(page, 'Les revoir').click();
	await expect(lignes(page).last()).toContainText('Un matin au marché');
});

test('au clavier, la liste garde sa place et passe à la ligne suivante', async ({ page }) => {
	await banc(page, { metricool: { ...CONNECTE, a_relier: BEAUCOUP } });
	await bouton(page, 'Metricool').click();
	await bouton(page, 'Voir la liste').click();
	await bouton(page, 'Voir les 20 suivantes').click();
	const choisir = (texte: string) => lignes(page).filter({ hasText: texte }).getByRole('button', { name: 'Choisir la vidéo' });
	await choisir('numéro 30').press('Enter');
	await capture(page, 'metricool-choisir');
	await page.keyboard.press('Escape');
	await expect(lignes(page)).toHaveCount(40);
	await expect(choisir('numéro 30')).toBeFocused();
	await choisir('numéro 30').press('Enter');
	await page.getByRole('dialog', { name: 'Choisir la vidéo' }).getByRole('option', { name: /Une balade au lac/ }).click();
	await expect(choisir('numéro 30')).toHaveCount(0);
	await expect(choisir('numéro 31')).toBeFocused();
	await lignes(page).filter({ hasText: 'numéro 31' }).getByRole('button', { name: 'Mettre de côté' }).press('Enter');
	await expect(choisir('numéro 32')).toBeFocused();
});

test('deux propositions pour la même vidéo ne s’acceptent pas ensemble', async ({ page }) => {
	const autre = { ...PROPOSEE, publication: 'p9', texte: 'Le même sujet, un an plus tôt' };
	const ailleurs = [3, 4].map((rang) => ({ ...PROPOSEE, publication: `a${rang}`, texte: `Proposition ${rang}`, video: `v${rang}` }));
	const { demandes } = await banc(page, { metricool: { ...CONNECTE, a_relier: [PROPOSEE, autre, ...ailleurs] } });
	await bouton(page, 'Metricool').click();
	await bouton(page, 'Accepter les 2 propositions sans doublon').click();
	await expect(lignes(page)).toHaveCount(2);
	expect(derniersChoix(demandes)).toEqual({ a3: 'v3', a4: 'v4' });
	await expect(fenetre(page).getByRole('button', { name: /^Accepter/ })).toHaveCount(0);
	await expect(bouton(page, "C'est elle")).toHaveCount(2);
});

test('un an de publications sans vidéo ne demande rien', async ({ page }) => {
	await banc(page, { metricool: { ...CONNECTE, a_relier: BEAUCOUP } });
	await expect(bouton(page, 'Metricool')).toBeVisible();
	await expect(bandeau(page)).toHaveCount(0);
	await bouton(page, 'Metricool').click();
	await expect(fenetre(page).getByText("Tu n'as rien à faire.")).toBeVisible();
	await expect(lignes(page)).toHaveCount(0);
	await capture(page, 'metricool-sans-video');
	await bouton(page, 'Voir la liste').click();
	await expect(lignes(page)).toHaveCount(20);
	await bouton(page, 'Voir les 20 suivantes').click();
	await bouton(page, 'Voir les 5 suivantes').click();
	await expect(lignes(page)).toHaveCount(45);
	await bouton(page, 'Replier').click();
	await expect(lignes(page)).toHaveCount(0);
});

test('Régie lit à son ouverture puis chaque heure, sur n’importe quelle page et sans rien annoncer', async ({ page }) => {
	await page.clock.install();
	const { demandes } = await banc(page, { page: 'accueil', metricool: CONNECTE });
	const lectures = () => combien(demandes, 'lire_metricool');
	await expect.poll(lectures).toBe(1);
	await page.clock.fastForward('58:00');
	await page.goto('/#/chiffres');
	await expect(bouton(page, 'Metricool')).toBeVisible();
	expect(lectures()).toBe(1);
	await page.clock.fastForward('04:00');
	await expect.poll(lectures).toBe(2);
	await expect(page.locator('.avis')).toHaveCount(0);
});

test('sans internet, Régie attend qu’il revienne au lieu de se plaindre', async ({ page, context }) => {
	await page.clock.install();
	const { demandes } = await banc(page, { metricool: CONNECTE });
	const lectures = () => combien(demandes, 'lire_metricool');
	await expect.poll(lectures).toBe(1);
	await context.setOffline(true);
	await page.clock.fastForward('02:00:00');
	await expect(bouton(page, 'Metricool')).toBeVisible();
	expect(lectures()).toBe(1);
	await context.setOffline(false);
	await page.clock.fastForward('02:00');
	await expect.poll(lectures).toBe(2);
});

test('une connexion refusée par Metricool se dit et se refait, sans relire en boucle', async ({ page }) => {
	const message = 'Ta connexion à Metricool est terminée. Connecte Metricool à nouveau.';
	await page.clock.install();
	const { demandes } = await banc(page, { metricool: { ...CONNECTE, lu_le: IL_Y_A(30) }, refus: { lire_metricool: { code: 'demande_invalide', message, reessayable: false } } });
	await expect(bandeau(page)).toContainText(message);
	await bandeau(page).getByRole('button', { name: 'Regarder' }).click();
	await expect(fenetre(page).getByRole('alert')).toContainText(message);
	await expect(fenetre(page).getByRole('heading', { name: "Metricool n'est plus connecté" })).toBeVisible();
	await expect(bouton(page, 'Connecter à nouveau')).toBeVisible();
	await capture(page, 'metricool-terminee');
	await page.clock.fastForward('03:00:00');
	await expect(bouton(page, 'Connecter à nouveau')).toBeVisible();
	expect(combien(demandes, 'lire_metricool')).toBe(1);
});

test('pendant que le navigateur attend, renoncer arrête la connexion', async ({ page }) => {
	const { demandes } = await banc(page, { travaux: [connexionEnCours] });
	await bouton(page, 'Metricool').click();
	await expect(fenetre(page).getByRole('status')).toContainText('Accepte la connexion dans ton navigateur');
	await expect(bouton(page, 'Connecter')).toHaveCount(0);
	await fenetre(page).getByRole('button', { name: 'Renoncer' }).click();
	await expect.poll(() => demandes.find((une) => une.type === 'arreter_travail')).toEqual({ type: 'arreter_travail', travail: 't1' });
});

test('déconnecter garde ce qui est noté et le dit', async ({ page }) => {
	await banc(page, { metricool: CONNECTE });
	await bouton(page, 'Metricool').click();
	await bouton(page, 'Déconnecter').click();
	await expect(avis(page)).toContainText('Ce qui est noté dans tes vidéos y reste.');
	await expect(bouton(page, 'Connecter')).toBeVisible();
});

test('dans une petite fenêtre, tout reste lisible et rien ne déborde', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	await banc(page, { metricool: { ...CONNECTE, a_relier: [PROPOSEE, INCONNUE] } });
	await bouton(page, 'Metricool').click();
	await capture(page, 'metricool-petite');
	expect(await fenetre(page).evaluate((un) => un.scrollWidth <= un.clientWidth)).toBe(true);
});
