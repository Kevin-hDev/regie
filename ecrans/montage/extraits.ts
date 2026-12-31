// Quel média se voit, quand, et à quel instant de ce média. L'aperçu et l'export lisent les images d'ici, sans savoir ce qui est un
// plan et ce qui est posé par-dessus.
import type { Dessus } from '../plateforme/contrat/Dessus.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { bords, dureeTransition, finDuPlan, instantDe, instantDuMedia, mediaDe } from './temps.ts';

/** De `de` à `a`, non compris : en temps du montage, ou en rangs d'images. */
export type Duree = { de: number; a: number };
/** `de` et `a` comprennent les transitions, `place` non : c'est là qu'il commence. `cle` change dès que ses images changent.
 * `instant` : dans le média, pour un instant du montage. */
export type Extrait = Duree & { cle: string; media: Id; place: number; instant: (t: number) => number };
/** `passages` : du plan de ce rang au suivant, à cheval sur leur coupe. */
export type Extraits = { plans: Extrait[]; passages: (Duree | null)[]; dessus: Map<Id, Extrait> };

/** Rattrape les traces de calcul, 0,1 + 0,2 par exemple. */
const MARGE_S = 1e-6;
/** Passé la fin de son média, un plan en garde la dernière image : on s'arrête un rien avant. */
const AVANT_LA_FIN_S = 0.001;

export const dure = ({ de, a }: Duree, t: number): boolean => de <= t + MARGE_S && t + MARGE_S < a;
/** La première image à partir de cet instant. */
export const premiereImage = (t: number, ips: number): number => Math.ceil((t - MARGE_S) * ips);
export const dureeDuDessus = ({ debut_s, duree_s }: Dessus): Duree => ({ de: debut_s, a: debut_s + duree_s });

const connus = new WeakMap<Montage, Extraits>();
/** Calculés une fois : un montage ne change pas sur place, un nouveau le remplace. */
export function extraits(montage: Montage): Extraits {
	const deja = connus.get(montage);
	if (deja !== undefined) return deja;
	const calcules = { ...desPlans(montage), dessus: desDessus(montage) };
	connus.set(montage, calcules);
	return calcules;
}

const estPhoto = (montage: Montage, media: Id) => mediaDe(montage, media)?.genre === 'image';

function desPlans(montage: Montage): Omit<Extraits, 'dessus'> {
	const ips = montage.format.images_par_s;
	const places = bords(montage.plans, ips).map((image) => instantDe(image, ips));
	const passages = montage.plans.map((_, rang) => {
		const demiS = dureeTransition(montage, rang) / 2;
		return demiS > 0 ? { de: places[rang + 1] - demiS, a: places[rang + 1] + demiS } : null;
	});
	const plans = montage.plans.map((plan, rang) => {
		const [place, fin, photo] = [places[rang], places[rang + 1], estPhoto(montage, plan.media)];
		const bout = Math.max(finDuPlan(plan), mediaDe(montage, plan.media)?.mesures.duree_s ?? 0) - AVANT_LA_FIN_S;
		return {
			cle: ['plan', plan.id, plan.media, place, fin, plan.debut_s, plan.vitesse].join(' '), media: plan.media, place,
			de: passages[rang - 1]?.de ?? place, a: passages[rang]?.a ?? fin,
			// Pendant une transition, le plan se voit avant sa place ou après sa fin : il montre ce que son média a de plus, puis s'arrête.
			instant: (t: number) => (photo ? 0 : Math.max(0, Math.min(instantDuMedia(plan, place, t), bout))),
		};
	});
	return { plans, passages };
}

const desDessus = (montage: Montage): Extraits['dessus'] => new Map(montage.dessus.flatMap((un): [Id, Extrait][] => {
	const { id, debut_s, contenu } = un;
	if (contenu.sorte !== 'media') return [];
	const photo = estPhoto(montage, contenu.media);
	// La même milliseconde que pour un plan : 0,1, lu 0,0999, rendrait l'image d'avant.
	return [[id, { ...dureeDuDessus(un), cle: ['dessus', id, contenu.media, debut_s, contenu.depart_s].join(' '), media: contenu.media, place: debut_s, instant: (t) => (photo ? 0 : contenu.depart_s + Math.max(0, t - debut_s) + 0.001) }]];
}));
