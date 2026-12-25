// Un banc joué par l'essai : des réponses fixes, à la forme du contrat. Il prouve l'écran, pas l'appli ; le vrai banc prouve les deux.
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';

type Reponses = { [T in Action['type']]?: unknown };

export const demarrage = (atelier: object | null) => ({ version_appli: '0.1.0', atelier, atelier_perdu: null, propose: 'p', illisibles: [], conflits: [] });

/** Une réponse peut être une fonction de l'action ; `refus` donne l'erreur d'une action. Rend les demandes reçues, dans l'ordre. */
export async function bancJoue(page: Page, reponses: Reponses, refus: { [T in Action['type']]?: Erreur } = {}): Promise<Action[]> {
	const demandes: Action[] = [];
	await page.route('**/evenements', (route) => route.fulfill({ contentType: 'text/event-stream', body: 'retry: 600000\n\n' }));
	await page.route('**/agir', (route) => {
		const action = route.request().postDataJSON() as Action;
		demandes.push(action);
		const erreur = refus[action.type];
		if (erreur) return route.fulfill({ status: 400, json: erreur });
		const prevue = reponses[action.type];
		return route.fulfill({ json: { type: action.type, donnees: typeof prevue === 'function' ? prevue(action) : prevue } });
	});
	return demandes;
}
