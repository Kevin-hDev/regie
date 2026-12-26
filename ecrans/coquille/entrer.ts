// Mener le clavier dans l'écran : sur l'élément regardé ou choisi de sa liste, sinon sur son contenu, que les flèches font défiler.
import { useLayoutEffect, type RefObject } from 'react';

const ELEMENTS = ['[role="listbox"] [aria-current="true"]', '[role="listbox"] [aria-selected="true"]', '[role="listbox"] [tabindex="0"]'];

/** Rend de quoi arrêter d'attendre une liste qui n'est pas encore là. */
export function entrerDansEcran(corps: HTMLElement): () => void {
	const contenu = corps.querySelector('main');
	const rejoindre = () => {
		const element = ELEMENTS.map((lequel) => corps.querySelector<HTMLElement>(lequel)).find((trouve) => trouve !== null);
		element?.focus();
		return element !== undefined;
	};
	if (rejoindre()) return () => {};
	contenu?.focus({ preventScroll: true });
	// La liste arrive avec les données : elle reprend le focus, sauf si la personne l'a déjà mis ailleurs.
	const attente = new MutationObserver(() => { if (document.activeElement !== contenu || rejoindre()) attente.disconnect(); });
	attente.observe(corps, { childList: true, subtree: true });
	return () => attente.disconnect();
}

/** `partie` quitte l'écran avec le clavier dedans : il revient à la liste, au lieu de retomber en haut de la page. */
export function useRetourDansEcran(partie: RefObject<HTMLElement | null>): void {
	useLayoutEffect(() => {
		const element = partie.current!;
		const corps = element.closest('main')!.parentElement!;
		return () => {
			// Le reste de l'écran finit d'abord de se redessiner.
			if (element.contains(document.activeElement)) queueMicrotask(() => { if (document.activeElement === document.body) entrerDansEcran(corps); });
		};
	}, [partie]);
}
