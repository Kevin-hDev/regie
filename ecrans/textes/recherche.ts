// Les mots de l'écran Recherche.
import { TROUVAILLES_MAX } from '../plateforme/contrat/bornes.ts';
import { combien } from './francais.ts';

export const TROUVAILLES = 'Trouvailles';
export const QUOI_CHERCHER = 'Cherche un mot dans les titres, les scripts et les légendes de tes vidéos. Les accents et les majuscules ne comptent pas.';
export const rienTrouve = (texte: string): string => `Rien trouvé pour « ${texte} ». Vérifie l'orthographe, ou essaie avec moins de mots.`;
export const bilan = (trouvailles: number, videos: number): string => (trouvailles === 0 ? 'Aucune trouvaille' : `${combien(trouvailles, 'trouvaille')} dans ${combien(videos, 'vidéo')}`);
export const BORNE = `Régie s'arrête à ${TROUVAILLES_MAX} trouvailles : ajoute un mot pour préciser.`;
