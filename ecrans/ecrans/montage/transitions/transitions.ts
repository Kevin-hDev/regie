// Les transitions d'un montage : laquelle est choisie, où en poser une, et ce qu'il faut envoyer.
import { TRANSITION_MIN_S } from '../../../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import type { SorteTransition } from '../../../plateforme/contrat/SorteTransition.ts';
import type { Transition } from '../../../plateforme/contrat/Transition.ts';
import { bords, instantDe } from '../../../montage/temps.ts';
import { TABLE } from '../../../montage/transitions/table.ts';

export const SORTES_TRANSITION = Object.keys(TABLE) as SorteTransition[];
export const DUREE_DEPART_S = 0.4;
export const PAS_TRANSITION_S = TRANSITION_MIN_S;

const DEVANT = 'transition:';
/** Une transition appartient au plan d'avant sa coupe. */
export const idTransition = (plan: Id): Id => DEVANT + plan;
export const planDeTransition = (id: Id): Id | null => (id.startsWith(DEVANT) ? id.slice(DEVANT.length) : null);

export type CibleTransition = { genre: 'transition'; id: Id; plan: Plan; rang: number; /** L'instant de la coupe. */ debutS: number; finS: number };

/** Toutes, dans l'ordre de leurs coupes. Celle du dernier plan n'a pas de coupe. */
export function transitions({ plans, format: { images_par_s: ips } }: Montage): CibleTransition[] {
	const suite = bords(plans, ips);
	return plans.flatMap((plan, rang) => {
		if (plan.transition === null || rang === plans.length - 1) return [];
		const coupe = instantDe(suite[rang + 1], ips);
		return [{ genre: 'transition' as const, id: idTransition(plan.id), plan, rang, debutS: coupe, finS: coupe }];
	});
}
export const cibleTransition = (montage: Montage, id: Id): CibleTransition | null => transitions(montage).find((une) => une.id === id) ?? null;

export const poserTransition = (plan: Plan, transition: Transition | null): ChangementMontage => ({ quoi: 'poser_plan', plan: { ...plan, transition }, rang: null });

/** Sur la coupe la plus proche de `t` ; une coupe qui en a déjà une garde sa durée. null : il faut deux plans. */
export function poserSurCoupe(montage: Montage, t: number, sorte: SorteTransition): { changements: ChangementMontage[]; choisi: Id } | null {
	const { plans, format: { images_par_s: ips } } = montage;
	if (plans.length < 2) return null;
	const coupes = bords(plans, ips).slice(1, -1).map((image) => instantDe(image, ips));
	const rang = coupes.reduce((proche, coupe, ici) => (Math.abs(coupe - t) < Math.abs(coupes[proche] - t) ? ici : proche), 0);
	const plan = plans[rang];
	return { changements: [poserTransition(plan, { sorte, duree_s: plan.transition?.duree_s ?? DUREE_DEPART_S })], choisi: idTransition(plan.id) };
}

/** La même sorte et la même durée sur toutes les coupes. */
export const mettrePartout = ({ plans }: Montage, voulue: Transition): ChangementMontage[] => plans.slice(0, -1)
	.filter(({ transition }) => transition?.sorte !== voulue.sorte || transition.duree_s !== voulue.duree_s)
	.map((plan) => poserTransition(plan, { ...voulue }));
