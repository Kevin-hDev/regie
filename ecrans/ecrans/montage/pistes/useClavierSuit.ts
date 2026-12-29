// Le clavier ne se perd pas sur les pistes : il suit le plan ou le son où il est, va sur celui qu'un geste vient de choisir, et
// passe au voisin quand le sien s'en va.
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { cibleDe, voisin } from './gestes.ts';

/** Rend celui qui a le clavier : il reste un bouton, même hors de la vue. */
export function useClavierSuit(montage: Montage, choisi: Id | null): Id | null {
	const [ici, setIci] = useState<Id | null>(null);
	const avant = useRef({ montage, choisi });
	useEffect(() => {
		const surFocus = ({ target }: FocusEvent) => setIci((target as Element).closest<HTMLElement>('.pistes-montage [data-partie]')?.dataset.partie ?? null);
		document.addEventListener('focusin', surFocus);
		return () => document.removeEventListener('focusin', surFocus);
	}, []);
	useLayoutEffect(() => {
		const { montage: precedent, choisi: choisiAvant } = avant.current;
		avant.current = { montage, choisi };
		if (ici === null) return;
		const vise = choisi !== null && choisi !== choisiAvant ? choisi : cibleDe(montage, ici) === null ? voisin(precedent, ici) : ici;
		if (vise !== ici) return setIci(vise);
		const bouton = document.querySelector<HTMLElement>(`.pistes-montage [data-partie="${CSS.escape(ici)}"]`);
		// Ailleurs, il a été emmené exprès.
		const perdu = document.activeElement === document.body || document.activeElement?.closest('[data-partie]') != null;
		if (perdu && document.activeElement !== bouton) bouton?.focus({ preventScroll: true });
	});
	return ici;
}
