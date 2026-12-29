// Ouvrir ou fermer un onglet, avec ce que la fenêtre y ajoute : l'avis quand il y en a trop, et elle-même qui se ferme avec le dernier.
import { useMemo } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { enErreur } from '../plateforme/plateforme.ts';
import { ONGLETS_PLEINS } from '../textes/onglets.ts';
import { fermerOnglet, ouvrirOnglet, useOnglets } from './onglets.ts';

export type GestesOnglets = {
	ouvrir: (adresse?: string, options?: { choisir?: boolean }) => void;
	/** null : il n'en reste qu'un, et sur Mac c'est le menu du système qui ferme la fenêtre. */
	fermer: ((id: string) => void) | null;
};

export function useGestesOnglets(): GestesOnglets {
	const dire = useAvis();
	const { boutons } = usePlateforme();
	const seul = useOnglets().onglets.length === 1;
	return useMemo(() => ({
		ouvrir: (adresse, options) => { if (!ouvrirOnglet(adresse, options)) dire(ONGLETS_PLEINS); },
		fermer: seul && boutons === null ? null : (id) => {
			if (!fermerOnglet(id)) boutons?.fermer().catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
		},
	}), [dire, boutons, seul]);
}
