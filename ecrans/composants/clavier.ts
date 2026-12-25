// Quand un geste retire de l'écran ce qui a le clavier, le clavier passe à côté au lieu de retomber en haut de la page.
import { useLayoutEffect, useRef, type FocusEvent, type RefObject } from 'react';

type Cible = HTMLElement | null | undefined;

/** La même cible dans la ligne d'après, puis dans celle d'avant. */
export const chezLesVoisines = (ligne: Element, cible: string): Cible[] => [ligne.nextElementSibling, ligne.previousElementSibling].map((voisine) => voisine?.querySelector<HTMLElement>(cible));

/** À appeler avant le geste qui retire `partie` ; ce que ça rend, une fois le geste réussi. Le clavier va au premier des `suivants` encore là, sauf si la personne l'a emmené ailleurs. */
export function garderClavier(partie: Element, suivants: Cible[]): () => void {
	const dedans = partie.contains(document.activeElement);
	return () => {
		const actuel = document.activeElement;
		if (dedans && (actuel === document.body || partie.contains(actuel))) (suivants.find((suivant) => suivant?.isConnected) ?? document.querySelector('main'))?.focus();
	};
}

/** Pour une zone dont le contenu change de lui-même (un travail finit) : quand le bouton qui avait le clavier s'en va, le clavier passe à `premier`, ou au premier bouton de la zone.
    À poser sur la zone ; le composant qui l'appelle est celui que ces changements redessinent. */
export function useRelais(zone: RefObject<HTMLElement | null>, premier = 'button') {
	const tenait = useRef<Element | null>(null);
	useLayoutEffect(() => {
		if (tenait.current?.isConnected !== false) return;
		tenait.current = null;
		if (document.activeElement === document.body) (zone.current?.querySelector<HTMLElement>(premier) ?? zone.current?.querySelector('button'))?.focus();
	});
	return { onFocus: ({ target }: FocusEvent) => { tenait.current = target; }, onBlur: () => { tenait.current = null; } };
}
