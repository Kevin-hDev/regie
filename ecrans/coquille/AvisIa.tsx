// Une IA vient d'écrire : Régie le dit, avec de quoi le défaire. L'avis suivant remplace celui-ci ; l'historique garde tout.
import { useEffect } from 'react';
import { useAnnulation } from '../donnees/useAnnulation.ts';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { uneIa } from '../textes/porteIa.ts';

export function AvisIa() {
	const plateforme = usePlateforme();
	const { direAvecAnnuler } = useAnnulation();
	useEffect(() => plateforme.ecouter((evenement) => {
		if (evenement.type === 'par_ia') direAvecAnnuler(uneIa(evenement.quoi), evenement);
	}), [plateforme, direAvecAnnuler]);
	return null;
}
