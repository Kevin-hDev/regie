import { useState } from 'react';
import { useAction, type Agir } from '../../donnees/useAction.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';

/** Montrer à Régie un autre dossier pour elle : `ouvrir` dit ce qu'on en fait. */
export function useDesigner(ouvrir: (agir: Agir, lieu: string) => Promise<unknown>): { designer: () => Promise<void>; enCours: boolean; erreur: string | null } {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const [erreur, setErreur] = useState<string | null>(null);
	const designer = async () => {
		setErreur(null);
		try {
			const choisi = await plateforme.choisirDossier();
			if (choisi !== null) await ouvrir(agir, choisi);
		} catch (cause) {
			setErreur(enErreur(cause).message);
		}
	};
	return { designer, enCours, erreur };
}
