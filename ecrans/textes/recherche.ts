// Les mots de l'écran Recherche.
import { dit } from '../langue/dire.ts';
import { TROUVAILLES_MAX } from '../plateforme/contrat/bornes.ts';

export const TROUVAILLES = dit('Trouvailles');
export const QUOI_CHERCHER = dit('Cherche un mot dans les titres, les scripts, les légendes et les paroles de tes vidéos, dans ta bibliothèque ou dans tes idées. Les accents et les majuscules ne comptent pas.');
/** Une phrase dite dans la vidéo. */
export const ditA = (instant: string): string => dit`Dit à ${instant}`;
export const rienTrouve = (texte: string): string => dit`Rien trouvé pour « ${texte} ». Vérifie l'orthographe, ou essaie avec moins de mots.`;
export function bilan(trouvailles: number, videos: number, bibliotheque: boolean, idees: boolean): string {
	if (trouvailles === 0) return dit('Aucune trouvaille');
	const ou = [videos > 0 && dit`${videos} {0#vidéo|vidéos}`, bibliotheque && dit('la bibliothèque'), idees && dit('tes idées')].filter(Boolean);
	const dernier = ou.pop();
	return dit`${trouvailles} {0#trouvaille|trouvailles} dans ${ou.length > 0 ? dit`${ou.join(dit(', '))} et ${dernier}` : dernier}`;
}
/** Des trouvailles cachées par le dossier choisi dans le menu. */
export const autresDossiers = (nombre: number): string => dit`Chercher dans tous les dossiers : ${nombre} {0#trouvaille|trouvailles} de plus`;
export const BORNE = dit`Régie s'arrête à ${TROUVAILLES_MAX} trouvailles : ajoute un mot pour préciser.`;
