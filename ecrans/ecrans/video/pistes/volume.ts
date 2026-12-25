// Le volume par points : poser, déplacer, retirer, recouper, dans les bornes que le moteur accepte.
import { POINTS_VOLUME_MAX, POINTS_VOLUME_MIN, VOLUME_MAX_DB, VOLUME_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { PointVolume } from '../../../plateforme/contrat/PointVolume.ts';
import type { Volume } from '../../../plateforme/contrat/Volume.ts';
import { volumeA } from '../../../son/mixage.ts';

// Une ligne demande deux points ; le contrat ne donne que le plus grand nombre.
export const PAS_DB = 0.5;
const ECART_S = 0.05;
/** Au pas demandé, sans les traces de calcul (0,1 + 0,2) que le fichier garderait. */
export const auPas = (valeur: number, pas: number) => Math.round(Math.round(valeur / pas) * pas * 1e6) / 1e6;
export const borner = (valeur: number, min: number, max: number) => Math.max(min, Math.min(max, valeur));

/** Pose un point au volume qu'on entend déjà à cet instant. Rend null quand il n'y a plus de place. */
export function ajouterPoint(volume: Volume, t: number, dureeS: number): { volume: PointVolume[]; rang: number } | null {
	const instant = auPas(borner(t, 0, dureeS), 0.01);
	// Un volume constant devient une ligne : un point au début ou à la fin, et celui qu'on pose.
	const depart: PointVolume[] = typeof volume === 'number' ? [{ t: instant > ECART_S ? 0 : auPas(dureeS, 0.01), db: volume }] : volume;
	if (depart.length >= POINTS_VOLUME_MAX || depart.some((point) => Math.abs(point.t - instant) < ECART_S)) return null;
	const nouveau = { t: instant, db: auPas(volumeA(volume, instant), PAS_DB) };
	const points = [...depart, nouveau].sort((a, b) => a.t - b.t);
	return { volume: points, rang: points.indexOf(nouveau) };
}

/** Un point ne dépasse jamais ses voisins. */
export function deplacerPoint(points: PointVolume[], rang: number, t: number, db: number, dureeS: number): PointVolume[] {
	const min = rang === 0 ? 0 : points[rang - 1].t + ECART_S;
	const max = rang === points.length - 1 ? dureeS : points[rang + 1].t - ECART_S;
	return points.map((point, place) => (place === rang ? { t: auPas(borner(t, min, Math.max(min, max)), 0.01), db: auPas(borner(db, VOLUME_MIN_DB, VOLUME_MAX_DB), PAS_DB) } : point));
}

/** En dessous de deux points, le volume redevient constant. */
export function retirerPoint(points: PointVolume[], rang: number): Volume {
	const reste = points.filter((_, place) => place !== rang);
	return reste.length < POINTS_VOLUME_MIN ? reste[0].db : reste;
}

/** Le volume entre deux instants de la partie, compté depuis le premier. */
export function recouper(volume: Volume, de: number, a = Infinity): Volume {
	if (typeof volume === 'number') return volume;
	const bord = (t: number) => ({ t, db: auPas(volumeA(volume, t), 0.01) });
	const dedans = volume.filter(({ t }) => t >= de && t <= a);
	const points = [...(volume[0].t < de ? [bord(de)] : []), ...dedans, ...(volume.at(-1)!.t > a ? [bord(a)] : [])]
		.map(({ t, db }) => ({ t: auPas(t - de, 0.001), db }))
		.filter(({ t }, rang, tous) => rang === 0 || t > tous[rang - 1].t);
	return points.length < POINTS_VOLUME_MIN ? points[0].db : points;
}
