// La fenêtre, avec un banc joué par l'essai : les réponses ont la forme du contrat.
import { expect, test, type Page } from './page.ts';
import type { Travail } from '../ecrans/plateforme/contrat/Travail.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { REFUS } from './motsDuMoteur.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const video = (rang: number, etape: VideoVue['etape'], retours_ouverts = 0): VideoVue => ({ id: `v${rang}`, titre: `Vidéo ${rang}`, source: 's', dossier: '', etape, fichier: 'present', mesures: null, affiche: null, retours_ouverts, sorties: [], manque: [], montage: false, hors_montages: false, modifiee_le: '2026-01-01T00:00:00Z' });
const EN_COURS = { type: 'en_cours', liste: 'l', etape: 'e' } as const;
const VIDEOS = [video(1, { type: 'a_trier' }), video(2, EN_COURS, 2), video(3, EN_COURS, 1), video(4, { type: 'publiee' })];
const TRAVAUX: Travail[] = [{ id: 't', genre: 'mesurer', video: 'v1', etat: { type: 'en_cours', part: 0.4 } }];
const ATELIER = { fiche: { version: 1, id: 'a', revision: 1, listes: [], sources: [], comptes: [], lecons: [], cree_le: '' }, exemple: false, lieu: 'l', sans_projet: { montre: 'Mes vidéos', choisi: false }, sources: [] };

const banc = (page: Page, { atelier = ATELIER as object | null, videos = VIDEOS, travaux = TRAVAUX } = {}) =>
	bancJoue(page, { demarrage: demarrage(atelier), videos, travaux, annuler: { id: 'x', le: '', quoi: 'Retour ajouté', video: null, par: 'utilisateur', annulable: false } });

const barre = (page: Page) => page.getByRole('navigation', { name: 'Rubriques' });

test('la barre montre ses rubriques, leurs nombres et les travaux', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await banc(page);
	await page.goto('/');
	await expect(barre(page).getByRole('link')).toHaveText(['Accueil', 'À trier1', 'Montages', 'À finir2', 'Prêtes', 'Toutes', 'Programmées', 'En ligne', 'Calendrier', 'Chiffres', 'Retours3', 'Automations', 'Idées', 'Musiques', 'Bruitages', 'Voix', 'Images', 'Boîte à outils', 'Ménage', 'Erreurs à ne plus refaire', 'Réglages']);
	await expect(barre(page).getByRole('list', { name: 'Travaux en cours' })).toContainText('40');
	await expect(page.getByRole('heading', { name: 'Accueil' })).toBeVisible();
	await capture(page, 'coquille-ouverte');
	await sansFauteGrave(page);
	await page.getByRole('button', { name: 'Replier la barre' }).click();
	await expect(barre(page)).toHaveCount(0);
	await capture(page, 'coquille-repliee');
	expect(erreurs).toEqual([]);
});

test('sans rien à trier ni travail, leurs places disparaissent', async ({ page }) => {
	await banc(page, { videos: [], travaux: [] });
	await page.goto('/');
	await expect(barre(page).getByRole('link')).toHaveText(['Accueil', 'Montages', 'À finir', 'Prêtes', 'Toutes', 'Programmées', 'En ligne', 'Calendrier', 'Chiffres', 'Retours', 'Automations', 'Idées', 'Musiques', 'Bruitages', 'Voix', 'Images', 'Boîte à outils', 'Ménage', 'Erreurs à ne plus refaire', 'Réglages']);
	await expect(page.getByRole('list', { name: 'Travaux en cours' })).toHaveCount(0);
});

test('à 640 de large, la barre passe devant et Échap la ferme', async ({ page }) => {
	await page.setViewportSize({ width: 640, height: 480 });
	await banc(page);
	await page.goto('/#/videos/finir');
	await expect(page.getByRole('heading', { name: 'À finir' })).toBeVisible();
	await expect(barre(page)).toHaveCount(0);
	await capture(page, 'coquille-640');
	await page.getByRole('button', { name: 'Montrer la barre' }).click();
	await expect(barre(page).getByRole('link', { name: /À finir/ })).toBeFocused();
	await capture(page, 'coquille-640-barre');
	await page.keyboard.press('Escape');
	await expect(barre(page)).toHaveCount(0);
	await page.getByRole('button', { name: 'Montrer la barre' }).click();
	await page.getByRole('button', { name: 'Replier la barre' }).click();
	await expect(barre(page)).toHaveCount(0);
});

test('tout se fait au clavier : rubriques, recherche, raccourcis, annuler', async ({ page }) => {
	const demandes = await banc(page);
	await page.goto('/');
	await barre(page).getByRole('link', { name: 'Accueil' }).focus();
	await page.keyboard.press('End');
	await expect(page.getByRole('heading', { name: 'Réglages' })).toBeVisible();
	await page.keyboard.press('ArrowRight');
	await expect(page.locator('main')).toBeFocused();
	await page.keyboard.press('/');
	await page.keyboard.type('chat');
	await page.keyboard.press('Enter');
	await expect(page.getByRole('heading', { name: 'Recherche' })).toBeVisible();
	await expect(page.getByRole('textbox', { name: 'Rechercher partout' })).toHaveValue('chat');
	await page.locator('main').focus();
	await page.keyboard.press('?');
	await expect(page.getByRole('dialog', { name: 'Raccourcis du clavier' })).toBeVisible();
	// Dans un navigateur, ⌘I ne fait rien et ne s'annonce pas : il n'est à Régie que dans sa fenêtre.
	await expect(page.getByRole('dialog')).not.toContainText('Noter une idée');
	await capture(page, 'coquille-raccourcis');
	await page.keyboard.press('Escape');
	await page.keyboard.press('ControlOrMeta+i');
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await page.keyboard.press('ControlOrMeta+z');
	await expect(page.getByRole('status').filter({ hasText: 'Annulé : Retour ajouté' })).toHaveCount(1);
	expect(demandes).toContainEqual({ type: 'annuler', action: null });
});

test("sans dossier choisi, c'est le premier lancement", async ({ page }) => {
	await banc(page, { atelier: null });
	await page.goto('/');
	await expect(page.getByRole('heading', { name: 'Bienvenue dans Régie' })).toBeVisible();
	await expect(barre(page)).toHaveCount(0);
	await capture(page, 'lancement');
	await sansFauteGrave(page);
});

test("un banc qui refuse s'explique", async ({ page }) => {
	await page.route('**/agir', (route) => route.fulfill({ status: 400, json: REFUS.rate }));
	await page.route('**/evenements', (route) => route.fulfill({ contentType: 'text/event-stream', body: 'retry: 600000\n\n' }));
	await page.goto('/');
	await expect(page.getByText(REFUS.rate.message)).toBeVisible();
	await expect(page.getByRole('button', { name: 'Réessayer' })).toBeVisible();
	await capture(page, 'demarrage-en-erreur');
});
