import { useSyncExternalStore } from 'react';

const TELEPHONE = matchMedia('(max-width: 600px)');
const TABLETTE = matchMedia('(min-width: 600.02px) and (max-width: 860px)');
const suivre = (requete: MediaQueryList) => (quand: () => void) => { requete.addEventListener('change', quand); return () => requete.removeEventListener('change', quand); };
const suivreTelephone = suivre(TELEPHONE);
const suivreTablette = suivre(TABLETTE);

export function useEcran(): { telephone: boolean; tablette: boolean } {
	return { telephone: useSyncExternalStore(suivreTelephone, () => TELEPHONE.matches), tablette: useSyncExternalStore(suivreTablette, () => TABLETTE.matches) };
}
