// Une clé par lecture. Ce qui tient à une vidéo commence par ['video', id] : une annonce la relit d'un coup.
import type { Action } from '../plateforme/contrat/Action.ts';

export type TypeLecture = 'demarrage' | 'automations' | 'metricool' | 'videos' | 'video' | 'historique' | 'travaux' | 'lire_texte' | 'lire_version' | 'rechercher' | 'onde' | 'bibliotheque' | 'element' | 'lecons' | 'planche' | 'paroles' | 'lire_montage' | 'outil_ecoute' | 'idees' | 'questions' | 'chiffres' | 'examiner_fichier' | 'transformations' | 'menage' | 'envoi' | 'porte_ia' | 'claude_code' | 'version' | 'preferences' | 'sauvegardes' | 'lire_bruitages_livres' | 'lire_polices';
export type Lecture<T extends TypeLecture = TypeLecture> = Extract<Action, { type: T }>;

export function cleDe(action: Lecture): string[] {
	switch (action.type) {
		case 'video': return ['video', action.video];
		case 'paroles': return ['video', action.video, 'paroles'];
		case 'lire_montage': return ['video', action.video, 'montage'];
		case 'lire_texte': return ['video', action.video, 'texte', action.chemin];
		case 'lire_version': return ['video', action.video, 'version', action.chemin, action.version];
		case 'historique': return action.video === null ? ['historique'] : ['historique', action.video];
		// Hors de ['video', id] : chaque geste sur la vidéo ferait relire le son ou les images d'un fichier qui n'a pas changé.
		case 'onde': return ['onde', action.video, action.chemin];
		case 'planche': return ['planche', action.video];
		case 'rechercher': return ['rechercher', action.texte];
		case 'element': return ['element', action.element];
		case 'examiner_fichier': return ['examiner_fichier', JSON.stringify(action.fichier)];
		default: return [action.type];
	}
}
