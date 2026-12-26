// Au retour de l'utilisateur : ce que son IA lui demande, et ce qu'elle a fait sans lui.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { ActionPassee } from '../ecrans/plateforme/contrat/ActionPassee.ts';
import type { Question } from '../ecrans/plateforme/contrat/Question.ts';
import { A_FINIR, banc } from './accueilDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';

const LE = '2026-06-04T03:12:00Z';
const question = (id: string, texte: string, suite: Partial<Question> = {}): Question => ({ version: 1, id, revision: 1, texte, video: null, choix: [], reponse: '', creee_le: LE, modifiee_le: LE, ...suite });
const geste = (id: string, quoi: string, suite: Partial<ActionPassee> = {}): ActionPassee => ({ id, le: LE, quoi, video: null, par: 'ia', annulable: true, annulee: false, ...suite });
const QUESTIONS = [
	question('q1', 'Laquelle des deux accroches garder pour cette vidéo ? La première pose une question, la seconde donne un chiffre.', { video: A_FINIR[0].id, choix: ['La première', 'La seconde'] }),
	question('q2', 'À quelle heure publies-tu le dimanche ?'),
	question('q3', 'Déjà réglée', { reponse: 'Oui' }),
];
const GESTES = [geste('a1', '12 légendes écrites'), geste('a2', '54 vidéos rangées'), geste('a3', 'Un geste à lui', { par: 'utilisateur' })];

const liste = (page: Page, name: string) => page.getByRole('main').getByRole('list', { name });
const reponses = (demandes: Action[]) => demandes.filter(({ type }) => type === 'repondre_question');

async function ouvrir(page: Page, videos = A_FINIR) {
	await page.clock.setFixedTime(new Date('2026-06-04T10:00:00Z'));
	return banc(page, videos, { plus: { questions: QUESTIONS, historique: GESTES, repondre_question: { action: 'r1' }, annuler: { quoi: '54 vidéos rangées' } } });
}

test('les questions qui attendent, puis ce que l’IA a fait, à 1280 puis à 640', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrir(page);
	await expect(liste(page, 'Ton IA te demande').getByRole('listitem')).toHaveCount(2);
	await expect(liste(page, 'Ce que ton IA a fait').getByRole('listitem')).toHaveCount(2);
	await expect(page.getByRole('main')).not.toContainText('Un geste à lui');
	await capture(page, 'accueil-ia');
	await sansFauteGrave(page);
	await page.setViewportSize({ width: 640, height: 800 });
	await capture(page, 'accueil-ia-640');
	await sansFauteGrave(page);
	expect(await page.getByRole('main').evaluate((zone) => zone.scrollWidth - zone.clientWidth)).toBe(0);
	expect(erreurs).toEqual([]);
});

test('répondre : par un choix, par ses mots, ou laisser tomber', async ({ page }) => {
	const demandes = await ouvrir(page);
	const [premiere, seconde] = [0, 1].map((rang) => liste(page, 'Ton IA te demande').getByRole('listitem').nth(rang));
	await premiere.getByRole('button', { name: 'La seconde' }).click();
	await expect(page.getByRole('status')).toContainText('Ton IA la lira à son prochain passage.');
	await premiere.getByRole('button', { name: 'Autre réponse' }).click();
	await expect(premiere.getByLabel('Ta réponse')).toBeFocused();
	await page.keyboard.type('  Les deux  ');
	await page.keyboard.press('Enter');
	await expect(seconde.getByRole('button', { name: 'Répondre' })).toBeDisabled();
	await seconde.getByLabel('Ta réponse').click();
	await seconde.getByLabel('Ta réponse').fill('18 h');
	await seconde.getByRole('button', { name: 'Répondre' }).click();
	await seconde.getByRole('button', { name: 'Laisse tomber' }).click();
	await expect.poll(() => reponses(demandes)).toEqual([
		{ type: 'repondre_question', question: 'q1', reponse: 'La seconde' },
		{ type: 'repondre_question', question: 'q1', reponse: 'Les deux' },
		{ type: 'repondre_question', question: 'q2', reponse: '18 h' },
		{ type: 'repondre_question', question: 'q2', reponse: 'Laisse tomber' },
	]);
});

test('un lot de l’IA s’annule d’un geste, même quand l’atelier n’a pas encore de vidéo', async ({ page }) => {
	const demandes = await ouvrir(page, []);
	await liste(page, 'Ce que ton IA a fait').getByRole('button', { name: 'Annuler : 54 vidéos rangées' }).click();
	await expect.poll(() => demandes.filter(({ type }) => type === 'annuler')).toEqual([{ type: 'annuler', action: 'a2' }]);
});
