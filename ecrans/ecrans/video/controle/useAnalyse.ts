// La mesure de l'image et du son : relancée, suivie dans les travaux, arrêtée si on veut.
import { useState } from 'react';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Travail } from '../../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';

const tourne = ({ etat }: Travail) => etat.type === 'en_attente' || etat.type === 'en_cours';

export function useAnalyse(video: Id) {
	const { agir, enCours } = useAction();
	const [erreur, setErreur] = useState<string | null>(null);
	const travaux = (useLecture({ type: 'travaux' }).donnees ?? []).filter((un) => un.genre === 'analyser' && un.video === video);
	const travail = travaux.find(tourne) ?? null;
	const echec = travaux.flatMap(({ etat }) => (etat.type === 'echec' ? [etat.message] : [])).at(-1) ?? null;
	const dit = (cause: unknown) => setErreur(enErreur(cause).message);
	return {
		enCours, /** Un refus de Régie, à dire même quand la mesure tourne encore. */ erreur, echec,
		part: travail?.etat.type === 'en_cours' ? travail.etat.part : null,
		verifier: () => { setErreur(null); aSonTour(video, () => agir({ type: 'analyser', video })).catch(dit); },
		arreter: travail && (() => { setErreur(null); agir({ type: 'arreter_travail', travail: travail.id }).catch(dit); }),
	};
}
export type Analyse = ReturnType<typeof useAnalyse>;
