// Les mots de l'écran Recherche.
import { TROUVAILLES_MAX } from '../plateforme/contrat/bornes.ts';
import { combien } from './francais.ts';

export const TROUVAILLES = 'Trouvailles';
export const QUOI_CHERCHER = 'Cherche un mot dans les titres, les scripts, les légendes et les paroles de tes vidéos, ou dans ta bibliothèque. Les accents et les majuscules ne comptent pas.';
/** Une phrase dite dans la vidéo. */
export const ditA = (instant: string): string => `Dit à ${instant}`;
export const rienTrouve = (texte: string): string => `Rien trouvé pour « ${texte} ». Vérifie l'orthographe, ou essaie avec moins de mots.`;
export function bilan(trouvailles: number, videos: number, bibliotheque: boolean): string {
	if (trouvailles === 0) return 'Aucune trouvaille';
	const ou = [videos > 0 && combien(videos, 'vidéo'), bibliotheque && 'la bibliothèque'].filter(Boolean);
	return `${combien(trouvailles, 'trouvaille')} dans ${ou.join(' et ')}`;
}
export const BORNE = `Régie s'arrête à ${TROUVAILLES_MAX} trouvailles : ajoute un mot pour préciser.`;
