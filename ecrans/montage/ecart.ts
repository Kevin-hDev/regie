// Un geste sur les sons rend toutes les pistes ; on n'envoie au moteur que ce qui y a changé.
import type { ChangementMontage } from '../plateforme/contrat/ChangementMontage.ts';
import type { PisteMontage } from '../plateforme/contrat/PisteMontage.ts';

const sonsDe = (pistes: PisteMontage[]) => new Map(pistes.flatMap(({ id: piste, parties }) => parties.map((son) => [son.id, { piste, son }] as const)));

/** Une piste vidée ne se dit pas : le moteur la retire de lui-même. */
export function ecart(avant: PisteMontage[], apres: PisteMontage[]): ChangementMontage[] {
	const [connues, anciens, nouveaux] = [new Map(avant.map((piste) => [piste.id, piste])), sonsDe(avant), sonsDe(apres)];
	const pistes = apres.filter(({ id, sorte, coupee }) => connues.get(id)?.sorte !== sorte || connues.get(id)?.coupee !== coupee);
	const poses = [...nouveaux.values()].filter(({ piste, son }) => {
		const ancien = anciens.get(son.id);
		// Un même son écrit dans un autre ordre passerait pour changé : il se reposerait à l'identique, sans dommage.
		return ancien?.piste !== piste || (ancien.son !== son && JSON.stringify(ancien.son) !== JSON.stringify(son));
	});
	return [
		...pistes.map(({ id, sorte, coupee }) => ({ quoi: 'poser_piste', id, sorte, coupee }) as const),
		...[...anciens.keys()].filter((id) => !nouveaux.has(id)).map((id) => ({ quoi: 'retirer_son', id }) as const),
		...poses.map((pose) => ({ quoi: 'poser_son', ...pose }) as const),
	];
}
