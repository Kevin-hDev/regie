import { useSyncExternalStore } from 'react';

const jusqua = (largeur: number) => {
	const requete = matchMedia(`(max-width: ${largeur}px)`);
	const suivre = (quand: () => void) => { requete.addEventListener('change', quand); return () => requete.removeEventListener('change', quand); };
	return (): boolean => useSyncExternalStore(suivre, () => requete.matches);
};

/** En dessous, la barre passe devant l'écran au lieu de le pousser. */
export const useEtroit = jusqua(860);
/** En dessous, une barre d'outils chargée n'a plus la place de son titre et de sa recherche. */
export const useSerre = jusqua(960);
