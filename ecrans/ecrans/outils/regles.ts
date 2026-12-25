// Quels fichiers un outil peut prendre, et ce qu'il faut leur dire. Sans écran : le moteur vérifie tout avant de commencer, un seul fichier refusé arrêterait tous les autres.
import { TAILLE_MAX_OCTETS, TAILLE_MIN_OCTETS } from '../../plateforme/contrat/bornes.ts';
import type { FichierExamine } from '../../plateforme/contrat/FichierExamine.ts';
import type { FormatFichier } from '../../plateforme/contrat/FormatFichier.ts';
import type { Genre } from '../../plateforme/contrat/Genre.ts';
import { RAISONS, type NomOutil } from '../../textes/outils.ts';

export type Force = 'leger' | 'moyen' | 'fort';
export type Reglage = { force: Force | 'taille'; format: FormatFichier };

const FORMATS: Partial<Record<Genre, FormatFichier[]>> = { video: ['mp4', 'mp3', 'wav', 'm4a'], son: ['mp3', 'wav', 'm4a'], image: ['jpg', 'png'] };
export const formatsDe = (genre: Genre): FormatFichier[] => FORMATS[genre] ?? [];
/** Les formats qui valent pour au moins un de ces fichiers. */
export const formatsPossibles = (fichiers: FichierExamine[]): FormatFichier[] => (['mp4', 'mp3', 'wav', 'm4a', 'jpg', 'png'] as const).filter((format) => fichiers.some(({ genre }) => formatsDe(genre).includes(format)));

/** Pourquoi cet outil ne prend pas ce fichier ; null : il le prend. */
export function raison(outil: NomOutil, fichier: FichierExamine, { force, format }: Reglage): string | null {
	const { genre, son, poids } = fichier;
	if (outil === 'vertical') return genre === 'video' ? null : RAISONS.videosSeules;
	if (outil === 'extraire') return genre === 'video' && son ? null : RAISONS.extraire;
	if (outil === 'convertir') return formatsDe(genre).includes(format) ? null : RAISONS.format(format);
	if (genre === 'image') return outil === 'volume' ? RAISONS.imagesSansSon : RAISONS.imagesPasAlleger;
	if (outil === 'volume') return son ? null : RAISONS.sansSon;
	// Alléger : sans durée connue, pas de poids ; une force donnée à null, c'est un fichier déjà aussi léger.
	return poids !== null && (force === 'taille' || poids[force] !== null) ? null : RAISONS.dejaLegers;
}

/** La somme des poids donnés par une force, pour ceux qui ont quelque chose à y gagner ; null : tous déjà légers. */
export function poidsAvec(force: Force, fichiers: FichierExamine[]): number | null {
	const donnes = fichiers.flatMap(({ poids }) => poids?.[force] ?? []);
	return donnes.length === 0 ? null : donnes.reduce((somme, octets) => somme + octets, 0);
}

/** La taille demandée vaut pour chaque fichier : le plus petit qu'on puisse écrire est le plus grand des minimums, arrondi au dixième de Mo au-dessus. */
export const minimumMo = (fichiers: FichierExamine[]): number => Math.ceil(Math.max(TAILLE_MIN_OCTETS, ...fichiers.flatMap(({ poids }) => poids?.minimum ?? [])) / 1e5) / 10;

export type Taille = { type: 'vide' | 'illisible' | 'petite' | 'grande' } | { type: 'juste'; octets: number };
export function lireTaille(saisie: string, minimum: number): Taille {
	const texte = saisie.trim().replace(',', '.');
	if (texte === '') return { type: 'vide' };
	if (!/^(\d+(\.\d*)?|\.\d+)$/.test(texte)) return { type: 'illisible' };
	const mo = Number(texte);
	if (mo < minimum) return { type: 'petite' };
	const octets = Math.round(mo * 1e6);
	return octets > TAILLE_MAX_OCTETS ? { type: 'grande' } : { type: 'juste', octets };
}

/** La part de l'image qu'un cadre 9:16 garde, en fractions de sa largeur et de sa hauteur. */
export function cadre9x16(largeur: number, hauteur: number): { l: number; h: number } {
	const rapport = largeur / hauteur;
	return { l: Math.min(1, 9 / 16 / rapport), h: Math.min(1, rapport / (9 / 16)) };
}
/** Le milieu du cadre, ramené pour qu'il reste dans l'image. */
export const borner = (milieu: number, part: number): number => Math.min(1 - part / 2, Math.max(part / 2, milieu));
