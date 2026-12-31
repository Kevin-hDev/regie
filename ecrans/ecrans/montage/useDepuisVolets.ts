// Amener sur les pistes ce qu'on tire d'un volet. La fenêtre reçoit déjà les fichiers du bureau : on suit la souris nous-mêmes.
import { useRef, type RefObject } from 'react';
import { useTirer } from '../../composants/useTirer.ts';
import { SEUIL_COLLE_PX } from '../video/pistes/PistesMusique.tsx';
import { cibles } from './pistes/gestes.ts';
import { ouPoser, type Apporte, type Place } from './pistes/ouPoser.ts';
import type { Zoom } from './pistes/useZoom.ts';
import type { EtatMontage } from './useMontage.ts';

const dans = ({ left, right, top, bottom }: DOMRect, x: number, y: number) => x >= left && x <= right && y >= top && y <= bottom;

export function useDepuisVolets({ vu: { montage }, aimant, ajouter }: EtatMontage, instant: () => number) {
	/** Rempli par les pistes, quand il y en a. */
	const viser = useRef<((x: number, y: number, apporte: Apporte) => number | null) | null>(null);
	const { tirage, prendre } = useTirer<Apporte>((apporte, cible) => ajouter([apporte.ajout], Number(cible)), (x, y, apporte) => {
		// Un montage encore vide n'a pas de pistes, mais la place où elles seront.
		const vide = viser.current === null && document.elementFromPoint(x, y)?.closest('.pistes-vides');
		const instantS = vide ? 0 : viser.current?.(x, y, apporte) ?? null;
		return instantS === null ? null : String(instantS);
	});
	const place: Place | null = tirage === null || tirage.sur === null ? null : ouPoser(montage, tirage.objet, Number(tirage.sur), [], 0);
	const viserDans = (cadre: RefObject<HTMLElement | null>, { porteeS, pxParS }: Pick<Zoom, 'porteeS' | 'pxParS'>) => (x: number, y: number, apporte: Apporte): number | null => {
		const rail = cadre.current?.querySelector('.rail')?.getBoundingClientRect();
		if (rail === undefined || !dans(cadre.current!.getBoundingClientRect(), x, y)) return null;
		const aimants = aimant ? [0, instant(), ...cibles(montage).flatMap(({ debutS, finS }) => [debutS, finS])] : [];
		return ouPoser(montage, apporte, ((x - rail.left) / rail.width) * porteeS, aimants, aimant ? SEUIL_COLLE_PX / pxParS : 0).instantS;
	};
	return { tirage, prendre, viser, /** Où ce qu'on tient se poserait. */ place, viserDans };
}
export type DepuisVolets = ReturnType<typeof useDepuisVolets>;
