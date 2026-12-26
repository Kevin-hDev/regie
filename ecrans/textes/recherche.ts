// Les mots de l'écran Recherche.
import { TROUVAILLES_MAX } from '../plateforme/contrat/bornes.ts';
import { combien } from './francais.ts';

export const TROUVAILLES = 'Trouvailles';
export const QUOI_CHERCHER = 'Cherche un mot dans les titres, les scripts, les légendes et les paroles de tes vidéos, dans ta bibliothèque ou dans tes idées. Les accents et les majuscules ne comptent pas.';
/** Une phrase dite dans la vidéo. */
export const ditA = (instant: string): string => `Dit à ${instant}`;
export const rienTrouve = (texte: string): string => `Rien trouvé pour « ${texte} ». Vérifie l'orthographe, ou essaie avec moins de mots.`;
export function bilan(trouvailles: number, videos: number, bibliotheque: boolean, idees: boolean): string {
	if (trouvailles === 0) return 'Aucune trouvaille';
	const ou = [videos > 0 && combien(videos, 'vidéo'), bibliotheque && 'la bibliothèque', idees && 'tes idées'].filter(Boolean);
	const dernier = ou.pop();
	return `${combien(trouvailles, 'trouvaille')} dans ${ou.length > 0 ? `${ou.join(', ')} et ${dernier}` : dernier}`;
}
/** Des trouvailles cachées par le dossier choisi dans le menu. */
export const autresDossiers = (nombre: number): string => `Chercher dans tous les dossiers : ${combien(nombre, 'trouvaille')} de plus`;
export const BORNE = `Régie s'arrête à ${TROUVAILLES_MAX} trouvailles : ajoute un mot pour préciser.`;
