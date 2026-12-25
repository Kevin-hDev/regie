// Ajouter à la bibliothèque : par le bouton, par un dépôt, et ce que l'accueil en rappelle.
import { expect, test, type Page } from '@playwright/test';
import type { AjoutElements } from '../ecrans/plateforme/contrat/AjoutElements.ts';
import { retenir } from './bancJoue.ts';
import { demander, demandes, element, ouvrirRayon, rayonDe } from './bibliothequeDonnees.ts';
import { annonces } from './donneesEcrans.ts';
import { capture, sansFauteGrave } from './regard.ts';
import { bouton } from './videoDonnees.ts';

const avis = (page: Page) => page.locator('.avis');
const choisie = (page: Page) => page.locator('[role=option][aria-selected=true]');
const bilan = (autre: Partial<AjoutElements>): AjoutElements => ({ action: null, ajoutes: [], deja_la: [], refuses: [], ...autre });
const NOUVEAU = element(50, { titre: 'Nouveau morceau', auteur: '', licence: null, alertes: [{ type: 'licence_a_completer' }], videos: 0 });

/** La bibliothèque gagne NOUVEAU quand on y ajoute quelque chose ; `reponse` est ce que Régie rend. */
async function pret(page: Page, reponse: AjoutElements, lieux: string[], adresse?: string) {
	let elements = rayonDe('musique', 6);
	const joue = await ouvrirRayon(page, { elements: [...elements, NOUVEAU], adresse, reponses: {
		bibliotheque: () => elements,
		ajouter_elements: () => { if (reponse.ajoutes.length > 0) elements = [...elements, NOUVEAU]; return reponse; },
	} });
	await demander(page, lieux);
	await expect(page.getByRole('option').first()).toBeVisible();
	return joue;
}

test('un fichier : il arrive, choisi, avec « Licence à compléter »', async ({ page }) => {
	const joue = await pret(page, bilan({ action: 'a9', ajoutes: ['m50'] }), ['/Sons/a.mp3'], 'musiques?q=quai');
	await expect(page.getByRole('option')).toHaveCount(1);
	const lacher = await retenir(page, 'ajouter_elements');
	await bouton(page, 'Ajouter').click();
	const travaille = page.getByRole('button', { name: 'Copie en cours…' });
	await expect(travaille).toBeVisible();
	await capture(page, 'bibliotheque-copie');
	// L'écran reste utilisable pendant la copie.
	await page.getByRole('search').getByRole('textbox').fill('');
	await page.getByRole('option').nth(2).click();
	await expect(page.getByRole('option').nth(2)).toHaveAttribute('aria-selected', 'true');
	lacher();
	await expect(choisie(page)).toContainText('Nouveau morceau');
	await expect(choisie(page)).toContainText('Licence à compléter');
	await expect(page.getByRole('region', { name: 'À noter' })).toBeVisible();
	await expect(avis(page)).toContainText('1 musique ajoutée.');
	await capture(page, 'bibliotheque-ajout');
	expect(demandes(joue, 'ajouter_elements')).toEqual([{ type: 'ajouter_elements', rayon: 'musique', lieux: ['/Sons/a.mp3'] }]);
	await avis(page).getByRole('button', { name: 'Annuler' }).click();
	await expect.poll(() => demandes(joue, 'annuler')).toEqual([{ type: 'annuler', action: 'a9' }]);
});

test('plusieurs, dont un déjà là et un refusé : tout se dit dans un seul avis', async ({ page }) => {
	await pret(page, bilan({ action: 'a9', ajoutes: ['m50', 'm51'], deja_la: ['m1'], refuses: [{ nom: 'notes.txt', message: "Ce n'est pas un son." }] }), ['/a', '/b', '/c', '/d']);
	await bouton(page, 'Ajouter').click();
	await expect(avis(page)).toContainText("2 musiques ajoutées. 1 fichier y était déjà. « notes.txt » n'a pas été ajouté : Ce n'est pas un son.");
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await expect(choisie(page)).toContainText('Nouveau morceau');
});

test('déjà là : on le montre au lieu de l’ajouter', async ({ page }) => {
	await pret(page, bilan({ deja_la: ['m1'] }), ['/b']);
	await bouton(page, 'Ajouter').click();
	await expect(avis(page)).toContainText('Ce fichier est déjà dans ta bibliothèque.');
	await expect(avis(page).getByRole('button', { name: 'Annuler' })).toHaveCount(0);
	await expect(choisie(page)).toContainText('Trois lampes');
});

test('tout refusé : une fenêtre donne chaque nom et sa raison', async ({ page }) => {
	const refuses = [{ nom: 'a.txt', message: "Ce n'est pas un son." }, { nom: 'b.wav', message: 'Le fichier est vide.' }, { nom: 'c.mp3', message: 'Le fichier dépasse 2 Go.' }];
	await pret(page, bilan({ refuses }), ['/a', '/b', '/c']);
	await bouton(page, 'Ajouter').click();
	const fenetre = page.getByRole('dialog', { name: 'Fichiers refusés' });
	await expect(fenetre.getByRole('listitem')).toHaveText(["a.txtCe n'est pas un son.", 'b.wavLe fichier est vide.', 'c.mp3Le fichier dépasse 2\u00a0Go.']);
	await capture(page, 'bibliotheque-refuses');
	await sansFauteGrave(page);
	await page.keyboard.press('Escape');
	await expect(fenetre).toHaveCount(0);
	await expect(bouton(page, 'Ajouter')).toBeEnabled();
});

test('renoncer au dialogue : rien ne part, rien ne se dit', async ({ page }) => {
	const joue = await pret(page, bilan({}), []);
	const reponse = page.waitForResponse('**/choisir-fichiers');
	await bouton(page, 'Ajouter').click();
	expect((await reponse).request().postData()).toContain('son');
	await expect(bouton(page, 'Ajouter')).toBeEnabled();
	await expect(avis(page).filter({ visible: true })).toHaveCount(0);
	expect(demandes(joue, 'ajouter_elements')).toEqual([]);
});

test('la copie échoue : l’avis dit pourquoi, le bouton revient', async ({ page }) => {
	await ouvrirRayon(page, { refus: { ajouter_elements: { code: 'plein', message: 'Le disque est plein.', reessayable: false } } });
	await demander(page, ['/a']);
	await bouton(page, 'Ajouter').click();
	await expect(avis(page)).toContainText('Le disque est plein.');
	await expect(bouton(page, 'Ajouter')).toBeEnabled();
});

for (const [ou, adresse, attendu] of [['Musiques', 'musiques', 'ajouter_elements'], ['Toutes', 'videos/toutes', 'examiner_depot']] as const) {
	test(`déposer un son sur ${ou} : ${attendu === 'ajouter_elements' ? 'à la bibliothèque' : 'aux vidéos'}`, async ({ page }) => {
		const joue = await ouvrirRayon(page, { adresse, reponses: { ajouter_elements: bilan({ action: 'a9', ajoutes: ['m1'] }), examiner_depot: [{ type: 'ailleurs', nom: 'a.mp3', lieu: '/Sons/a.mp3', dossier: '/Sons', genre: 'son' }] } });
		await expect(page.getByRole('heading', { level: 1 })).toHaveText(ou);
		const lieux = ['/Sons/a.mp3'];
		await annonces(page, () => (lieux.length > 0 ? [{ nom: 'depot', donnees: lieux.splice(0) }] : []));
		await expect.poll(() => demandes(joue, attendu)).toHaveLength(1);
		await page.waitForTimeout(200);
		const autre = attendu === 'ajouter_elements' ? 'examiner_depot' : 'ajouter_elements';
		expect(demandes(joue, autre)).toEqual([]);
		if (attendu === 'ajouter_elements') expect(demandes(joue, 'ajouter_elements')).toEqual([{ type: 'ajouter_elements', rayon: 'musique', lieux: ['/Sons/a.mp3'] }]);
	});
}

test('accueil : les licences à renouveler qui servent, et le lien mène à elles', async ({ page }) => {
	const elements = [
		element(1, { titre: 'Finie', alertes: [{ type: 'expiree', le: '2026-12-01' }], videos: 2 }),
		element(2, { titre: 'Bientôt', alertes: [{ type: 'expire_bientot', le: '2027-01-06', jours: 12 }], videos: 1 }),
		element(3, { titre: 'Finie, sans vidéo', alertes: [{ type: 'expiree', le: '2026-12-01' }], videos: 0 }),
		element(4, { titre: 'En règle', alertes: [], videos: 3 }),
	];
	await ouvrirRayon(page, { elements, adresse: 'accueil' });
	const ligne = page.locator('.a-regarder a');
	await expect(ligne).toHaveText(['2 musiques dans tes vidéos, avec une licence expirée ou qui finit bientôt']);
	await capture(page, 'bibliotheque-accueil');
	await sansFauteGrave(page);
	await ligne.click();
	await expect(page.getByRole('option').locator('b')).toHaveText(['Bientôt', 'Finie']);
	await expect(page.getByRole('button', { name: /^Filtres/ })).toHaveAttribute('data-actif', 'true');
});

test('accueil : rien à renouveler, rien à lire', async ({ page }) => {
	const joue = await ouvrirRayon(page, { elements: [element(4, { alertes: [], videos: 3 })], adresse: 'accueil' });
	await expect.poll(() => demandes(joue, 'bibliotheque').length).toBeGreaterThan(0);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Accueil');
	await expect(page.locator('.a-regarder a')).toHaveCount(0);
});
