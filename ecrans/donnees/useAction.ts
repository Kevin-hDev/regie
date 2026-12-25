import { useCallback, useState } from 'react';
import type { Action } from '../plateforme/contrat/Action.ts';
import { usePlateforme } from '../plateforme/contexte.tsx';
import type { Donnees } from '../plateforme/plateforme.ts';

export type Agir = <T extends Action['type']>(action: Extract<Action, { type: T }>) => Promise<Donnees<T>>;

/** Fait une action, une seule fois : rejouée, une écriture pourrait se faire deux fois. Rien à relire à la main : Régie annonce ce qui a changé. `agir` rejette une ErreurRegie. */
export function useAction(): { agir: Agir; enCours: boolean } {
	const plateforme = usePlateforme();
	// Compté ici, dans le geste même : useMutation ne le dit qu'un instant après, et une lettre tapée entre les deux se perdait.
	const [enRoute, setEnRoute] = useState(0);
	const agir = useCallback((action: Action) => {
		setEnRoute((avant) => avant + 1);
		return plateforme.agir(action).finally(() => setEnRoute((avant) => avant - 1));
	}, [plateforme]) as Agir;
	return { agir, enCours: enRoute > 0 };
}
