// Un réglage du volet : montré pendant qu'il bouge, envoyé une fois lâché. Il se refait alors sur le montage du moment.
import { useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { useFinDeGeste } from '../../../composants/useFinDeGeste.ts';
import type { GesteMontage } from '../../../plateforme/contrat/GesteMontage.ts';
import { REFUS } from '../../../textes/pistesMontage.ts';
import type { EtatMontage } from '../useMontage.ts';
import type { Calcul } from './regler.ts';

type Reglage = (geste: GesteMontage, calcul: Calcul<keyof typeof REFUS>) => void;
export type Reglages = { /** Pendant qu'un curseur bouge. */ essayer: Reglage; /** D'un seul coup. */ faire: Reglage };

export function useReglages(montage: EtatMontage): Reglages {
	const dire = useAvis();
	const tenu = useRef<Parameters<Reglage> | null>(null);
	const faire: Reglage = (geste, calcul) => {
		tenu.current = null;
		const changements = calcul(montage.actuel().montage);
		if (typeof changements !== 'string') return montage.faire(geste, changements);
		montage.abandonner();
		dire(REFUS[changements], { erreur: true });
	};
	useFinDeGeste(() => { if (tenu.current !== null) faire(...tenu.current); });
	return {
		faire,
		essayer: (geste, calcul) => {
			tenu.current = [geste, calcul];
			const changements = calcul(montage.base.montage);
			// Refusé en chemin, le dernier état permis reste à l'écran ; le refus se dit en lâchant.
			if (typeof changements !== 'string') montage.essayer(changements);
		},
	};
}
