// Quand le contrôle change, un bouton qui avait le clavier peut disparaître, ou sa ligne changer de place : le clavier
// reste sur la même ligne au lieu de retomber en haut de la page.
import { useLayoutEffect, useRef, type RefObject } from 'react';

/** zone : ce qui contient les lignes, chacune avec son `data-cle` et un `tabIndex`. */
export function useClavierSuivi(zone: RefObject<HTMLElement | null>): void {
	const suivie = useRef<string | null>(null);
	const actuel = document.activeElement;
	const ligne = zone.current?.contains(actuel) ? actuel?.closest<HTMLElement>('[data-cle]') : null;
	if (ligne) suivie.current = ligne.dataset.cle ?? null;
	// Une feuille ouverte depuis la ligne garde le clavier le temps d'y répondre.
	else if (!actuel?.closest('dialog')) suivie.current = null;
	useLayoutEffect(() => {
		if (suivie.current === null || document.activeElement !== document.body) return;
		const retrouvee = zone.current?.querySelector<HTMLElement>(`[data-cle="${CSS.escape(suivie.current)}"]`);
		(retrouvee?.querySelector<HTMLElement>('.bouton, a') ?? retrouvee ?? document.querySelector('main'))?.focus();
	});
}
