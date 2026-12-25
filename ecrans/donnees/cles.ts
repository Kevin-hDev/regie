// Une clé par lecture. Ce qui tient à une vidéo commence par ['video', id] : une annonce la relit d'un coup.
import type { Action } from '../plateforme/contrat/Action.ts';

export type TypeLecture = 'demarrage' | 'videos' | 'video' | 'historique' | 'travaux' | 'lire_texte' | 'lire_version' | 'rechercher' | 'onde' | 'bibliotheque' | 'element';
export type Lecture<T extends TypeLecture = TypeLecture> = Extract<Action, { type: T }>;

export function cleDe(action: Lecture): string[] {
	switch (action.type) {
		case 'video': return ['video', action.video];
		case 'lire_texte': return ['video', action.video, 'texte', action.chemin];
		case 'lire_version': return ['video', action.video, 'version', action.chemin, action.version];
		case 'historique': return action.video === null ? ['historique'] : ['historique', action.video];
		// Hors de ['video', id] : chaque geste sur les pistes ferait relire le son d'une vidéo qui n'a pas changé.
		case 'onde': return ['onde', action.video, action.chemin];
		case 'rechercher': return ['rechercher', action.texte];
		case 'element': return ['element', action.element];
		default: return [action.type];
	}
}
