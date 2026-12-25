// Une clé par lecture. Ce qui tient à une vidéo commence par ['video', id] : une annonce la relit d'un coup.
import type { Action } from '../plateforme/contrat/Action.ts';

export type TypeLecture = 'demarrage' | 'videos' | 'video' | 'historique' | 'travaux' | 'lire_texte' | 'lire_version' | 'rechercher' | 'bibliotheque' | 'element';
export type Lecture<T extends TypeLecture = TypeLecture> = Extract<Action, { type: T }>;

export function cleDe(action: Lecture): string[] {
	switch (action.type) {
		case 'video': return ['video', action.video];
		case 'lire_texte': return ['video', action.video, 'texte', action.chemin];
		case 'lire_version': return ['video', action.video, 'version', action.chemin, action.version];
		case 'rechercher': return ['rechercher', action.texte];
		case 'element': return ['element', action.element];
		default: return [action.type];
	}
}
