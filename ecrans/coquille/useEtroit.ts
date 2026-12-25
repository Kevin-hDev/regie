import { useSyncExternalStore } from 'react';

/** En dessous, la barre passe devant l'écran au lieu de le pousser. */
const ETROIT = matchMedia('(max-width: 860px)');
const suivre = (quand: () => void) => { ETROIT.addEventListener('change', quand); return () => ETROIT.removeEventListener('change', quand); };

export const useEtroit = (): boolean => useSyncExternalStore(suivre, () => ETROIT.matches);
