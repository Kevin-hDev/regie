// Retirer des sons de « Dans tes dossiers » : depuis la fiche, au clavier, un sous-dossier entier, puis les remettre.
import { expect, test, type Page } from './page.ts';
import { demandes, ouvrirRayon, rayonDe } from './bibliothequeDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { dossiers, section, son, trouves } from './sonsDonnees.ts';

const SERRE = () => ['Arrosoir', 'Brouette', 'Cisaille'].map((titre) => son(titre, 'musique', { chemin: `Serre/${titre}.wav`, dossier: 'Sons de jardin / Serre' }));
const volet = (page: Page) => page.getByRole('complementary');
const titre = (page: Page) => volet(page).getByRole('heading', { level: 2 });

/** Le moteur annonce ce qui a changé : le banc joué le fait à sa place, une fois le geste reçu. */
async function annonce(joue: Awaited<ReturnType<typeof ouvrirRayon>>, geste: 'retirer_sons_trouves' | 'rendre_sons_trouves', rang = 1) {
	await expect.poll(() => demandes(joue, geste).length).toBe(rang);
	await joue.annoncer({ type: 'bibliotheque' });
}

async function ouvrir(page: Page) {
	const sons = [...SERRE(), son('Pluie'), son('Râteau')];
	const joue = await ouvrirRayon(page, { elements: rayonDe('musique', 2), reponses: dossiers(sons, rayonDe('musique', 2)).reponses });
	await expect(trouves(page)).toHaveCount(5);
	return joue;
}

test('la fiche retire un son, le suivant est choisi, et le bas de liste le remet', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await ouvrir(page);
	await trouves(page).first().getByText('Arrosoir').click();
	await expect(titre(page)).toHaveText('Arrosoir');
	await expect(volet(page).getByRole('button', { name: 'Retirer tout le dossier « Serre »' })).toBeVisible();
	await capture(page, 'sons-fiche');
	await sansFauteGrave(page);
	await volet(page).getByRole('button', { name: 'Retirer de la liste' }).click();
	await annonce(joue, 'retirer_sons_trouves');
	await expect(trouves(page)).toHaveCount(4);
	await expect(titre(page)).toHaveText('Brouette');
	await expect(page.locator('.avis')).toContainText('Son retiré de la liste.');
	await expect(section(page)).toContainText('1 son retiré · Remettre');
	expect(demandes(joue, 'retirer_sons_trouves').map(({ sons }) => sons)).toEqual([[{ source: 's', chemin: 'Serre/Arrosoir.wav' }]]);
	await section(page).getByRole('button', { name: 'Remettre les sons retirés de « Sons de jardin »' }).click();
	await annonce(joue, 'rendre_sons_trouves');
	await expect(trouves(page)).toHaveCount(5);
	await expect(section(page)).not.toContainText('retiré');
	expect(erreurs).toEqual([]);
});

test('Suppr retire à la suite sans toucher à la bibliothèque ; l’annulation est proposée', async ({ page }) => {
	const joue = await ouvrir(page);
	await trouves(page).first().getByText('Arrosoir').click();
	await section(page).locator('button[aria-current]').focus();
	await page.keyboard.press('Delete');
	await annonce(joue, 'retirer_sons_trouves');
	await expect(trouves(page)).toHaveCount(4);
	await expect(section(page).locator('button[aria-current]')).toBeFocused();
	await page.keyboard.press('Backspace');
	await annonce(joue, 'retirer_sons_trouves', 2);
	await expect(trouves(page)).toHaveCount(3);
	await expect(page.locator('.avis').getByRole('button', { name: 'Annuler' })).toBeVisible();
	expect(demandes(joue, 'retirer_elements')).toEqual([]);
});

test('tout un sous-dossier d’un coup ; la liste vide de sons garde de quoi les remettre', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: rayonDe('musique', 2), reponses: dossiers(SERRE(), rayonDe('musique', 2)).reponses });
	await trouves(page).first().getByText('Arrosoir').click();
	await volet(page).getByRole('button', { name: 'Retirer tout le dossier « Serre »' }).click();
	await annonce(joue, 'retirer_sons_trouves');
	await expect(trouves(page)).toHaveCount(0);
	await expect(section(page)).toContainText('3 sons retirés');
	await capture(page, 'sons-retires');
	await sansFauteGrave(page);
	expect(demandes(joue, 'retirer_sons_trouves').map(({ sons }) => sons)).toEqual([[{ source: 's', chemin: 'Serre' }]]);
});
