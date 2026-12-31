// Espace lit et met en pause, quel que soit l'élément qui a le clavier ; Entrée active cet élément.
import { useEffect, useRef, type RefObject } from 'react';

/** Là où Espace garde son sens : on écrit, ou une fenêtre ou un menu est ouvert. */
export const ECRITS = 'textarea, input:not([type="range"], [type="checkbox"], [type="radio"], [type="button"], [type="file"]), [contenteditable]:not([contenteditable="false"])';
export const OUVERTS = 'dialog[open], [popover="auto"]:popover-open';

/** `lecture` : la zone qui se lit, quand elle peut être elle-même dans une fenêtre. */
export function useEspace(basculer: () => void, lecture?: RefObject<Element | null>): void {
	const dernier = useRef(basculer);
	dernier.current = basculer;
	useEffect(() => {
		// Pris avant l'élément qui a le clavier, à l'appui comme au relâchement : un bouton s'active au relâchement.
		let pris = false;
		const devant = (couche: Element) => !lecture?.current || !couche.contains(lecture.current);
		const surEspace = (evenement: KeyboardEvent) => {
			const { target, key, metaKey, ctrlKey, altKey, type, repeat } = evenement;
			if (key !== ' ') return;
			if (type === 'keydown') {
				pris = !metaKey && !ctrlKey && !altKey && target instanceof Element && target.closest(ECRITS) === null && ![...document.querySelectorAll(OUVERTS)].some(devant);
				if (pris && !repeat) dernier.current();
			}
			if (!pris) return;
			evenement.preventDefault();
			evenement.stopPropagation();
		};
		addEventListener('keydown', surEspace, true);
		addEventListener('keyup', surEspace, true);
		return () => {
			removeEventListener('keydown', surEspace, true);
			removeEventListener('keyup', surEspace, true);
		};
	}, [lecture]);
}
