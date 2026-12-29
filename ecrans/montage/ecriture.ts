// L'image d'un texte : son fond, ses lettres et leurs effets. Ses lignes viennent de `composition.ts`, ses mots de `morceaux.ts`.
import type { AccentMot } from '../plateforme/contrat/AccentMot.ts';
import type { StyleTexte } from '../plateforme/contrat/StyleTexte.ts';
import { composer, echelle, INTERLIGNE, large, lettresDe, LUEUR, serrer, type Cadre, type Compose } from './composition.ts';
import { morceaux, type Morceau, type Vu } from './morceaux.ts';

type Pinceau = OffscreenCanvasRenderingContext2D;
/** Le style d'un texte, et celui du mot qui se dit quand ce texte est un sous-titre. */
export type StyleEcrit = StyleTexte & { accent?: AccentMot; mots_affiches?: number | null };

/** Au-delà, l'image se fait plus petite : une page entière en lettres géantes déborde du cadre, et remplirait la mémoire. */
const COTE_MAX = 4096;
/** De combien grandit le mot qui se dit, et ce qu'il prend au plus sur l'espace d'à côté, en parts de la taille. */
const [GRANDIT, EMPIETE] = [0.12, 0.05];
/** Le cadre du mot qui se dit : ce qui dépasse sur les côtés, et sa hauteur, en part de la taille. */
const [MARGE_MOT, HAUT_MOT] = [0.13, 1.22];
/** Le milieu d'une lettre et le haut d'une majuscule au-dessus de la ligne de base, en part de la taille. */
const [MILIEU, MAJUSCULE] = [0.35, 0.75];
/** Une lueur se peint en trois halos, du plus serré au plus large. */
const HALOS = [0.16, 0.5, 1];

/** Son fond, ou ses lettres s'il n'en a pas, en parts du cadre. */
export function mesurer(texte: string, style: StyleEcrit, cadre: Cadre): Cadre {
	const { l, h } = composer(texte, serrer(texte, style, cadre), cadre);
	return { largeur: (l * echelle(cadre)) / cadre.largeur, hauteur: (h * echelle(cadre)) / cadre.hauteur };
}

/** La place de l'image de `ecrire`, en points du cadre : elle a le même centre que `mesurer`, plus de quoi loger ce qui dépasse.
 * Paire, elle tombe juste sur les points d'un cadre pair, et le texte reste net. */
export const emprise = (texte: string, style: StyleEcrit, cadre: Cadre): Cadre => placeDe(composer(texte, serrer(texte, style, cadre), cadre), cadre);
function placeDe({ l, h, bord }: Compose, cadre: Cadre): Cadre {
	const paire = (cote: number) => 2 * Math.ceil((cote / 2 + bord) * echelle(cadre));
	return { largeur: paire(l), hauteur: paire(h) };
}

/** `vus` : voir `Vu`. L'image occupe `emprise`, même quand elle a moins de points. */
export function ecrire(texte: string, voulu: StyleEcrit, cadre: Cadre, vus?: number, vu: Omit<Vu, 'vus'> = {}): OffscreenCanvas {
	const style = serrer(texte, voulu, cadre);
	const compose = composer(texte, style, cadre);
	const place = placeDe(compose, cadre);
	const reduite = Math.min(1, COTE_MAX / place.largeur, COTE_MAX / place.hauteur);
	const [largeur, hauteur] = [Math.max(1, Math.round(place.largeur * reduite)), Math.max(1, Math.round(place.hauteur * reduite))];
	const points = echelle(cadre) * reduite;
	/** Une toile vide de la taille de l'image, qui se compte comme `compose`. */
	const neuve = () => {
		const c = new OffscreenCanvas(largeur, hauteur).getContext('2d')!;
		c.translate(largeur / 2, hauteur / 2);
		c.scale(points, points);
		c.translate(-compose.l / 2, -compose.h / 2);
		c.font = compose.police;
		return c;
	};
	const c = neuve();
	peindreLeFond(c, style, compose);
	const ecart = (style.interlettrage ?? 0) * style.taille;
	const lignes = morceaux(c, compose, ecart, { vus, ...vu });
	peindreLesCadres(c, style, lignes, compose.fond.arrondi);
	const { ombre, lueur } = style;
	if (!ombre && !lueur) {
		peindreLesLettres(c, style, lignes, ecart, neuve);
		return c.canvas;
	}
	// À part : une ombre se prend sur les lettres et leur contour ensemble, sinon elle se verrait à travers eux.
	const lettres = neuve();
	peindreLesLettres(lettres, style, lignes, ecart, neuve);
	c.resetTransform();
	const enPoints = style.taille * points;
	if (ombre) projeter(c, lettres.canvas, ombre.couleur, ombre.opacite, ombre.flou * enPoints, ombre.x * enPoints, ombre.y * enPoints);
	if (lueur) for (const halo of HALOS) projeter(c, lettres.canvas, lueur.couleur, lueur.force, halo * LUEUR * enPoints, 0, 0);
	c.drawImage(lettres.canvas, 0, 0);
	return c.canvas;
}

function peindreLeFond(c: Pinceau, { fond, taille }: StyleTexte, { l, h, lignes, fond: { arrondi, margeL, margeH } }: Compose): void {
	if (!fond) return;
	c.globalAlpha = fond.opacite;
	c.fillStyle = fond.couleur;
	c.beginPath();
	if (fond.par_ligne) {
		// D'un seul tracé : là où deux lignes se recouvrent, un fond translucide foncerait.
		for (const [rang, ligne] of lignes.entries()) if (ligne.l > 0) c.roundRect(ligne.x - margeL, rang * INTERLIGNE * taille, ligne.l + 2 * margeL, INTERLIGNE * taille + 2 * margeH, arrondi);
	} else c.roundRect(0, 0, l, h, arrondi);
	c.fill();
	c.globalAlpha = 1;
}

/** Derrière le mot qui se dit ; ou d'un seul tenant derrière tous ceux qui sont dits, quand ils le restent. */
function peindreLesCadres(c: Pinceau, { accent, taille, fond }: StyleEcrit, lignes: Morceau[][], arrondi: number): void {
	if (!accent?.cadre) return;
	c.fillStyle = accent.cadre;
	const marge = MARGE_MOT * taille;
	const cadre = (x: number, y: number, l: number, part: number) => {
		c.globalAlpha = part;
		c.beginPath();
		c.roundRect(x - marge, y - (MILIEU + HAUT_MOT / 2) * taille, l + 2 * marge, HAUT_MOT * taille, fond ? Math.min(arrondi, 0.3 * taille) : arrondi);
		c.fill();
	};
	for (const ligne of lignes) {
		const dits = ligne.filter(({ dit }) => dit > 0);
		if (dits.length === 0) continue;
		if (accent.reste) {
			const dernier = dits.at(-1)!;
			cadre(ligne[0].x, ligne[0].y, dernier.x + dernier.l * dernier.dit - ligne[0].x, Math.min(1, dits.length - 1 + dernier.dit));
		} else for (const { x, y, l, dit } of dits) cadre(x, y, l, dit);
	}
	c.globalAlpha = 1;
}

function peindreLesLettres(c: Pinceau, style: StyleEcrit, lignes: Morceau[][], ecart: number, neuve: () => Pinceau): void {
	const { contour, taille, accent } = style;
	const ecrits = lignes.flat();
	if (contour) {
		c.lineJoin = 'round';
		// La moitié du trait est sous les lettres.
		c.lineWidth = 2 * contour.epaisseur * taille;
		c.strokeStyle = contour.couleur;
		for (const un of ecrits) agrandir(c, style, un, () => {
			// Dans son cadre, le mot se détache sans contour.
			if (accent?.cadre) c.globalAlpha *= 1 - un.dit;
			tracer(c, un, ecart, (...ou) => c.strokeText(...ou));
		});
	}
	const remplir = (ou: Pinceau, un: Morceau, couleur: string) => {
		ou.fillStyle = couleur;
		tracer(ou, un, ecart, (...place) => ou.fillText(...place));
	};
	const nus = (ligne: Morceau[]) => ligne.filter(({ dit }) => !accent?.couleur || dit < 1);
	if (style.degrade) peindreEnDegrade(c, neuve(), style, lignes.map(nus), remplir);
	else for (const un of nus(ecrits)) agrandir(c, style, un, () => remplir(c, un, style.couleur));
	if (!accent?.couleur) return;
	const { couleur, reste } = accent;
	for (const un of ecrits) if (un.dit > 0) agrandir(c, style, un, () => {
		if (reste && un.dit < 1) {
			// Le mot se remplit, de gauche à droite.
			c.beginPath();
			c.rect(un.x - taille, un.y - 2 * taille, taille + un.l * un.dit, 3 * taille);
			c.clip();
		} else c.globalAlpha *= un.dit;
		remplir(c, un, couleur);
	});
}

/** Le dégradé se pose sur les lettres déjà peintes : écrit avec lui, un texte perd ses accents dans WebKit, qui le découpe à la hauteur que la police annonce. */
function peindreEnDegrade(c: Pinceau, lettres: Pinceau, style: StyleEcrit, lignes: Morceau[][], remplir: (ou: Pinceau, un: Morceau, couleur: string) => void): void {
	const { couleur, degrade, taille } = style;
	for (const ligne of lignes) {
		if (ligne.length === 0) continue;
		for (const un of ligne) agrandir(lettres, style, un, () => remplir(lettres, un, couleur));
		const [{ x, y }, dernier] = [ligne[0], ligne.at(-1)!];
		const teinte = lettres.createLinearGradient(0, y - MAJUSCULE * taille, 0, y);
		teinte.addColorStop(0, couleur);
		teinte.addColorStop(1, degrade!);
		lettres.save();
		lettres.globalCompositeOperation = 'source-atop';
		lettres.fillStyle = teinte;
		lettres.fillRect(x - taille, y - 2 * taille, dernier.x + dernier.l - x + 2 * taille, 3 * taille);
		lettres.resetTransform();
		c.save();
		c.resetTransform();
		c.drawImage(lettres.canvas, 0, 0);
		c.restore();
		// La ligne suivante repart d'une toile vide : ses accents touchent les jambages de celle-ci.
		lettres.globalCompositeOperation = 'source-over';
		lettres.clearRect(0, 0, lettres.canvas.width, lettres.canvas.height);
		lettres.restore();
	}
}

/** Le même trait, à la taille et à l'opacité de ce mot. */
function agrandir(c: Pinceau, { accent, taille }: StyleEcrit, { x, y, l, vu, dit }: Morceau, peindre: () => void): void {
	c.save();
	c.globalAlpha = vu;
	if (accent?.agrandi && dit > 0) {
		const fois = 1 + dit * Math.min(GRANDIT, (2 * EMPIETE * taille) / Math.max(l, 1));
		const [milieu, hauteur] = [x + l / 2, y - MILIEU * taille];
		c.translate(milieu, hauteur);
		c.scale(fois, fois);
		c.translate(-milieu, -hauteur);
	}
	peindre();
	c.restore();
}

/** D'un trait ; avec un écart, lettre à lettre : `letterSpacing` manque au WebKit de macOS 14. */
function tracer(c: Pinceau, { texte, x, y }: Morceau, ecart: number, poser: (texte: string, x: number, y: number) => void): void {
	if (ecart === 0) return poser(texte, x, y);
	for (const { debut, fin } of lettresDe(texte)) poser(texte.slice(debut, fin), debut === 0 ? x : x + large(c, texte.slice(0, debut), ecart) + ecart, y);
}

/** L'ombre seule : les lettres se posent hors de l'image, et leur ombre dedans. `filter` manque au WebKit de macOS 14. */
function projeter(c: Pinceau, lettres: OffscreenCanvas, couleur: string, opacite: number, flou: number, x: number, y: number): void {
	c.save();
	c.shadowColor = `${couleur}${Math.round(opacite * 255).toString(16).padStart(2, '0')}`;
	c.shadowBlur = flou;
	c.shadowOffsetX = lettres.width + x;
	c.shadowOffsetY = y;
	c.drawImage(lettres, -lettres.width, 0);
	c.restore();
}
