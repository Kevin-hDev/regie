// Le clavier ne se perd pas sur les pistes : il suit le plan ou le son où il est, va sur celui qu'un geste vient de choisir, et
// passe au voisin quand le sien s'en va.
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import { cibleDe, cibles, voisin } from './gestes.ts';

const partis = (precedent: Montage, montage: Montage): Set<Id> => {
	const restent = new Set(cibles(montage).map(({ id }) => id));
	return new Set(cibles(precedent).flatMap(({ id }) => (restent.has(id) ? [] : [id])));
};

/** Rend celui qui a le clavier : il reste un bouton, même hors de la vue. */
export function useClavierSuit(montage: Montage, choisis: ReadonlySet<Id>): Id | null {
	const [ici, setIci] = useState<Id | null>(null);
	const avant = useRef({ montage, choisis });
	useEffect(() => {
		const surFocus = ({ target }: FocusEvent) => setIci((target as Element).closest<HTMLElement>('.pistes-montage [data-partie]')?.dataset.partie ?? null);
		document.addEventListener('focusin', surFocus);
		return () => document.removeEventListener('focusin', surFocus);
	}, []);
	useLayoutEffect(() => {
		const { montage: precedent, choisis: choisisAvant } = avant.current;
		avant.current = { montage, choisis };
		if (ici === null) return;
		const [seul] = choisis.size === 1 ? choisis : [];
		// Resté seul d'un groupe, il ne vient pas d'être choisi.
		const vise = seul !== undefined && !choisisAvant.has(seul) ? seul : cibleDe(montage, ici) !== null ? ici : voisin(precedent, ici, partis(precedent, montage));
		if (vise !== ici) return setIci(vise);
		const bouton = document.querySelector<HTMLElement>(`.pistes-montage [data-partie="${CSS.escape(ici)}"]`);
		// Ailleurs, il a été emmené exprès.
		const perdu = document.activeElement === document.body || document.activeElement?.closest('[data-partie]') != null;
		if (perdu && document.activeElement !== bouton) bouton?.focus({ preventScroll: true });
	});
	return ici;
}
