// Où naissent les nouvelles vidéos : dit et changé dans les réglages, redit avant de créer.
import { fr } from '../ecrans/textes/francais.ts';
import { SERA_SUIVI } from '../ecrans/textes/idees.ts';
import { expect, test, type Page } from './page.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { atelier } from './donneesEcrans.ts';
import { banc as bancIdees } from './ideesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const projet = (id: string, nom: string, montre = 'Vidéos de Régie', choisi = false) => ({ id, nom, decoupe: 'dossier' as const, lieu: `/Projets/${nom}`, presente: true, videos: 3, usage: 'videos' as const, sons: 0, nouvelles: { montre, choisi } });
const SOURCES = [
	projet('s', 'Chaîne jardin'), projet('t', 'Chaîne cuisine', 'Montages', true),
	{ ...projet('u', 'Sons de jardin'), usage: 'sons' as const, videos: 0, sons: 12 },
];

async function ouvrir(page: Page) {
	const demandes = await bancJoue(page, { demarrage: demarrage(atelier({ sources: SOURCES })), videos: [], travaux: [], choisir_dossier_des_nouvelles: { action: null } });
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Projets/Chaîne jardin/Montages' }));
	await page.goto('/#/reglages/dossiers');
	return demandes;
}

test('réglages : chaque projet dit où vont ses nouvelles vidéos, se change et se remet', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const demandes = await ouvrir(page);
	const ligne = (nom: string) => page.getByRole('region', { name: 'Mes dossiers' }).getByRole('listitem').filter({ hasText: `/Projets/${nom}` });
	await expect(ligne('Chaîne jardin')).toContainText('Nouvelles vidéos dans : Vidéos de Régie');
	await expect(ligne('Chaîne cuisine')).toContainText('Nouvelles vidéos dans : Montages');
	await expect(ligne('Sons de jardin')).not.toContainText('Nouvelles vidéos');
	await expect(ligne('Chaîne jardin').getByRole('button', { name: /^Remettre/ })).toHaveCount(0);
	await expect(page.getByText('Nouvelles vidéos sans projet dans : Mes vidéos')).toBeVisible();
	await capture(page, 'rangement-reglages');
	await sansFauteGrave(page);
	await ligne('Chaîne jardin').getByRole('button', { name: 'Changer le dossier des nouvelles vidéos de Chaîne jardin' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'choisir_dossier_des_nouvelles', source: 's', lieu: '/Projets/Chaîne jardin/Montages' });
	await ligne('Chaîne cuisine').getByRole('button', { name: 'Remettre le dossier d’origine pour les vidéos de Chaîne cuisine' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'choisir_dossier_des_nouvelles', source: 't', lieu: null });
	await page.getByRole('button', { name: 'Changer le dossier des nouvelles vidéos sans projet' }).click();
	await expect.poll(() => demandes.at(-1)).toEqual({ type: 'choisir_dossier_des_nouvelles', source: null, lieu: '/Projets/Chaîne jardin/Montages' });
	expect(erreurs).toEqual([]);
});

test('nouvelle vidéo : la feuille dit dans quel dossier elle sera rangée', async ({ page }) => {
	await bancIdees(page);
	await page.getByRole('button', { name: 'Actions : Réparer une chaise en dix minutes', exact: true }).click();
	await page.getByRole('menuitem', { name: 'En faire une vidéo', exact: true }).click();
	const feuille = page.getByRole('dialog');
	await expect(feuille).toContainText('La vidéo sera rangée dans « Mes vidéos ».');
	await feuille.getByRole('button', { name: /^Ranger dans/ }).click();
	await page.getByRole('menuitemradio', { name: 'Vidéos' }).click();
	await expect(feuille).toContainText('La vidéo sera rangée dans « Vidéos de Régie ».');
	await capture(page, 'rangement-nouvelle');
	await sansFauteGrave(page);
});

test('nouvelle vidéo : un dossier choisi sans projet, ailleurs, se lit dans le menu et garde l’interrupteur', async ({ page }) => {
	await bancJoue(page, { demarrage: demarrage(atelier({ sources: [], sans_projet: { montre: '/Ailleurs/Semis', choisi: true } })), videos: [], travaux: [] });
	await page.goto('/#/videos');
	await page.getByRole('button', { name: 'Nouvelle vidéo' }).first().click();
	const feuille = page.getByRole('dialog');
	await expect(feuille.getByRole('button', { name: /^Ranger dans/ })).toContainText('Semis');
	await expect(feuille.getByRole('switch')).toBeVisible();
	await expect(feuille).toContainText('La vidéo sera rangée dans « Semis ».');
	await expect(feuille).toContainText(fr(SERA_SUIVI));
});
