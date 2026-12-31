// Où va chaque ligne d'un texte, et la place qu'il prend. Tout se compte sur un cadre dont le petit côté fait `PETIT_COTE` : le même
// texte passe à la ligne aux mêmes mots dans l'aperçu, dans un export en 4K et dans une petite image.
import { ARRONDI_FOND, MARGE_FOND, PETIT_COTE } from '../plateforme/contrat/bornes.ts';
import type { StyleTexte } from '../plateforme/contrat/StyleTexte.ts';
import { familles } from './chargerPolices.ts';
import { enLignes, insecables, type Ligne } from './lignes.ts';

export type Cadre = { largeur: number; hauteur: number };
export type LignePosee = Ligne & { /** De la première lettre, sur la ligne de base. */ x: number; y: number; l: number };
export type Compose = {
	/** Ce qui s'écrit vraiment : les places des lignes se comptent dedans. */
	texte: string; police: string; lignes: LignePosee[];
	/** Le fond, ou les lettres sans lui. */
	l: number; h: number;
	/** Ce qui dépasse, de chaque côté. */
	bord: number;
	fond: { arrondi: number; margeL: number; margeH: number };
};

export const INTERLIGNE = 1.2;
/** Une lettre penchée ou un accent dépasse de sa ligne. */
const DEPASSE = 0.35;
/** Un flou s'étend au-delà de son rayon. */
const TRAINE = 1.5;
/** Jusqu'où va la lueur, en part de la taille. */
export const LUEUR = 0.5;
/** Jusqu'où un mot trop long rapetisse son texte. Au-delà, une adresse sans espace deviendrait illisible : elle passe à la ligne. */
const SERRE_MINI = 0.35;
const GRAS = 700;
const MAIGRE = 400;
const MOT = /\S+/gu;
const caracteres = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
let regle: OffscreenCanvasRenderingContext2D | undefined;

export const echelle = (cadre: Cadre) => Math.min(cadre.largeur, cadre.hauteur) / PETIT_COTE;
/** Les mots tels qu'ils s'écrivent, avec leur place dans le texte. */
export const motsDe = (texte: string): Ligne[] => Array.from(texte.matchAll(MOT), ({ index, 0: mot }) => ({ debut: index, fin: index + mot.length }));
export const compterMots = (texte: string): number => texte.match(MOT)?.length ?? 0;
/** Chaque lettre, un emoji composé n'en faisant qu'une. */
export const lettresDe = (texte: string): Ligne[] => Array.from(caracteres.segment(texte), ({ index, segment }) => ({ debut: index, fin: index + segment.length }));

/** La largeur d'un morceau écrit avec la police de `c`. `ecart` s'ajoute entre deux lettres. */
export const large = (c: OffscreenCanvasRenderingContext2D, morceau: string, ecart: number): number =>
	c.measureText(morceau).width + (ecart === 0 ? 0 : ecart * Math.max(0, lettresDe(morceau).length - 1));

const casse = (ecrit: string, { majuscules }: StyleTexte) => (majuscules ? ecrit.toUpperCase() : ecrit);
const placeDuTexte = ({ largeur }: StyleTexte, cadre: Cadre) => (largeur * cadre.largeur) / echelle(cadre);

function mesureur({ gras, taille, police, interlettrage = 0 }: StyleTexte) {
	// Au premier texte seulement : ce fichier se lit aussi là où il n'y a pas de toile.
	const c = (regle ??= new OffscreenCanvas(1, 1).getContext('2d')!);
	c.font = `${gras ? GRAS : MAIGRE} ${taille}px ${familles(police)}`;
	return { c, ecart: interlettrage * taille };
}

/** Un mot plus long que la ligne rapetisse son texte, au lieu d'être coupé en deux. */
export function serrer<Style extends StyleTexte>(ecrit: string, style: Style, cadre: Cadre): Style {
	const { c, ecart } = mesureur(style);
	const [plusLong, place] = [Math.max(...insecables(casse(ecrit, style)).map((mot) => large(c, mot, ecart))), placeDuTexte(style, cadre)];
	return plusLong <= place ? style : { ...style, taille: Math.floor(style.taille * Math.max(place / plusLong, SERRE_MINI)) };
}

export function composer(ecrit: string, style: StyleTexte, cadre: Cadre): Compose {
	const { taille, fond, contour, ombre, lueur, alignement } = style;
	const texte = casse(ecrit, style);
	const { c, ecart } = mesureur(style);
	const [police, place] = [c.font, placeDuTexte(style, cadre)];
	const lignes = enLignes(texte, (morceau) => large(c, morceau, ecart) <= place).map((ligne) => ({ ...ligne, l: large(c, texte.slice(ligne.debut, ligne.fin), ecart) }));
	const { fontBoundingBoxAscent: haut, fontBoundingBoxDescent: bas } = c.measureText('x');
	const marge = fond ? (fond.marge ?? MARGE_FOND) * taille : 0;
	const [margeL, margeH] = [marge, marge / 2];
	const l = Math.max(...lignes.map((ligne) => ligne.l));
	const part = { gauche: 0, centre: 0.5, droite: 1 }[alignement];
	const projetee = Math.max(ombre ? Math.max(Math.abs(ombre.x), Math.abs(ombre.y)) + TRAINE * ombre.flou : 0, lueur ? TRAINE * LUEUR : 0);
	return {
		texte, police, l: l + 2 * margeL, h: lignes.length * INTERLIGNE * taille + 2 * margeH, bord: (DEPASSE + (contour?.epaisseur ?? 0) + projetee) * taille,
		fond: { arrondi: (fond?.arrondi ?? ARRONDI_FOND) * taille, margeL, margeH },
		lignes: lignes.map((ligne, rang) => ({ ...ligne, x: margeL + (l - ligne.l) * part, y: margeH + rang * INTERLIGNE * taille + (INTERLIGNE * taille + haut - bas) / 2 })),
	};
}
