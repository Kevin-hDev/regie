// Le temps du montage, compté en images : les places s'additionnent sans jamais dériver. Le même calcul que
// `crates/commandes/src/montages/temps.rs`.
import { MONTAGE_MAX_S, PARTIE_MIN_S } from '../plateforme/contrat/bornes.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { finDe } from '../son/mixage.ts';

export const imageDe = (t: number, ips: number): number => Math.round(t * ips);
export const instantDe = (n: number, ips: number): number => n / ips;
/** L'image qu'on voit à cet instant : la dernière commencée. La marge rattrape les traces de calcul, 0,1 + 0,2 par exemple. */
export const imageVue = (t: number, ips: number): number => Math.floor(t * ips + 1e-6);

/** Le plus court qu'un plan ou un son puisse durer, en images. */
export const plusCourt = (ips: number): number => Math.ceil(PARTIE_MIN_S * ips);
/** Une durée, en nombre entier d'images. */
export const calee = (dureeS: number, ips: number): number => instantDe(Math.max(imageDe(dureeS, ips), plusCourt(ips)), ips);

export const mediaDe = ({ medias }: Montage, id: Id): MediaMontage | undefined => medias.find((media) => media.id === id);

/** Où commence chaque plan, en images, et où finit le dernier. */
export function bords(plans: Plan[], ips: number): number[] {
	const rendus = [0];
	for (const { duree_s } of plans) rendus.push(rendus.at(-1)! + imageDe(duree_s, ips));
	return rendus;
}

export const places = (plans: Plan[], ips: number): number[] => bords(plans, ips).slice(0, -1).map((image) => instantDe(image, ips));

export const finDesPlans = ({ format: { images_par_s: ips }, plans }: Montage): number => instantDe(bords(plans, ips).at(-1)!, ips);

const plusTard = (fins: number[], depart = 0): number => fins.reduce((fin, une) => Math.max(fin, une), depart);
const finsDes = (montage: Montage, musique: boolean, dureeMedia: (id: Id) => number): number[] =>
	montage.pistes.filter(({ sorte }) => (sorte === 'musique') === musique).flatMap(({ parties }) => parties.map((son) => finDe(son, dureeMedia(son.morceau), Infinity)));
/** Une musique sans plan, voix ni bruitage à accompagner. Un texte posé dessus ne la coupe pas. */
export const musiqueSeule = ({ plans, pistes }: Montage): boolean => plans.length === 0 && pistes.every(({ sorte, parties }) => sorte === 'musique' || parties.length === 0);

/**
 * La fin du dernier plan, de la voix, des bruitages, des textes ou des images : poser une image ne raccourcit jamais ce qui était là.
 * La musique accompagne : elle s'arrête avec le reste, et ne compte que sans rien à accompagner.
 */
export function dureeDe(montage: Montage, dureeMedia: (id: Id) => number): number {
	const ips = montage.format.images_par_s;
	const plans = finDesPlans(montage);
	const reste = [...finsDes(montage, false, dureeMedia), ...montage.dessus.map(({ debut_s, duree_s }) => debut_s + duree_s)];
	const finS = plusTard(musiqueSeule(montage) ? [...reste, ...finsDes(montage, true, dureeMedia)] : reste, plans);
	// Un son qui déborde des plans de moins d'une image n'en ajoute pas une, qui serait noire.
	if (plans > 0 && finS - plans < 1 / ips - 1e-6) return plans;
	// Un nombre entier d'images, sans couper le bout d'un son. La marge rattrape les traces de calcul.
	return Number.isFinite(finS) ? instantDe(Math.max(0, Math.ceil(finS * ips - 1e-6)), ips) : finS;
}

/** Jusqu'où peut aller un son de cette sorte : la musique s'arrête avec le reste, les autres font durer le montage. */
export function limiteDe(montage: Montage, sorte: Rayon): number {
	const mesuree = dureeMesuree(montage);
	return sorte !== 'musique' || musiqueSeule(montage) ? MONTAGE_MAX_S : dureeDe(montage, mesuree);
}

/** Où commence un son posé à `t` : une musique posée là où tout s'arrête ne s'entendrait pas, elle part du début. */
export const departDuSon = (montage: Montage, sorte: Rayon, t: number): number => (sorte === 'musique' && t + PARTIE_MIN_S > limiteDe(montage, sorte) ? 0 : t);

/** Celle que le moteur a mesurée. Un fichier inconnu ne dure rien. */
export const dureeMesuree = (montage: Montage) => (id: Id): number => mediaDe(montage, id)?.mesures.duree_s ?? 0;

/** À la place exacte d'une coupe, le plan de droite. */
export function planA({ format, plans }: Montage, t: number): { plan: Plan; rang: number; place: number } | null {
	const ips = format.images_par_s;
	const image = imageVue(t, ips);
	const suite = bords(plans, ips);
	const rang = suite.findLastIndex((bord) => bord <= image);
	return rang === -1 || rang >= plans.length ? null : { plan: plans[rang], rang, place: instantDe(suite[rang], ips) };
}

/** `rang` va de 0, avant le premier plan, au nombre de plans, après le dernier. À mi-chemin, la première des deux. */
export function coupeProche({ format, plans }: Montage, t: number): { rang: number; place: number } {
	const ips = format.images_par_s;
	const suite = bords(plans, ips);
	const rang = suite.reduce((proche, bord, ici) => (Math.abs(bord - t * ips) < Math.abs(suite[proche] - t * ips) ? ici : proche), 0);
	return { rang, place: instantDe(suite[rang], ips) };
}

/** On montre la dernière image du média qui ne dépasse pas cet instant. La milliseconde évite que 0,1, lu 0,0999, rende celle d'avant. */
export const instantDuMedia = (plan: Plan, place: number, t: number): number => plan.debut_s + (t - place) * plan.vitesse + 0.001;

/** Où un plan s'arrête dans son média. */
export const finDuPlan = ({ debut_s, duree_s, vitesse }: Plan): number => debut_s + duree_s * vitesse;

/** Celle entre le plan `rang` et le suivant, à cheval sur leur coupe. Elle ne dépasse aucun des deux. */
export const dureeTransition = ({ plans }: Montage, rang: number): number => (rang + 1 < plans.length ? Math.min(plans[rang].transition?.duree_s ?? 0, plans[rang].duree_s, plans[rang + 1].duree_s) : 0);
