// La copie de lecture d'un fichier : demandée, suivie dans les travaux, puis son adresse.
import { useState } from 'react';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { FichierVu } from '../../plateforme/contrat/FichierVu.ts';
import type { Travail } from '../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../plateforme/plateforme.ts';

export function useCopie(video: string, fichier: FichierVu | null) {
	const { agir } = useAction();
	const [demande, setDemande] = useState<{ /** Celle du fichier copié : exporté à nouveau sous le même nom, il en change. */ de: string | null; travail: Travail | null; erreur: string | null } | null>(null);
	const travaux = useLecture({ type: 'travaux' }, { actif: demande !== null }).donnees;
	const ici = demande?.de === fichier?.adresse ? demande : null;
	const travail = travaux?.find(({ id }) => id === ici?.travail?.id) ?? ici?.travail ?? null;
	return {
		travail, erreur: ici?.erreur ?? null,
		adresse: travail?.etat.type === 'fini' ? travail.etat.adresse : null,
		preparer: () => {
			if (fichier === null) return;
			const { chemin, adresse: de } = fichier;
			setDemande({ de, travail: null, erreur: null });
			agir({ type: 'preparer_lecture', video, chemin }).then((lance) => setDemande({ de, travail: lance, erreur: null }), (cause: unknown) => setDemande({ de, travail: null, erreur: enErreur(cause).message }));
		},
		arreter: () => {
			if (travail === null) return;
			agir({ type: 'arreter_travail', travail: travail.id }).catch((cause: unknown) => setDemande((avant) => avant && { ...avant, erreur: enErreur(cause).message }));
		},
	};
}
