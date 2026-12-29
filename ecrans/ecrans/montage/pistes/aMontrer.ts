// Quels plans et quels sons deviennent des boutons : ceux qu'on voit et qu'on peut viser. Les autres sont peints, sans bouton :
// 500 plans dans la largeur de l'écran font 2 pixels chacun, et la page ne se redessinerait plus à temps.
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Vue } from './echelle.ts';

export type Pose = { id: Id; debutS: number; finS: number };
export const ELEMENTS_MAX = 160;
const LARGE_PX = 6;

export function aMontrer(poses: Pose[], { deS, aS }: Vue, pxParS: number, gardes: ReadonlySet<Id | null>): ReadonlySet<Id> {
	const larges = poses.filter(({ debutS, finS }) => finS > deS && debutS < aS && (finS - debutS) * pxParS >= LARGE_PX);
	const retenus = larges.length <= ELEMENTS_MAX ? larges : larges.toSorted((a, b) => b.finS - b.debutS - (a.finS - a.debutS)).slice(0, ELEMENTS_MAX);
	return new Set([...retenus, ...poses.filter(({ id }) => gardes.has(id))].map(({ id }) => id));
}
