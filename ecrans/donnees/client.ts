import { QueryClient } from '@tanstack/react-query';
import { ErreurRegie } from '../plateforme/plateforme.ts';

/** Deux reprises au plus, et seulement quand Régie dit que ça vaut la peine. */
export const reprendre = (echecs: number, erreur: Error): boolean => echecs < 2 && erreur instanceof ErreurRegie && erreur.reessayable;

export const creerClient = (): QueryClient => new QueryClient({
	defaultOptions: {
		// Rien ne vient d'Internet : sans « always », une coupure de réseau mettrait les lectures en pause.
		// Jamais périmé : `relecture.ts` dit seul quand relire.
		queries: { retry: reprendre, staleTime: Infinity, refetchOnWindowFocus: false, networkMode: 'always' },
	},
});
