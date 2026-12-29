// Cadrer un plan à la main : où tombent ses coins, et ce qu'il devient quand on le tire, l'agrandit ou en enlève un bord.
// Tout se compte en part du cadre, comme dans `cadrage.ts`.
import { coller } from '../ecrans/video/pistes/tirer.ts';
import { borner } from '../ecrans/video/pistes/volume.ts';
import { COUPES_OPPOSEES_MAX, COUPE_MAX, DECALAGE_PLAN_MAX, ZOOM_PLAN_MAX, ZOOM_PLAN_MIN } from '../plateforme/contrat/bornes.ts';
import type { CadragePlan } from '../plateforme/contrat/CadragePlan.ts';
import type { Coupe } from '../plateforme/contrat/Coupe.ts';
import { cadrage, type Taille } from './cadrage.ts';

export type Point = readonly [x: number, y: number];
export type Bord = keyof Coupe;
export const SANS_COUPE: Coupe = { gauche: 0, haut: 0, droite: 0, bas: 0 };

const arrondi = (valeur: number) => Math.round(valeur * 1e4) / 1e4;

/** Les quatre coins du plan, dans l'ordre où on en fait le tour. */
export function coins(plan: CadragePlan, source: Taille, cadre: Taille): Point[] {
	const { matrice: [a, b, c, d, e, f] } = cadrage(plan, source, cadre);
	return ([[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]] as const).map(([u, v]) => [(a * u + c * v + e) / cadre.l, (b * u + d * v + f) / cadre.h]);
}
/** Le plus petit rectangle droit qui les contient : c'est lui qui se colle aux bords du cadre. */
export function etendue(points: Point[]): { gauche: number; droite: number; haut: number; bas: number } {
	const [x, y] = [points.map(([un]) => un), points.map(([, un]) => un)];
	return { gauche: Math.min(...x), droite: Math.max(...x), haut: Math.min(...y), bas: Math.max(...y) };
}

/** Le plan tiré de `dx`, `dy`. Son centre et ses bords se collent à ceux du cadre ; un seuil de 0 : rien ne colle. */
export function deplace({ x, y }: CadragePlan, points: Point[], [dx, dy]: Point, [seuilX, seuilY]: Point): Pick<CadragePlan, 'x' | 'y'> {
	const { gauche, droite, haut, bas } = etendue(points);
	const axe = (centre: number, delta: number, debut: number, fin: number, seuil: number) => borner(arrondi(coller(centre + delta, [0, centre - debut, centre + 1 - fin], seuil)), -DECALAGE_PLAN_MAX, DECALAGE_PLAN_MAX);
	return { x: axe(x, dx, gauche, droite, seuilX), y: axe(y, dy, haut, bas, seuilY) };
}

/** Un coin tiré : le plan grandit de `rapport` autour de son centre. Il s'arrête à 100 %, et quand un de ses bords touche le cadre. */
export function agrandi({ zoom, x, y }: CadragePlan, points: Point[], rapport: number, seuil: number): Pick<CadragePlan, 'zoom'> {
	const { gauche, droite, haut, bas } = etendue(points);
	const contacts = ([[x, (droite - gauche) / 2], [y, (bas - haut) / 2]] as const).flatMap(([centre, moitie]) => [0.5 + centre, 0.5 - centre].map((jusquaBord) => (zoom * jusquaBord) / moitie));
	return { zoom: borner(arrondi(coller(zoom * rapport, [1, ...contacts.filter((contact) => contact > 0)], seuil)), ZOOM_PLAN_MIN, ZOOM_PLAN_MAX) };
}

const EN_FACE: Record<Bord, Bord> = { gauche: 'droite', droite: 'gauche', haut: 'bas', bas: 'haut' };
export const coupeMax = (coupe: Coupe, bord: Bord): number => Math.min(COUPE_MAX, arrondi(COUPES_OPPOSEES_MAX - coupe[EN_FACE[bord]]));
/** Seul ce bord change : les trois autres restent ceux du montage au moment où le geste part. */
export const couperBord = (coupe: Coupe, bord: Bord, valeur: number): Coupe => ({ ...coupe, [bord]: borner(arrondi(valeur), 0, coupeMax(coupe, bord)) });
/** Sur une image retournée, le bord qu'on voit à gauche est le droit du fichier. */
export const bordDuFichier = (vu: Bord, miroir: boolean): Bord => (miroir && (vu === 'gauche' || vu === 'droite') ? EN_FACE[vu] : vu);

/** Le curseur du zoom : autant de chemin pour doubler que pour réduire de moitié, et 100 % au milieu. */
export const cranDuZoom = (zoom: number): number => 100 * Math.log10(zoom);
export const zoomDuCran = (cran: number): number => Math.round(10 ** (cran / 100) * 100) / 100;
/** Entre −180 et 180 : une IA peut avoir écrit 270. */
export const enDemiTours = (rotation: number): number => (Math.abs(rotation) <= 180 ? rotation : rotation - Math.sign(rotation) * 360);

/** L'image entière et droite, le temps de choisir ce qu'on en garde. Retournée, elle le reste : on la reconnaît. */
export const enEntier = ({ miroir }: CadragePlan): CadragePlan => ({ mode: 'tout_montrer', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir, coupe: SANS_COUPE });
