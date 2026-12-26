// L'écran des idées et des accroches : noter, filtrer, modifier, retirer, rattacher, et en faire une vidéo.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { retenir } from './bancJoue.ts';
import { banc } from './ideesDonnees.ts';
import { REFUS } from './motsDuMoteur.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton, type Banc } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const envoyees = ({ demandes }: Banc, type: string) => demandes.filter((une) => une.type === type);
const liste = (page: Page, nom = 'Idées') => page.getByRole('list', { name: nom, exact: true });
const lignes = (page: Page, nom = 'Idées') => liste(page, nom).getByRole('listitem');
const fenetre = (page: Page) => page.getByRole('dialog');
const saisie = (page: Page, nom: string) => fenetre(page).getByRole('textbox', { name: new RegExp(`^${nom}`) });
const actions = (page: Page, phrase: string): Locator => page.getByRole('button', { name: `Actions : ${phrase}`, exact: true });
const choisir = async (page: Page, phrase: string, entree: string) => {
	await actions(page, phrase).click();
	await page.getByRole('menuitem', { name: entree, exact: true }).click();
};
const dansLAvis = (page: Page) => page.locator('.avis');

test('la liste : la plus récente d’abord, les étiquettes, les vidéos nées et leurs vues', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await expect(lignes(page)).toHaveCount(4);
	await expect(lignes(page).first()).toContainText('Réparer une chaise en dix minutes');
	await expect(lignes(page).first()).toContainText('Atelier · Bois');
	await expect(lignes(page).nth(1).getByRole('link', { name: 'Ranger son atelier' })).toHaveAttribute('href', '#/video/v3');
	await expect(lignes(page).nth(1)).toContainText('12 400 vues sur TikTok · 950 vues sur Instagram');
	await expect(page.getByRole('radio', { name: 'Accroches 3' })).toBeVisible();
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('ajouter une idée : la phrase est exigée, puis la demande part avec ses étiquettes', async ({ page }) => {
	const joue = await banc(page);
	await bouton(page, 'Ajouter une idée').click();
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toContainText('Écris au moins une phrase.');
	await saisie(page, 'En une phrase').fill('Filmer le four qui chauffe');
	await saisie(page, 'Lien').fill('exemple.test');
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toContainText('Ce lien ne commence pas par https://');
	expect(envoyees(joue, 'ecrire_idee')).toEqual([]);
	await saisie(page, 'Notes').fill('Au petit matin.');
	await saisie(page, 'Étiquettes').fill(' Cuisine, cuisine ,, Four ');
	await saisie(page, 'Lien').fill('https://exemple.test/four');
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toHaveCount(0);
	expect(envoyees(joue, 'ecrire_idee')).toEqual([{ type: 'ecrire_idee', idee: null, note: { genre: 'idee', phrase: 'Filmer le four qui chauffe', notes: 'Au petit matin.', etiquettes: ['Cuisine', 'Four'], lien: 'https://exemple.test/four' } }]);
	await expect(lignes(page).first()).toContainText('Filmer le four qui chauffe');
	await expect(dansLAvis(page)).toContainText('Idée notée.');
});

test('une nouvelle note choisit son genre ; un refus du moteur se dit et ne perd rien', async ({ page }) => {
	const joue = await banc(page, { refus: { ecrire_idee: REFUS.disquePlein } });
	await bouton(page, 'Ajouter une idée').click();
	await fenetre(page).getByRole('radio', { name: 'Une accroche' }).click();
	await expect(fenetre(page).getByRole('heading', { name: 'Nouvelle accroche' })).toBeVisible();
	await saisie(page, 'En une phrase').fill('Tu n’as jamais essayé ça ?');
	await page.keyboard.press('Enter');
	await expect(fenetre(page)).toContainText(REFUS.disquePlein.message);
	await expect(saisie(page, 'En une phrase')).toHaveValue('Tu n’as jamais essayé ça ?');
	expect(envoyees(joue, 'ecrire_idee')).toMatchObject([{ note: { genre: 'accroche' } }]);
});

test('les accroches ont leur adresse, qui revient avec « retour » ; le filtre par étiquette repart de zéro', async ({ page }) => {
	await banc(page);
	await page.getByRole('button', { name: 'Étiquette : Toutes les étiquettes' }).click();
	await page.getByRole('menuitemradio', { name: 'Bois' }).click();
	await expect(lignes(page)).toHaveCount(1);
	await page.getByRole('radio', { name: 'Accroches 3' }).click();
	await expect(page).toHaveURL(/#\/idees\?genre=accroche$/);
	await expect(lignes(page, 'Accroches')).toHaveCount(3);
	await page.getByRole('link', { name: 'Calendrier' }).click();
	await expect(page.getByRole('heading', { name: 'Juin 2026' })).toBeVisible();
	await page.goBack();
	await expect(lignes(page, 'Accroches')).toHaveCount(3);
	await page.getByRole('radio', { name: 'Idées 4' }).click();
	await expect(lignes(page)).toHaveCount(4);
});

test('modifier, ouvrir le lien, puis retirer et annuler', async ({ page }) => {
	const joue = await banc(page);
	await choisir(page, 'Réparer une chaise en dix minutes', 'Modifier');
	await expect(fenetre(page).getByRole('radio')).toHaveCount(0);
	await expect(saisie(page, 'Étiquettes')).toHaveValue('Atelier, Bois');
	await saisie(page, 'En une phrase').fill('Réparer une chaise en cinq minutes');
	await bouton(page, 'Enregistrer').click();
	await expect(dansLAvis(page)).toContainText('Idée modifiée.');
	expect(envoyees(joue, 'ecrire_idee')).toMatchObject([{ idee: 'i1', note: { phrase: 'Réparer une chaise en cinq minutes' } }]);
	const gestes: unknown[] = [];
	await page.route('**/geste', (route) => { gestes.push(route.request().postDataJSON()); return route.fulfill({ body: '' }); });
	await choisir(page, 'Réparer une chaise en cinq minutes', 'Ouvrir le lien (exemple.test)');
	await expect.poll(() => gestes).toEqual([{ geste: 'ouvrir_lien', adresse: 'https://exemple.test/chaise' }]);
	await actions(page, 'Ranger un atelier minuscule').click();
	await expect(page.getByRole('menuitem', { name: 'Ouvrir le lien' })).toHaveCount(0);
	await page.getByRole('menuitem', { name: 'Retirer' }).click();
	await expect(lignes(page)).toHaveCount(3);
	expect(envoyees(joue, 'retirer_idees')).toEqual([{ type: 'retirer_idees', idees: ['i3'] }]);
	await expect(dansLAvis(page)).toContainText('Idée retirée.');
	await dansLAvis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => envoyees(joue, 'annuler')).toHaveLength(1);
});

test('en faire une vidéo avec une accroche : on arrive sur son script', async ({ page }) => {
	const joue = await banc(page);
	await choisir(page, 'Réparer une chaise en dix minutes', 'En faire une vidéo');
	await expect(saisie(page, 'Titre de la vidéo')).toHaveValue('Réparer une chaise en dix minutes');
	await expect(fenetre(page)).not.toContainText('ton accroche');
	// Une seule liste d'étapes et un seul rangement possible hors atelier : la liste ne se choisit pas.
	await expect(fenetre(page)).not.toContainText("Liste d'étapes");
	await fenetre(page).getByRole('button', { name: 'Accroche : Aucune' }).click();
	await page.getByRole('menuitemradio', { name: /^Tu jettes encore/ }).click();
	await expect(fenetre(page)).toContainText(/une place pour chaque chose.*Le script commence par ton accroche\./);
	await fenetre(page).getByRole('button', { name: /^Ranger dans/ }).click();
	await page.getByRole('menuitemradio', { name: 'Vidéos' }).click();
	await expect(fenetre(page)).toContainText('une place pour chaque chose');
	await fenetre(page).getByRole('switch', { name: 'Avec les six sous-dossiers de Régie' }).click();
	await expect(fenetre(page)).toContainText(/avec un fichier pour ton script\. Le script commence par ton accroche\./);
	await expect(fenetre(page)).not.toContainText('une place pour chaque chose');
	await capture(page, 'nouvelle-dossier-a-soi');
	await saisie(page, 'Titre de la vidéo').fill('');
	await bouton(page, 'Créer la vidéo').click();
	await expect(fenetre(page)).toContainText('Donne un titre à la vidéo.');
	await saisie(page, 'Titre de la vidéo').fill('La chaise réparée');
	await bouton(page, 'Créer la vidéo').click();
	await expect(page).toHaveURL(/#\/video\/neuve\?onglet=script$/);
	await expect(dansLAvis(page)).toContainText('Vidéo créée.');
	expect(envoyees(joue, 'creer_video')).toEqual([{ type: 'creer_video', titre: 'La chaise réparée', liste: 'l', idee: 'i1', accroche: 'a1', source: 's', lieu: null, places: false }]);
});

test('dans un autre dossier : le sien, avec les places de Régie, et ce qu’il en suivra', async ({ page }) => {
	const joue = await banc(page);
	await page.route('**/choisir', (route) => route.fulfill({ json: '/Projets/Chaîne cuisine' }));
	await choisir(page, 'Réparer une chaise en dix minutes', 'En faire une vidéo');
	await expect(fenetre(page).getByRole('switch')).toHaveCount(0);
	await fenetre(page).getByRole('button', { name: /^Ranger dans/ }).click();
	await page.getByRole('menuitemradio', { name: 'Un autre dossier…' }).click();
	await expect(fenetre(page).getByRole('button', { name: 'Ranger dans : Chaîne cuisine' })).toBeVisible();
	await expect(fenetre(page)).toContainText('chacun de ses sous-dossiers devient une vidéo');
	await capture(page, 'nouvelle-autre-dossier');
	await sansFauteGrave(page);
	await bouton(page, 'Créer la vidéo').click();
	await expect.poll(() => envoyees(joue, 'creer_video')).toMatchObject([{ source: null, lieu: '/Projets/Chaîne cuisine', places: true }]);
});

test('en faire une vidéo depuis une accroche : pas d’accroche à choisir', async ({ page }) => {
	const joue = await banc(page, { adresse: 'idees?genre=accroche' });
	await choisir(page, 'Personne ne regarde ce coin de ta cuisine', 'En faire une vidéo');
	await expect(fenetre(page).getByRole('button', { name: /^Accroche/ })).toHaveCount(0);
	await bouton(page, 'Créer la vidéo').click();
	await expect.poll(() => envoyees(joue, 'creer_video')).toMatchObject([{ idee: null, accroche: 'a3', source: null, lieu: null, places: true }]);
});

test('rattacher garde l’accroche déjà posée ; détacher ne retire que l’idée', async ({ page }) => {
	const joue = await banc(page);
	await choisir(page, 'Ranger un atelier minuscule', 'Rattacher à une vidéo');
	await fenetre(page).getByRole('textbox').fill('ranger son');
	await fenetre(page).getByRole('option', { name: /^Ranger son atelier Finition/ }).click();
	await expect(dansLAvis(page)).toContainText("Vidéo rattachée à cette idée. Elle venait d'une autre, qui n'y est plus rattachée.");
	expect(envoyees(joue, 'rattacher')).toEqual([{ type: 'rattacher', video: 'v3', idee: 'i3', accroche: 'a1' }]);
	await expect(lignes(page).nth(2).getByRole('link', { name: 'Ranger son atelier' })).toBeVisible();
	await actions(page, 'Ranger un atelier minuscule').click();
	await page.getByRole('group', { name: "Détacher d'une vidéo" }).getByRole('menuitem', { name: 'Ranger son atelier' }).click();
	await expect(dansLAvis(page)).toContainText('Vidéo détachée.');
	await expect.poll(() => envoyees(joue, 'rattacher').at(-1)).toEqual({ type: 'rattacher', video: 'v3', idee: null, accroche: 'a1' });
});

test('tout au clavier : ajouter, puis retirer, le clavier passe au voisin', async ({ page }) => {
	const joue = await banc(page);
	await expect(lignes(page)).toHaveCount(4);
	await auClavier(page, 'Ajouter une idée');
	await expect(saisie(page, 'En une phrase')).toBeFocused();
	await page.keyboard.type('Au clavier');
	await page.keyboard.press('Enter');
	await expect(lignes(page)).toHaveCount(5);
	await actions(page, 'Au clavier').focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('menuitem', { name: 'En faire une vidéo' })).toBeFocused();
	await page.keyboard.press('End');
	await page.keyboard.press('Enter');
	await expect(lignes(page)).toHaveCount(4);
	await expect(actions(page, 'Réparer une chaise en dix minutes')).toBeFocused();
	expect(envoyees(joue, 'retirer_idees')).toHaveLength(1);
});

test('en cours, en panne, puis vide', async ({ page }) => {
	await banc(page);
	const lacher = await retenir(page, 'idees');
	await page.reload();
	await expect(page.getByRole('main')).toContainText('Lecture');
	lacher();
	await expect(lignes(page)).toHaveCount(4);
});

test('la panne se dit, avec de quoi réessayer', async ({ page }) => {
	await banc(page, { refus: { idees: REFUS.disquePlein } });
	await expect(page.getByRole('main')).toContainText(REFUS.disquePlein.message);
	await expect(bouton(page, 'Réessayer')).toBeVisible();
});

test('rien de noté, rien avec l’étiquette', async ({ page }) => {
	await banc(page, { idees: [] });
	await expect(page.getByRole('main')).toContainText('Aucune idée notée. Note ici ce qui te vient');
	await page.getByRole('radio', { name: /Accroches/ }).click();
	await expect(page.getByRole('main')).toContainText('Aucune accroche notée.');
	await expect(page.getByRole('button', { name: /^Étiquette/ })).toHaveCount(0);
	await capture(page, 'idees-vide');
});

test('rattacher une vidéo qui n’avait pas d’idée : rien d’autre à dire', async ({ page }) => {
	await banc(page);
	await choisir(page, 'Ranger un atelier minuscule', 'Rattacher à une vidéo');
	await fenetre(page).getByRole('textbox').fill('pain');
	await fenetre(page).getByRole('option', { name: 'Le pain sans pétrir Finition' }).click();
	await expect(dansLAvis(page)).toContainText('Vidéo rattachée à cette idée.');
	await expect(dansLAvis(page)).not.toContainText('Elle venait');
});

test('fermer sans noter garde la saisie ; Renoncer et Noter la laissent partir', async ({ page }) => {
	await banc(page);
	await bouton(page, 'Ajouter une idée').click();
	await saisie(page, 'En une phrase').fill('Une idée longue à écrire');
	await saisie(page, 'Notes').fill('Avec ses détails.');
	await page.mouse.click(5, 5);
	await expect(fenetre(page)).toHaveCount(0);
	await page.reload();
	await bouton(page, 'Ajouter une idée').click();
	await expect(saisie(page, 'En une phrase')).toHaveValue('Une idée longue à écrire');
	await expect(saisie(page, 'Notes')).toHaveValue('Avec ses détails.');
	await page.keyboard.press('Escape');
	// Celle qu'on modifie a sa propre saisie.
	await choisir(page, 'Ranger un atelier minuscule', 'Modifier');
	await expect(saisie(page, 'En une phrase')).toHaveValue('Ranger un atelier minuscule');
	await saisie(page, 'Notes').fill('Sous les combles.');
	await bouton(page, 'Fermer').click();
	await choisir(page, 'Ranger un atelier minuscule', 'Modifier');
	await expect(saisie(page, 'Notes')).toHaveValue('Sous les combles.');
	await bouton(page, 'Renoncer').click();
	await choisir(page, 'Ranger un atelier minuscule', 'Modifier');
	await expect(saisie(page, 'Notes')).toHaveValue('');
	await bouton(page, 'Renoncer').click();
	await bouton(page, 'Ajouter une idée').click();
	await bouton(page, 'Noter').click();
	await expect(dansLAvis(page)).toContainText('Idée notée.');
	await bouton(page, 'Ajouter une idée').click();
	await expect(saisie(page, 'En une phrase')).toHaveValue('');
});

test('trop d’étiquettes : Régie le dit au lieu d’en perdre', async ({ page }) => {
	const joue = await banc(page);
	await bouton(page, 'Ajouter une idée').click();
	await saisie(page, 'En une phrase').fill('Une idée');
	await saisie(page, 'Étiquettes').fill(Array.from({ length: 21 }, (_, rang) => `e${rang}`).join(', '));
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toContainText('20 étiquettes au plus, de 40 caractères chacune.');
	expect(envoyees(joue, 'ecrire_idee')).toEqual([]);
});
