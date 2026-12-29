// Toutes les transitions, dans l'ordre où elles se montrent : leur famille, leur code (`<code>.glsl`, à défaut leur nom) et ses réglages.
import type { SorteTransition } from '../../plateforme/contrat/SorteTransition.ts';

export const FAMILLES = ['essentielles', 'camera', 'lumiere', 'numerique', 'formes', 'relief', 'matiere'] as const;
export type Famille = (typeof FAMILLES)[number];
/** `rond` : la forme garde ses proportions. Ce code compte en part du cadre : un cercle y serait un œuf dans une vidéo debout. */
type Une = { famille: Famille; code?: string; reglages?: Record<string, number[]>; rond?: true };

const de = (famille: Famille, suite: Omit<Une, 'famille'> = {}): Une => ({ famille, ...suite });
const file = (x: number, y: number): Une => de('camera', { code: 'file', reglages: { vers: [x, y] } });
const forme = () => de('formes', { rond: true });

export const TABLE: Record<SorteTransition, Une> = {
	fondu: de('essentielles'),
	fondu_noir: de('essentielles', { code: 'fondu_couleur', reglages: { teinte: [0] } }),
	fondu_blanc: de('essentielles', { code: 'fondu_couleur', reglages: { teinte: [1] } }),
	glisser: de('essentielles', { reglages: { direction: [1, 0] } }),
	pousser_haut: de('essentielles', { code: 'pousser', reglages: { vers: [0, 1] } }),
	pousser_bas: de('essentielles', { code: 'pousser', reglages: { vers: [0, -1] } }),
	volet: de('essentielles', { reglages: { direction: [-1, 0], smoothness: [0.01] } }),
	zoom: de('essentielles', { reglages: { zoom_quickness: [0.8], center: [0.5, 0.5] } }),
	flou: de('essentielles', { reglages: { blurSize: [0.02] }, rond: true }),
	cercle: de('essentielles', { reglages: { smoothness: [0.02], opening: [1], center: [0.5, 0.5] }, rond: true }),
	file_gauche: file(-1, 0),
	file_droite: file(1, 0),
	file_haut: file(0, 1),
	file_bas: file(0, -1),
	rotation: de('camera', { rond: true }),
	zoom_file: de('camera'),
	zoom_arriere: de('camera'),
	tourbillon: de('camera', { rond: true }),
	secousse: de('camera'),
	flash: de('lumiere'),
	flash_photo: de('lumiere', { rond: true }),
	surexposition: de('lumiere'),
	fuite: de('lumiere'),
	brulure: de('lumiere', { rond: true }),
	eblouissement: de('lumiere', { rond: true }),
	glitch: de('numerique'),
	decalage: de('numerique'),
	pixels: de('numerique', { rond: true }),
	mosaique: de('numerique', { rond: true }),
	neige: de('numerique'),
	balayage: de('numerique'),
	onde: de('numerique', { rond: true }),
	coeur: forme(),
	etoile: forme(),
	triangle: forme(),
	losanges: forme(),
	points: forme(),
	hexagones: forme(),
	damier: forme(),
	stores: de('formes'),
	horloge: forme(),
	cube: de('relief'),
	carte: de('relief'),
	porte: de('relief'),
	page: de('relief'),
	pli: de('relief'),
	encre: de('matiere', { rond: true }),
	papier: de('matiere'),
	vent: de('matiere'),
	goutte: de('matiere', { rond: true }),
	dissolution: de('matiere', { rond: true }),
};
