// Le temps du montage, compté en images : les places s'additionnent sans jamais dériver. Le même calcul que
// `crates/commandes/src/montages/temps.rs`.
import { PARTIE_MIN_S } from '../plateforme/contrat/bornes.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../plateforme/contrat/MediaMontage.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import type { Plan } from '../plateforme/contrat/Plan.ts';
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

/** Celle des plans ; sans plan, la fin du dernier son, texte ou image. */
export function dureeDe({ format, plans, pistes, dessus }: Montage, dureeMedia: (id: Id) => number): number {
	if (plans.length > 0) return instantDe(bords(plans, format.images_par_s).at(-1)!, format.images_par_s);
	const sons = pistes.flatMap(({ parties }) => parties).map((son) => finDe(son, dureeMedia(son.morceau), Infinity));
	return [...sons, ...dessus.map(({ debut_s, duree_s }) => debut_s + duree_s)].reduce((fin, une) => Math.max(fin, une), 0);
}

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
