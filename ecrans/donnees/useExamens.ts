// Ce que Régie sait de chaque fichier montré à la boîte à outils, lu d'un coup pour décider quels outils valent.
import { useQueries } from '@tanstack/react-query';
import { usePlateforme } from '../plateforme/contexte.tsx';
import type { Cible } from '../plateforme/contrat/Cible.ts';
import type { FichierExamine } from '../plateforme/contrat/FichierExamine.ts';
import type { ErreurRegie } from '../plateforme/plateforme.ts';
import { cleDe } from './cles.ts';

export type Examen = { cible: Cible; fichier: FichierExamine | undefined; erreur: ErreurRegie | null; reessayer: () => void };

export function useExamens(cibles: Cible[]): Examen[] {
	const plateforme = usePlateforme();
	const lus = useQueries({
		queries: cibles.map((fichier) => ({
			queryKey: cleDe({ type: 'examiner_fichier', fichier }),
			queryFn: () => plateforme.agir({ type: 'examiner_fichier', fichier }),
			// Le fichier a pu changer depuis la dernière visite.
			refetchOnMount: 'always' as const,
		})),
	});
	return cibles.map((cible, rang) => ({ cible, fichier: lus[rang].data as FichierExamine | undefined, erreur: lus[rang].error as ErreurRegie | null, reessayer: () => void lus[rang].refetch() }));
}
