// L'écriture d'un texte telle qu'elle était avant les effets et l'accent des mots, recopiée sans une retouche : un montage enregistré
// alors doit se peindre au point près comme avant (`montage-comme-avant.spec.ts`). Elle ne suit aucune correction de `ecriture.ts`.
import { PETIT_COTE } from '../../ecrans/plateforme/contrat/bornes.ts';
import type { StyleTexte } from '../../ecrans/plateforme/contrat/StyleTexte.ts';
import { familles } from '../../ecrans/montage/chargerPolices.ts';
import { enLignes, type Ligne } from '../../ecrans/montage/lignes.ts';

export type Cadre = { largeur: number; hauteur: number };

const [INTERLIGNE, ARRONDI, MARGE_L, MARGE_H] = [1.2, 0.18, 0.4, 0.2];
/** Une lettre penchée ou un accent dépasse de sa ligne. */
const DEPASSE = 0.35;
/** Au-delà, l'image se fait plus petite : une page entière en lettres géantes déborde du cadre, et remplirait la mémoire. */
const COTE_MAX = 4096;
const GRAS = 700;
const MAIGRE = 400;

type Compose = { police: string; lignes: (Ligne & { x: number; y: number })[]; /** Le fond, ou les lettres sans lui. */ l: number; h: number; /** Ce qui dépasse, de chaque côté. */ bord: number };
let regle: OffscreenCanvasRenderingContext2D | undefined;

function composer(texte: string, style: StyleTexte, cadre: Cadre): Compose {
	const { taille, fond, contour, alignement } = style;
	// Au premier texte seulement : ce fichier se lit aussi là où il n'y a pas de toile.
	regle ??= new OffscreenCanvas(1, 1).getContext('2d')!;
	const police = `${style.gras ? GRAS : MAIGRE} ${taille}px ${familles(style.police)}`;
	regle.font = police;
	const large = (morceau: string) => regle!.measureText(morceau).width;
	const place = (style.largeur * cadre.largeur) / echelle(cadre);
	const lignes = enLignes(texte, (morceau) => large(morceau) <= place).map((ligne) => ({ ...ligne, l: large(texte.slice(ligne.debut, ligne.fin)) }));
	const { fontBoundingBoxAscent: haut, fontBoundingBoxDescent: bas } = regle.measureText('x');
	const [margeL, margeH] = fond ? [MARGE_L * taille, MARGE_H * taille] : [0, 0];
	const l = Math.max(...lignes.map((ligne) => ligne.l));
	const part = { gauche: 0, centre: 0.5, droite: 1 }[alignement];
	return {
		police, l: l + 2 * margeL, h: lignes.length * INTERLIGNE * taille + 2 * margeH, bord: (DEPASSE + (contour?.epaisseur ?? 0)) * taille,
		lignes: lignes.map(({ debut, fin, l: sienne }, rang) => ({ debut, fin, x: margeL + (l - sienne) * part, y: margeH + rang * INTERLIGNE * taille + (INTERLIGNE * taille + haut - bas) / 2 })),
	};
}

const echelle = (cadre: Cadre) => Math.min(cadre.largeur, cadre.hauteur) / PETIT_COTE;

/** Son fond, ou ses lettres s'il n'en a pas, en parts du cadre. */
export function mesurer(texte: string, style: StyleTexte, cadre: Cadre): Cadre {
	const { l, h } = composer(texte, style, cadre);
	return { largeur: (l * echelle(cadre)) / cadre.largeur, hauteur: (h * echelle(cadre)) / cadre.hauteur };
}

/** La place de l'image de `ecrire`, en points du cadre : elle a le même centre que `mesurer`, plus de quoi loger ce qui dépasse.
 * Paire, elle tombe juste sur les points d'un cadre pair, et le texte reste net. */
export function emprise(texte: string, style: StyleTexte, cadre: Cadre): Cadre {
	const { l, h, bord } = composer(texte, style, cadre);
	const paire = (cote: number) => 2 * Math.ceil((cote / 2 + bord) * echelle(cadre));
	return { largeur: paire(l), hauteur: paire(h) };
}

/** `vus` : combien de mots se voient, les autres gardant leur place. L'image occupe `emprise`, même quand elle a moins de points. */
export function ecrire(texte: string, style: StyleTexte, cadre: Cadre, vus?: number): OffscreenCanvas {
	const { police, lignes, l, h } = composer(texte, style, cadre);
	const place = emprise(texte, style, cadre);
	const reduite = Math.min(1, COTE_MAX / place.largeur, COTE_MAX / place.hauteur);
	const image = new OffscreenCanvas(Math.max(1, Math.round(place.largeur * reduite)), Math.max(1, Math.round(place.hauteur * reduite)));
	const c = image.getContext('2d')!;
	c.translate(image.width / 2, image.height / 2);
	c.scale(echelle(cadre) * reduite, echelle(cadre) * reduite);
	c.translate(-l / 2, -h / 2);
	if (style.fond) {
		c.globalAlpha = style.fond.opacite;
		c.fillStyle = style.fond.couleur;
		c.beginPath();
		c.roundRect(0, 0, l, h, ARRONDI * style.taille);
		c.fill();
		c.globalAlpha = 1;
	}
	c.font = police;
	const bout = finDuMot(texte, vus);
	const chaque = (poser: (morceau: string, x: number, y: number) => void) => { for (const { debut, fin, x, y } of lignes) if (debut < bout) poser(texte.slice(debut, Math.min(fin, bout)), x, y); };
	if (style.contour) {
		c.lineJoin = 'round';
		// La moitié du trait est sous les lettres.
		c.lineWidth = 2 * style.contour.epaisseur * style.taille;
		c.strokeStyle = style.contour.couleur;
		chaque((...ou) => c.strokeText(...ou));
	}
	c.fillStyle = style.couleur;
	chaque((...ou) => c.fillText(...ou));
	return image;
}

const MOT = /\S+/gu;
export const compterMots = (texte: string): number => texte.match(MOT)?.length ?? 0;
function finDuMot(texte: string, vus: number | undefined): number {
	if (vus === undefined) return texte.length;
	const dernier = vus > 0 ? [...texte.matchAll(MOT)][vus - 1] : null;
	return dernier === null ? 0 : dernier === undefined ? texte.length : dernier.index + dernier[0].length;
}
