// Tirer un plan : son milieu change sa place dans la suite, ses bouts le raccourcissent.
import { borner, auPas, recouper } from '../../video/pistes/volume.ts';
import { coller } from '../../video/pistes/tirer.ts';
import { bords, imageDe, instantDe, mediaDe, plusCourt } from '../../../montage/temps.ts';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';

/** Son rang quand on tient son début à `debutS` : celui qui le poserait au plus près de là où on le tient. */
export function rangVise(durees: number[], rang: number, debutS: number): number {
	let [vise, place] = [0, 0];
	durees.forEach((duree, ici) => {
		if (ici === rang) return;
		if (debutS > place + duree / 2) vise += 1;
		place += duree;
	});
	return vise;
}

/** `mediaS` : la durée du fichier, Infinity pour une photo. S'arrête à la plus courte durée et au bout du fichier. */
export function rogner(plan: Plan, bord: 'debut' | 'fin', ecartS: number, mediaS: number, ips: number): Plan {
	const [longueur, min, ecart] = [imageDe(plan.duree_s, ips), plusCourt(ips), imageDe(ecartS, ips)];
	if (bord === 'fin') {
		const reste = Math.max(longueur, Math.floor(((mediaS - plan.debut_s) / plan.vitesse) * ips + 1e-6));
		const duree_s = instantDe(borner(longueur + ecart, min, reste), ips);
		return { ...plan, duree_s, volume: recouper(plan.volume, 0, duree_s) };
	}
	const photo = mediaS === Infinity;
	const passe = borner(ecart, photo ? -Infinity : -Math.floor((plan.debut_s / plan.vitesse) * ips + 1e-6), longueur - min);
	const passeS = instantDe(passe, ips);
	return { ...plan, debut_s: photo ? plan.debut_s : auPas(Math.max(0, plan.debut_s + passeS * plan.vitesse), 1e-6), duree_s: instantDe(longueur - passe, ips), volume: recouper(plan.volume, passeS) };
}

export const dureeDuFichier = (montage: Montage, media: Id): number => { const trouve = mediaDe(montage, media); return trouve === undefined || trouve.genre === 'image' ? Infinity : trouve.mesures.duree_s; };

export type PrisePlan = 'corps' | 'debut' | 'fin';
export const GESTES_PLAN: Record<PrisePlan, GesteMontage> = { corps: 'deplacer', debut: 'raccourcir', fin: 'raccourcir' };
export type TiragePlan = { id: Id; prise: PrisePlan; ecartS: number; /** Là où un bout s'arrête de lui-même. */ aimants: number[]; seuilS: number };

/** Ce que le tirage change au montage donné ; rien si le plan n'y est plus, ou s'il revient à sa place. */
export function tirerPlan(montage: Montage, { id, prise, ecartS, aimants, seuilS }: TiragePlan): ChangementMontage[] {
	const { plans, format: { images_par_s: ips } } = montage;
	const rang = plans.findIndex((plan) => plan.id === id);
	if (rang === -1) return [];
	const plan = plans[rang];
	const [debut, fin] = bords(plans, ips).slice(rang, rang + 2).map((image) => instantDe(image, ips));
	if (prise === 'corps') {
		const vise = rangVise(plans.map(({ duree_s }) => duree_s), rang, debut + ecartS);
		return vise === rang ? [] : [{ quoi: 'poser_plan', plan, rang: vise }];
	}
	const bout = prise === 'debut' ? debut : fin;
	const suivant = rogner(plan, prise, coller(bout + ecartS, aimants, seuilS) - bout, dureeDuFichier(montage, plan.media), ips);
	return suivant.debut_s === plan.debut_s && suivant.duree_s === plan.duree_s ? [] : [{ quoi: 'poser_plan', plan: suivant, rang: null }];
}
