// « Détacher le son » : le plan se tait, et le même son se pose dessous, sur une piste de voix.
import { nouvelId } from '../video/pistes/montage.ts';
import { mediaDe, places } from '../../montage/temps.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Montage } from '../../plateforme/contrat/Montage.ts';
import type { Partie } from '../../plateforme/contrat/Partie.ts';
import type { Voulu } from './pistes/gestes.ts';
import { pisteLibre } from './pistes/ouPoser.ts';

export type SansDetacher = 'sans_son' | 'deja_muet' | 'vitesse';

export function detacher(montage: Montage, id: Id, neufs: [son: Id, piste: Id] = [nouvelId(), nouvelId()]): Voulu | SansDetacher {
	const rang = montage.plans.findIndex((plan) => plan.id === id);
	const plan = montage.plans[rang];
	if (plan === undefined || mediaDe(montage, plan.media)?.mesures.codec_son == null) return 'sans_son';
	if (plan.muet) return 'deja_muet';
	// Une piste de voix ne se joue qu'à la vitesse 1 : détaché, le son ne suivrait plus l'image.
	if (plan.vitesse !== 1) return 'vitesse';
	const debut_s = places(montage.plans, montage.format.images_par_s)[rang];
	const libre = pisteLibre(montage, 'voix', debut_s, debut_s + plan.duree_s);
	const [neuf, neuve] = neufs;
	const son: Partie = { id: neuf, morceau: plan.media, debut_s, depart_s: plan.debut_s, duree_s: plan.duree_s, vitesse: 1, garder_hauteur: true, volume: plan.volume, fondu_debut_s: plan.fondu_debut_s, fondu_fin_s: plan.fondu_fin_s };
	return {
		geste: 'detacher', choisi: neuf,
		changements: [{ quoi: 'poser_plan', plan: { ...plan, muet: true }, rang: null }, ...(libre ? [] : [{ quoi: 'poser_piste' as const, id: neuve, sorte: 'voix' as const, coupee: false }]), { quoi: 'poser_son', piste: libre ?? neuve, son }],
	};
}
