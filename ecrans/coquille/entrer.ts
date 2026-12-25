// Mener le clavier dans l'écran : sur l'élément choisi de sa liste, sinon sur son contenu, que les flèches font défiler.
const ELEMENTS = ['[role="listbox"] [aria-selected="true"]', '[role="listbox"] [tabindex="0"]'];

/** Rend de quoi arrêter d'attendre une liste qui n'est pas encore là. */
export function entrerDansEcran(corps: HTMLElement): () => void {
	const contenu = corps.querySelector('main');
	const rejoindre = () => {
		const element = corps.querySelector<HTMLElement>(ELEMENTS[0]) ?? corps.querySelector<HTMLElement>(ELEMENTS[1]);
		element?.focus();
		return element !== null;
	};
	if (rejoindre()) return () => {};
	contenu?.focus({ preventScroll: true });
	// La liste arrive avec les données : elle reprend le focus, sauf si la personne l'a déjà mis ailleurs.
	const attente = new MutationObserver(() => { if (document.activeElement !== contenu || rejoindre()) attente.disconnect(); });
	attente.observe(corps, { childList: true, subtree: true });
	return () => attente.disconnect();
}
