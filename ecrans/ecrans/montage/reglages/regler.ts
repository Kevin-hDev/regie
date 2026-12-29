// Ce qu'un réglage change au montage. Chacun repart du montage qu'on lui donne et n'y touche que son propre champ : ce qu'une IA a
// changé entre-temps, dans le même plan ou ailleurs, reste.
import type { CadragePlan } from '../../../plateforme/contrat/CadragePlan.ts';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { FormatMontage } from '../../../plateforme/contrat/FormatMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import type { Proportions } from '../../../plateforme/contrat/Proportions.ts';
import type { Rayon } from '../../../plateforme/contrat/Rayon.ts';
import type { REFUS } from '../../../textes/pistesMontage.ts';
import { modifier } from '../../video/pistes/montage.ts';
import { auPas } from '../../video/pistes/volume.ts';
import { surLesSons } from '../pistes/sonsDe.ts';

/** Rien à changer, ou plus rien à régler : une liste vide. */
export type Calcul<Refus extends string = never> = (montage: Montage) => ChangementMontage[] | Refus;

export const PROPORTIONS: Proportions[] = ['9:16', '4:5', '1:1', '16:9'];

const pareils = (un: unknown, autre: unknown) => JSON.stringify(un) === JSON.stringify(autre);

export const reglerPlan = (id: Id, change: (plan: Plan) => Partial<Plan>): Calcul => ({ plans }) => {
	const avant = plans.find((plan) => plan.id === id);
	if (avant === undefined) return [];
	const plan = { ...avant, ...change(avant) };
	return pareils(avant, plan) ? [] : [{ quoi: 'poser_plan', plan, rang: null }];
};
/** La durée et les points du volume, comptés depuis le début du plan, suivent l'image. Le moteur ne change jamais une vitesse seul. */
export const aVitesse = (vitesse: number) => ({ vitesse: avant, duree_s, volume }: Plan) => {
	const suivre = (s: number) => (s * avant) / vitesse;
	const points = typeof volume === 'number' ? volume : volume.map((point) => ({ ...point, t: Math.round(suivre(point.t) * 1000) / 1000 }));
	// 0,92 × 1,25 traîne une trace de calcul que le moteur ne relit pas : à une demi-image près, il compterait une image de moins.
	return { vitesse, duree_s: auPas(suivre(duree_s), 1e-6), volume: points };
};
export const reglerCadrage = (id: Id, change: (cadrage: CadragePlan) => Partial<CadragePlan>): Calcul => reglerPlan(id, ({ cadrage }) => ({ cadrage: { ...cadrage, ...change(cadrage) } }));

export const reglerSon = (id: Id, sorte: Rayon, changement: Partial<Omit<Partie, 'id'>>): Calcul<keyof typeof REFUS> => (montage) => {
	const fait = surLesSons(montage, sorte, (pistes, cadre) => modifier(pistes, id, changement, cadre));
	return typeof fait === 'string' ? fait : fait.changements;
};

export const reglerFormat = (changement: Partial<FormatMontage>): Calcul => ({ format: avant }) => {
	const format = { ...avant, ...changement };
	return pareils(avant, format) ? [] : [{ quoi: 'format', format }];
};
