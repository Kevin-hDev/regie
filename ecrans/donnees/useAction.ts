import { useMutation } from '@tanstack/react-query';
import { useCallback } from 'react';
import type { Action } from '../plateforme/contrat/Action.ts';
import { usePlateforme } from '../plateforme/contexte.tsx';
import type { Donnees } from '../plateforme/plateforme.ts';

export type Agir = <T extends Action['type']>(action: Extract<Action, { type: T }>) => Promise<Donnees<T>>;

/** Fait une action. Rien à relire à la main : Régie annonce ce qui a changé. `agir` rejette une ErreurRegie. */
export function useAction(): { agir: Agir; enCours: boolean } {
	const plateforme = usePlateforme();
	const { mutateAsync, isPending } = useMutation({ mutationFn: (action: Action) => plateforme.agir(action) });
	const agir = useCallback((action: Action) => mutateAsync(action), [mutateAsync]) as Agir;
	return { agir, enCours: isPending };
}
