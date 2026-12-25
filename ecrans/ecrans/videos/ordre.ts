// L'ordre de la liste d'où l'on vient, pour « précédente » et « suivante » dans l'écran d'une vidéo.
import type { Id } from '../../plateforme/contrat/Id.ts';

export const CLE_ORDRE = 'regie-liste';
const VERSION = 1;
const IDS_MAX = 5000;

export function noterOrdre(ids: Id[], vue: string): void {
	try {
		sessionStorage.setItem(CLE_ORDRE, JSON.stringify({ version: VERSION, ids: ids.slice(0, IDS_MAX), vue }));
	} catch (erreur) {
		console.warn('Ordre de la liste non gardé', erreur);
	}
}
