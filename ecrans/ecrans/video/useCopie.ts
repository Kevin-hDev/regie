// La copie de lecture d'un fichier : demandée, suivie dans les travaux, puis son adresse.
import { useState } from 'react';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Travail } from '../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../plateforme/plateforme.ts';

export function useCopie(video: string, chemin: string | null) {
	const { agir } = useAction();
	const [demande, setDemande] = useState<{ chemin: string; travail: Travail | null; erreur: string | null } | null>(null);
	const travaux = useLecture({ type: 'travaux' }, { actif: demande !== null }).donnees;
	const ici = demande?.chemin === chemin ? demande : null;
	const travail = travaux?.find(({ id }) => id === ici?.travail?.id) ?? ici?.travail ?? null;
	return {
		travail, erreur: ici?.erreur ?? null,
		adresse: travail?.etat.type === 'fini' ? travail.etat.adresse : null,
		preparer: () => {
			if (chemin === null) return;
			setDemande({ chemin, travail: null, erreur: null });
			agir({ type: 'preparer_lecture', video, chemin }).then((lance) => setDemande({ chemin, travail: lance, erreur: null }), (cause: unknown) => setDemande({ chemin, travail: null, erreur: enErreur(cause).message }));
		},
		arreter: () => {
			if (travail === null) return;
			agir({ type: 'arreter_travail', travail: travail.id }).catch((cause: unknown) => setDemande((avant) => avant && { ...avant, erreur: enErreur(cause).message }));
		},
	};
}
